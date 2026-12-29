import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import type { Settings, ScreenshotAction, TranslateTargetLang, PopupPlacement } from '@/types'
import { DEFAULT_SETTINGS } from '@/types'
import { setLocale } from '@/i18n'
import { isTauri } from '@/utils/isTauri'

interface SettingsRuntime {
  loadingPromise: Promise<void> | null
  saveQueue: Promise<unknown>
}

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
    translateHotkey: DEFAULT_SETTINGS.translateHotkey ?? 'Ctrl+Alt+T',
    markdownCleanHotkey: DEFAULT_SETTINGS.markdownCleanHotkey ?? 'Ctrl+Shift+M',
    ocrHotkey: DEFAULT_SETTINGS.ocrHotkey ?? 'Ctrl+Shift+Q',
    translateTargetLang: (DEFAULT_SETTINGS.translateTargetLang ?? 'auto') as TranslateTargetLang,
    screenshotDefaultAction: (DEFAULT_SETTINGS.screenshotDefaultAction ?? 'translate') as ScreenshotAction,
    visionOcrEnabled: DEFAULT_SETTINGS.visionOcrEnabled ?? false,
    visionModel: DEFAULT_SETTINGS.visionModel ?? '',
    popupPlacement: (DEFAULT_SETTINGS.popupPlacement ?? 'remember') as PopupPlacement,
    clipboardMonitorEnabled: DEFAULT_SETTINGS.clipboardMonitorEnabled ?? true,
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
