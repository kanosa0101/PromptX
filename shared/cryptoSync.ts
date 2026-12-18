/**
 * 端到端加密（E2EE）WebDAV 同步模块（桌面端扩展库与浏览器扩展共用加密协议）
 *
 * 密码学协议（与 Rust 端 src-tauri/src/services/webdav_sync.rs 字节级兼容）：
 * - KDF: Argon2id (m = 19456 KiB, t = 2, p = 1, dkLen = 32 bytes, 16-byte CSPRNG salt)
 * - AEAD: XChaCha20-Poly1305 (24-byte CSPRNG nonce)
 * - 明文载荷仅包含 spaces / prompts / clipboardHistory（绝不上传 API Key、WebDAV 密码等本地敏感凭据）
 */

import { argon2idAsync } from '@noble/hashes/argon2.js'
import { xchacha20poly1305 } from '@noble/ciphers/chacha.js'
import { randomBytes, utf8ToBytes, bytesToUtf8 } from '@noble/ciphers/utils.js'
import type { ClipboardEntry, Prompt, Space, WebDavSettings } from './types'

export const E2EE_ARGON2_M = 19456
export const E2EE_ARGON2_T = 2
export const E2EE_ARGON2_P = 1
export const E2EE_KEY_LEN = 32
export const E2EE_SALT_LEN = 16
export const E2EE_NONCE_LEN = 24
export const WEBDAV_SYNC_FILENAME = 'promptx-sync.v1.enc.json'

export interface EncryptedSyncEnvelope {
  version: 1
  kdf: 'argon2id'
  cipher: 'xchacha20poly1305'
  m: number
  t: number
  p: number
  salt: string
  nonce: string
  ciphertext: string
}

export interface SyncedVaultPayload {
  version: number
  syncedAt: string
  spaces: Space[]
  prompts: Prompt[]
  clipboardHistory?: ClipboardEntry[]
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = ''
  const chunkSize = 0x8000
  for (let i = 0; i < bytes.length; i += chunkSize) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunkSize))
  }
  return btoa(binary)
}

function base64ToBytes(b64: string): Uint8Array {
  const binary = atob(b64)
  const out = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i++) {
    out[i] = binary.charCodeAt(i)
  }
  return out
}

async function deriveEncryptionKey(
  passphrase: string,
  salt: Uint8Array,
  m = E2EE_ARGON2_M,
  t = E2EE_ARGON2_T,
  p = E2EE_ARGON2_P,
): Promise<Uint8Array> {
  if (!passphrase) {
    throw new Error('缺少端到端加密主口令')
  }
  return argon2idAsync(utf8ToBytes(passphrase), salt, {
    m,
    t,
    p,
    dkLen: E2EE_KEY_LEN,
  })
}

/** 加密同步载荷，返回跨端兼容的加密信封 JSON 字符串 */
export async function encryptSyncPayload(
  payload: SyncedVaultPayload,
  passphrase: string,
): Promise<string> {
  const salt = randomBytes(E2EE_SALT_LEN)
  const nonce = randomBytes(E2EE_NONCE_LEN)
  const key = await deriveEncryptionKey(passphrase, salt)
  const plaintext = utf8ToBytes(JSON.stringify(payload))
  const ciphertext = xchacha20poly1305(key, nonce).encrypt(plaintext)

  const envelope: EncryptedSyncEnvelope = {
    version: 1,
    kdf: 'argon2id',
    cipher: 'xchacha20poly1305',
    m: E2EE_ARGON2_M,
    t: E2EE_ARGON2_T,
    p: E2EE_ARGON2_P,
    salt: bytesToBase64(salt),
    nonce: bytesToBase64(nonce),
    ciphertext: bytesToBase64(ciphertext),
  }
  return JSON.stringify(envelope, null, 2)
}

/** 解密远端 WebDAV 加密信封 */
export async function decryptSyncPayload(
  envelopeJson: string,
  passphrase: string,
): Promise<SyncedVaultPayload> {
  const envelope = JSON.parse(envelopeJson) as Partial<EncryptedSyncEnvelope>
  if (
    envelope.version !== 1 ||
    envelope.kdf !== 'argon2id' ||
    envelope.cipher !== 'xchacha20poly1305' ||
    !envelope.salt ||
    !envelope.nonce ||
    !envelope.ciphertext
  ) {
    throw new Error('远端加密信封格式不受支持或已损坏')
  }

  const salt = base64ToBytes(envelope.salt)
  const nonce = base64ToBytes(envelope.nonce)
  const ciphertext = base64ToBytes(envelope.ciphertext)
  const m = typeof envelope.m === 'number' && envelope.m > 0 ? envelope.m : E2EE_ARGON2_M
  const t = typeof envelope.t === 'number' && envelope.t > 0 ? envelope.t : E2EE_ARGON2_T
  const p = typeof envelope.p === 'number' && envelope.p > 0 ? envelope.p : E2EE_ARGON2_P

  const key = await deriveEncryptionKey(passphrase, salt, m, t, p)
  let plaintextBytes: Uint8Array
  try {
    plaintextBytes = xchacha20poly1305(key, nonce).decrypt(ciphertext)
  } catch {
    throw new Error('WebDAV 解密失败：主口令错误或远端数据已篡改')
  }

  const parsed = JSON.parse(bytesToUtf8(plaintextBytes)) as SyncedVaultPayload
  if (!Array.isArray(parsed.spaces) || !Array.isArray(parsed.prompts)) {
    throw new Error('解密后的数据结构异常')
  }
  return parsed
}

function toMs(iso?: string | null): number {
  if (!iso) return 0
  const parsed = Date.parse(iso)
  return Number.isNaN(parsed) ? 0 : parsed
}

/**
 * 确定性双向合并（按 ID + updatedAt Last-Write-Wins）：
 * 同一 ID 保留更新时间更晚的记录，不同 ID 取并集，确保多设备增量合并不会意外覆盖新改动。
 */
export function mergeSyncedData(
  local: SyncedVaultPayload,
  remote: SyncedVaultPayload,
): SyncedVaultPayload {
  const spaceMap = new Map<string, Space>()
  for (const s of remote.spaces) {
    spaceMap.set(s.id, s)
  }
  for (const s of local.spaces) {
    const existing = spaceMap.get(s.id)
    if (!existing || toMs(s.updatedAt) >= toMs(existing.updatedAt)) {
      spaceMap.set(s.id, s)
    }
  }
  const mergedSpaces = Array.from(spaceMap.values()).sort((a, b) => a.order - b.order)

  const promptMap = new Map<string, Prompt>()
  for (const p of remote.prompts) {
    promptMap.set(p.id, p)
  }
  for (const p of local.prompts) {
    const existing = promptMap.get(p.id)
    if (!existing || toMs(p.updatedAt) >= toMs(existing.updatedAt)) {
      promptMap.set(p.id, p)
    }
  }

  const clipMap = new Map<string, ClipboardEntry>()
  for (const c of remote.clipboardHistory ?? []) {
    clipMap.set(c.id, c)
  }
  for (const c of local.clipboardHistory ?? []) {
    const existing = clipMap.get(c.id)
    if (!existing || toMs(c.updatedAt) >= toMs(existing.updatedAt)) {
      clipMap.set(c.id, c)
    }
  }
  const mergedClips = Array.from(clipMap.values())
    .sort((a, b) => toMs(b.createdAt) - toMs(a.createdAt))
    .slice(0, 200)

  return {
    version: 1,
    syncedAt: new Date().toISOString(),
    spaces: mergedSpaces,
    prompts: Array.from(promptMap.values()),
    clipboardHistory: mergedClips,
  }
}

export function buildWebDavFileUrl(baseUrl: string, filename = WEBDAV_SYNC_FILENAME): string {
  const trimmed = baseUrl.trim().replace(/\/+$/, '')
  if (!trimmed) {
    throw new Error('请填写 WebDAV 目录地址')
  }
  if (trimmed.endsWith('.json') || trimmed.endsWith('.enc')) {
    return trimmed
  }
  return `${trimmed}/${filename}`
}

function buildBasicAuthHeader(username: string, password: string): string {
  const raw = utf8ToBytes(`${username}:${password}`)
  return `Basic ${bytesToBase64(raw)}`
}

/** 浏览器扩展侧 WebDAV E2EE 双向同步：拉取远端 → 解密合并 → 加密写回 */
export async function syncWithWebDav(
  config: WebDavSettings,
  local: SyncedVaultPayload,
): Promise<{ merged: SyncedVaultPayload; uploaded: boolean }> {
  if (!config.syncPassphrase.trim()) {
    throw new Error('请填写端到端加密口令')
  }
  const targetUrl = buildWebDavFileUrl(config.url)
  const headers: Record<string, string> = {}
  if (config.username || config.password) {
    headers.Authorization = buildBasicAuthHeader(config.username, config.password)
  }

  let merged = local
  const getResp = await fetch(targetUrl, {
    method: 'GET',
    headers,
  })

  if (getResp.ok) {
    const bodyText = await getResp.text()
    if (bodyText.trim()) {
      const remotePayload = await decryptSyncPayload(bodyText, config.syncPassphrase)
      merged = mergeSyncedData(local, remotePayload)
    }
  } else if (getResp.status !== 404) {
    throw new Error(`WebDAV 拉取失败（HTTP ${getResp.status}）`)
  }

  const encryptedEnvelope = await encryptSyncPayload(merged, config.syncPassphrase)
  const putResp = await fetch(targetUrl, {
    method: 'PUT',
    headers: {
      ...headers,
      'Content-Type': 'application/json; charset=utf-8',
    },
    body: encryptedEnvelope,
  })

  if (!putResp.ok) {
    throw new Error(`WebDAV 上传失败（HTTP ${putResp.status}）`)
  }

  return { merged, uploaded: true }
}
