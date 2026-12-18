/**
 * shared/cryptoSync.ts 单元测试：Argon2id + XChaCha20-Poly1305 加解密与双向合并
 */
import { describe, it, expect } from 'vitest'
import {
  encryptSyncPayload,
  decryptSyncPayload,
  mergeSyncedData,
  type SyncedVaultPayload,
} from '../cryptoSync'
import type { Prompt, Space } from '../types'

function makeSpace(id: string, name: string, updatedAt: string): Space {
  return {
    id,
    name,
    icon: '📁',
    color: '#3B82F6',
    order: 0,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt,
  }
}

function makePrompt(id: string, title: string, updatedAt: string): Prompt {
  return {
    id,
    title,
    content: title,
    tags: [],
    spaceId: 'space_default',
    variables: [],
    usageCount: 0,
    lastUsedAt: null,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt,
  }
}

describe('cryptoSync', () => {
  it('Argon2id + XChaCha20-Poly1305 加解密往返一致，错误口令拒绝解密', async () => {
    const payload: SyncedVaultPayload = {
      version: 1,
      syncedAt: '2026-12-18T10:00:00.000Z',
      spaces: [makeSpace('space_default', '默认', '2026-12-18T10:00:00.000Z')],
      prompts: [makePrompt('p1', '测试提示词', '2026-12-18T10:00:00.000Z')],
    }

    const envelope = await encryptSyncPayload(payload, 'correct-horse-battery-staple')
    expect(envelope).not.toContain('测试提示词')

    const parsed = JSON.parse(envelope)
    expect(parsed.kdf).toBe('argon2id')
    expect(parsed.cipher).toBe('xchacha20poly1305')

    const decrypted = await decryptSyncPayload(envelope, 'correct-horse-battery-staple')
    expect(decrypted.prompts[0].title).toBe('测试提示词')

    await expect(decryptSyncPayload(envelope, 'wrong-passphrase')).rejects.toThrow()
  })

  it('mergeSyncedData 按 updatedAt LWW 双向合并，保留两端独有与较新记录', () => {
    const local: SyncedVaultPayload = {
      version: 1,
      syncedAt: '2026-12-18T10:00:00.000Z',
      spaces: [makeSpace('s1', '本地空间', '2026-12-18T09:00:00.000Z')],
      prompts: [
        makePrompt('p1', '本地旧版', '2026-12-18T08:00:00.000Z'),
        makePrompt('p_local', '仅本地', '2026-12-18T08:00:00.000Z'),
      ],
    }
    const remote: SyncedVaultPayload = {
      version: 1,
      syncedAt: '2026-12-18T10:00:00.000Z',
      spaces: [makeSpace('s1', '远端较新空间', '2026-12-18T11:00:00.000Z')],
      prompts: [
        makePrompt('p1', '远端新版', '2026-12-18T11:00:00.000Z'),
        makePrompt('p_remote', '仅远端', '2026-12-18T08:00:00.000Z'),
      ],
    }

    const merged = mergeSyncedData(local, remote)
    expect(merged.spaces[0].name).toBe('远端较新空间')
    expect(merged.prompts.find((p) => p.id === 'p1')?.title).toBe('远端新版')
    expect(merged.prompts.find((p) => p.id === 'p_local')?.title).toBe('仅本地')
    expect(merged.prompts.find((p) => p.id === 'p_remote')?.title).toBe('仅远端')
  })
})
