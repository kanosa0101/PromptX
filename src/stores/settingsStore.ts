import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import type { Settings } from '@/types'
import { DEFAULT_SETTINGS } from '@/types'
import { setLocale } from '@/i18n'
import { isTauri } from '@/utils/isTauri'

interface SettingsRuntime {
  loadingPromise: Promise<void> | null
  saveQueue: Promise<unknown>
}

// 挂在 store 实例外部，避免混入 Pinia $state 随 settings 序列化到后端
const runtimeMap = new WeakMap<object, SettingsRuntime>()

function getRuntime(store: object): SettingsRuntime {
  let rt = runtimeMap.get(store)
  if (!rt) {
    rt = { loadingPromise: null, saveQueue: Promise.resolve() }
    runtimeMap.set(store, rt)
  }
  return rt
}

export const useSettingsStore = defineStore('settings', {
  state: () => ({
    theme: 'system' as 'light' | 'dark' | 'system',
    globalHotkey: 'Alt+Space',
    language: 'zh-CN',
    windowOpacity: 0.95,
    windowPosition: null as { x: number; y: number } | null,
    autoHide: true,
    searchDebounce: 300,
    maxResults: 6,
    launchAtLogin: false,
    aiBaseUrl: DEFAULT_SETTINGS.aiBaseUrl,
    aiApiKey: DEFAULT_SETTINGS.aiApiKey,
    aiModel: DEFAULT_SETTINGS.aiModel,
    optimizeTemplate: DEFAULT_SETTINGS.optimizeTemplate,
    optimizeHotkey: 'Ctrl+Alt+O',
    optimizeThinking: false,
    clipboardOptimizeHotkey: 'Ctrl+Shift+B',
    optimizePreview: false,
    aiPrivacyScrub: DEFAULT_SETTINGS.aiPrivacyScrub ?? true,
    toolboxHotkey: DEFAULT_SETTINGS.toolboxHotkey ?? 'Ctrl+Shift+X',
    ocrHotkey: DEFAULT_SETTINGS.ocrHotkey ?? 'Ctrl+Shift+Q',
    pasteQueueHotkey: DEFAULT_SETTINGS.pasteQueueHotkey ?? 'Ctrl+Shift+G',
    popupPlacement: DEFAULT_SETTINGS.popupPlacement ?? 'remember',
    capsuleEnabled: DEFAULT_SETTINGS.capsuleEnabled ?? false,
    clipboardMonitorEnabled: DEFAULT_SETTINGS.clipboardMonitorEnabled ?? true,
    appPasteRules: [...(DEFAULT_SETTINGS.appPasteRules ?? [])],
    webdav: { ...(DEFAULT_SETTINGS.webdav!) },
  }),

  actions: {
    loadSettings() {
      const rt = getRuntime(this)
      const run = async () => {
        try {
          if (isTauri()) {
            const settings = await invoke<Settings>('get_settings')
            this.$patch(settings)
          } else {
            const cached = localStorage.getItem('promptx_settings')
            if (cached) {
              try {
                this.$patch(JSON.parse(cached))
              } catch {
                this.$patch(DEFAULT_SETTINGS)
              }
            } else {
              this.$patch(DEFAULT_SETTINGS)
            }
          }
          this.applyTheme()
          setLocale(this.language)
        } catch (error) {
          console.error('Failed to load settings:', error)
          this.$patch(DEFAULT_SETTINGS)
          this.applyTheme()
          setLocale(this.language)
        }
      }
      const task = run().finally(() => {
        if (rt.loadingPromise === task) {
          rt.loadingPromise = null
        }
      })
      rt.loadingPromise = task
      return task
    },

    updateSettings(updates: Partial<Settings>): Promise<void> {
      const rt = getRuntime(this)
      const run = async () => {
        if (rt.loadingPromise) {
          await rt.loadingPromise
        }
        try {
          if (isTauri()) {
            // 后端 update_settings 要求完整 Settings 对象（整体替换），必须先合并出全量；
            // 串行队列确保前一次 $patch 落地后再读 $state，防止并发保存用旧值冲掉刚写入的 API Key
            const full: Settings = { ...this.$state, ...updates }
            const saved = await invoke<Settings | undefined>('update_settings', { settings: full })
            this.$patch(saved && typeof saved === 'object' ? saved : updates)
          } else {
            const full = { ...this.$state, ...updates }
            localStorage.setItem('promptx_settings', JSON.stringify(full))
            this.$patch(updates)
          }

          if (updates.theme) {
            this.applyTheme()
          }
          if (updates.language) {
            setLocale(this.language)
          }
        } catch (error) {
          console.error('Failed to update settings:', error)
          throw error
        }
      }
      const next = rt.saveQueue.then(run, run)
      rt.saveQueue = next.catch(() => {})
      return next
    },

    async changeHotkey(newHotkey: string) {
      try {
        await this.updateSettings({ globalHotkey: newHotkey })
      } catch (error) {
        console.error('Failed to change hotkey:', error)
        throw error
      }
    },

    applyTheme() {
      const isDark =
        this.theme === 'dark' ||
        (this.theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches)

      document.documentElement.classList.toggle('dark', isDark)
    },

    setTheme(theme: 'light' | 'dark' | 'system') {
      this.updateSettings({ theme })
    },

    setWindowOpacity(opacity: number) {
      this.updateSettings({ windowOpacity: opacity })
    },

    setAutoHide(enabled: boolean) {
      this.updateSettings({ autoHide: enabled })
    },

    setLaunchAtLogin(enabled: boolean) {
      this.updateSettings({ launchAtLogin: enabled })
    },
  },
})
