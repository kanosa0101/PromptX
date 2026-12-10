/**
 * settingsStore 单元测试：覆盖钥匙串加载、并发更新串行化、启动竞态防护与失败恢复
 */
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}))

import { invoke } from '@tauri-apps/api/core'
import { useSettingsStore } from '../settingsStore'
import { DEFAULT_SETTINGS, type Settings } from '@/types'

type InvokeFn = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>
type InvokeMock = ReturnType<typeof vi.fn<InvokeFn>>
const mockedInvoke = invoke as unknown as InvokeMock

function deferred<T>() {
  let resolve!: (value: T) => void
  let reject!: (reason?: unknown) => void
  const promise = new Promise<T>((res, rej) => {
    resolve = res
    reject = rej
  })
  return { promise, resolve, reject }
}

beforeEach(() => {
  mockedInvoke.mockReset()
  setActivePinia(createPinia())
  Object.defineProperty(window, 'matchMedia', {
    writable: true,
    value: vi.fn().mockReturnValue({
      matches: false,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    }),
  })
})

describe('settingsStore', () => {
  it('loadSettings 从 get_settings 加载并回填 aiApiKey', async () => {
    const store = useSettingsStore()
    const remote: Settings = { ...DEFAULT_SETTINGS, aiApiKey: 'sk-persisted', theme: 'dark' }
    mockedInvoke.mockResolvedValueOnce(remote)

    await store.loadSettings()

    expect(mockedInvoke).toHaveBeenCalledWith('get_settings')
    expect(store.aiApiKey).toBe('sk-persisted')
    expect(store.theme).toBe('dark')
  })

  it('并发 updateSettings 串行执行：后发更新不会用旧快照覆盖刚保存的 aiApiKey', async () => {
    const store = useSettingsStore()
    const first = deferred<Settings>()
    const sentPayloads: Settings[] = []

    mockedInvoke.mockImplementation(async (cmd: string, args?: Record<string, unknown>) => {
      if (cmd === 'update_settings') {
        const settings = args?.settings as Settings
        sentPayloads.push(settings)
        if (sentPayloads.length === 1) {
          return first.promise
        }
        return settings
      }
      return undefined
    })

    const p1 = store.updateSettings({ aiApiKey: 'sk-new-key' })
    const p2 = store.updateSettings({ optimizeThinking: true })

    // 第一次 invoke 尚未返回时，第二次更新必须排队等待，不能带着空 aiApiKey 并发发出
    await Promise.resolve()
    expect(sentPayloads).toHaveLength(1)
    expect(sentPayloads[0].aiApiKey).toBe('sk-new-key')

    first.resolve(sentPayloads[0])
    await Promise.all([p1, p2])

    expect(sentPayloads).toHaveLength(2)
    expect(sentPayloads[1].aiApiKey).toBe('sk-new-key')
    expect(sentPayloads[1].optimizeThinking).toBe(true)
    expect(store.aiApiKey).toBe('sk-new-key')
    expect(store.optimizeThinking).toBe(true)
  })

  it('loadSettings 进行中触发 updateSettings 会等待加载完成，避免默认空 key 覆盖已持久化 key', async () => {
    const store = useSettingsStore()
    const loadDef = deferred<Settings>()
    const sentPayloads: Settings[] = []

    mockedInvoke.mockImplementation(async (cmd: string, args?: Record<string, unknown>) => {
      if (cmd === 'get_settings') return loadDef.promise
      if (cmd === 'update_settings') {
        const settings = args?.settings as Settings
        sentPayloads.push(settings)
        return settings
      }
      return undefined
    })

    const loadPromise = store.loadSettings()
    const updatePromise = store.updateSettings({ theme: 'dark' })

    // 在 get_settings 返回前，update_settings 不应提前发起
    await Promise.resolve()
    expect(sentPayloads).toHaveLength(0)

    loadDef.resolve({ ...DEFAULT_SETTINGS, aiApiKey: 'sk-from-keychain' })
    await Promise.all([loadPromise, updatePromise])

    expect(sentPayloads).toHaveLength(1)
    expect(sentPayloads[0].aiApiKey).toBe('sk-from-keychain')
    expect(sentPayloads[0].theme).toBe('dark')
  })

  it('某次 updateSettings 失败不污染 state，也不阻塞后续更新队列', async () => {
    const store = useSettingsStore()
    let call = 0
    mockedInvoke.mockImplementation(async (cmd: string, args?: Record<string, unknown>) => {
      if (cmd === 'update_settings') {
        call++
        if (call === 1) throw new Error('write failed')
        return args?.settings as Settings
      }
      return undefined
    })

    await expect(store.updateSettings({ aiApiKey: 'sk-bad' })).rejects.toThrow('write failed')
    expect(store.aiApiKey).toBe('')

    await store.updateSettings({ aiApiKey: 'sk-good' })
    expect(store.aiApiKey).toBe('sk-good')
  })

  it('后端 mock 返回 undefined 时回退使用 updates 补丁', async () => {
    const store = useSettingsStore()
    mockedInvoke.mockResolvedValue(undefined)

    await store.updateSettings({ aiApiKey: 'sk-fallback-patch' })
    expect(store.aiApiKey).toBe('sk-fallback-patch')
  })
})
