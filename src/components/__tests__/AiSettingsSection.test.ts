/**
 * AiSettingsSection 组件测试：覆盖异步加载回显、防重复保存、防抖自动保存与显隐切换
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { nextTick } from 'vue'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}))

import { invoke } from '@tauri-apps/api/core'
import AiSettingsSection from '../AiSettingsSection.vue'
import { useSettingsStore } from '@/stores/settingsStore'
import { i18n } from '@/i18n'
import type { Settings } from '@/types'

type InvokeFn = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>
type InvokeMock = ReturnType<typeof vi.fn<InvokeFn>>
const mockedInvoke = invoke as unknown as InvokeMock

function mountSection() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const store = useSettingsStore()
  const wrapper = mount(AiSettingsSection, {
    props: { capturingField: null },
    global: { plugins: [pinia, i18n] },
  })
  return { wrapper, store }
}

beforeEach(() => {
  vi.useFakeTimers()
  mockedInvoke.mockReset()
  mockedInvoke.mockImplementation(async (cmd: string, args?: Record<string, unknown>) => {
    if (cmd === 'update_settings') return args?.settings as Settings
    return undefined
  })
})

afterEach(() => {
  vi.useRealTimers()
})

describe('AiSettingsSection', () => {
  it('未修改内容直接失焦与卸载时，不触发冗余 update_settings', async () => {
    const { wrapper } = mountSection()
    const apiInput = wrapper.find('input[placeholder="sk-..."]')

    await apiInput.trigger('blur')
    wrapper.unmount()
    await nextTick()

    expect(mockedInvoke).not.toHaveBeenCalled()
  })

  it('输入 API Key 后按 Enter 再失焦再卸载，仅保存一次且自动 trim', async () => {
    const { wrapper, store } = mountSection()
    const apiInput = wrapper.find('input[placeholder="sk-..."]')

    await apiInput.setValue('  sk-abc123  ')
    await apiInput.trigger('keydown.enter')
    await apiInput.trigger('blur')
    wrapper.unmount()

    await vi.runAllTimersAsync()
    await nextTick()

    const calls = mockedInvoke.mock.calls.filter(([cmd]) => cmd === 'update_settings')
    expect(calls).toHaveLength(1)
    expect(store.aiApiKey).toBe('sk-abc123')
  })

  it('仅输入不失焦（防抖 400ms）或窗口失焦时也会自动落盘', async () => {
    const { wrapper, store } = mountSection()
    const apiInput = wrapper.find('input[placeholder="sk-..."]')
    const inputEl = apiInput.element as HTMLInputElement

    // 直接模拟真实键入（仅触发 input；@vue/test-utils 的 setValue 会额外合成 change 事件）
    inputEl.value = 'sk-autosave'
    await apiInput.trigger('input')

    // 未到 400ms 不触发
    vi.advanceTimersByTime(300)
    expect(mockedInvoke).not.toHaveBeenCalled()

    // 到达 400ms 自动落盘
    await vi.advanceTimersByTimeAsync(150)
    expect(store.aiApiKey).toBe('sk-autosave')
    expect(mockedInvoke).toHaveBeenCalledTimes(1)

    // 再次输入后立即窗口失焦（如 autoHide 隐藏窗口）→ 立即落盘
    inputEl.value = 'sk-window-blur'
    await apiInput.trigger('input')
    window.dispatchEvent(new Event('blur'))
    await vi.runAllTimersAsync()
    expect(store.aiApiKey).toBe('sk-window-blur')
    wrapper.unmount()
  })

  it('可切换 API Key 显示/隐藏', async () => {
    const { wrapper } = mountSection()
    const apiInput = wrapper.find('input[placeholder="sk-..."]')
    const toggleBtn = wrapper.find('button[type="button"]')

    expect(apiInput.attributes('type')).toBe('password')
    await toggleBtn.trigger('click')
    expect(apiInput.attributes('type')).toBe('text')
    await toggleBtn.trigger('click')
    expect(apiInput.attributes('type')).toBe('password')
    wrapper.unmount()
  })
})
