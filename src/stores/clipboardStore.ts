import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import type { ClipboardEntry } from '@/types'
import { searchClipboardEntries } from '@shared/search'
import { isTauri } from '@/utils/isTauri'
import { useUiStore } from './uiStore'
import { t } from '@/i18n'

export const useClipboardStore = defineStore('clipboard', {
  state: () => ({
    entries: [] as ClipboardEntry[],
    searchQuery: '',
    paused: false,
    loading: false,
    ocrRunning: false,
  }),

  getters: {
    filteredEntries(): ClipboardEntry[] {
      return searchClipboardEntries(this.entries, this.searchQuery)
    },
  },

  actions: {
    hydrate(entries: ClipboardEntry[]) {
      this.entries = entries
    },

    async loadHistory() {
      if (!isTauri()) return
      this.loading = true
      try {
        const list = await invoke<ClipboardEntry[]>('get_clipboard_history')
        this.entries = list || []
        this.paused = await invoke<boolean>('get_clipboard_monitor_paused')
      } catch (err) {
        console.error('Failed to load clipboard history:', err)
      } finally {
        this.loading = false
      }
    },

    async togglePin(id: string) {
      if (!isTauri()) {
        const target = this.entries.find((e) => e.id === id)
        if (target) target.pinned = !target.pinned
        return
      }
      this.entries = await invoke<ClipboardEntry[]>('toggle_clipboard_pin', { id })
    },

    async deleteEntry(id: string) {
      if (!isTauri()) {
        this.entries = this.entries.filter((e) => e.id !== id)
        return
      }
      this.entries = await invoke<ClipboardEntry[]>('delete_clipboard_entry', { id })
    },

    async clearUnpinned() {
      if (!isTauri()) {
        this.entries = this.entries.filter((e) => e.pinned)
        return
      }
      this.entries = await invoke<ClipboardEntry[]>('clear_unpinned_clipboard')
    },

    async toggleMonitorPaused() {
      if (!isTauri()) {
        this.paused = !this.paused
        return
      }
      this.paused = await invoke<boolean>('set_clipboard_monitor_paused', { paused: !this.paused })
    },

    async pasteText(text: string, plainOnly = false) {
      if (isTauri()) {
        await invoke('paste_and_restore', plainOnly ? { text, plainOnly: true } : { text })
      } else {
        await navigator.clipboard.writeText(text)
      }
    },

    async copyText(text: string, hideAfter = true) {
      const uiStore = useUiStore()
      if (isTauri()) {
        await invoke('copy_text_only', { text, hideAfter })
      } else {
        await navigator.clipboard.writeText(text)
      }
      uiStore.showAiNotice(t('preview.copiedNotice'))
      window.setTimeout(() => uiStore.clearAiNotice(), 2200)
    },

    async runClipboardOcr(): Promise<string> {
      if (!isTauri()) {
        throw new Error(t('clipboardHistory.ocrFailed', { error: 'Browser web mode' }))
      }
      this.ocrRunning = true
      try {
        return await invoke<string>('ocr_clipboard_image_cmd')
      } finally {
        this.ocrRunning = false
      }
    },

    async getClipboardImageDataUrl(): Promise<string> {
      if (!isTauri()) {
        throw new Error(t('clipboardHistory.ocrFailed', { error: 'Browser web mode' }))
      }
      return await invoke<string>('clipboard_image_to_data_url_cmd')
    },
  },
})
