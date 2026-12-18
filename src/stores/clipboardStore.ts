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
    selectedIds: [] as string[],
    queueIds: [] as string[],
    paused: false,
    loading: false,
    ocrRunning: false,
  }),

  getters: {
    filteredEntries(): ClipboardEntry[] {
      return searchClipboardEntries(this.entries, this.searchQuery)
    },
    selectedEntries(): ClipboardEntry[] {
      const idSet = new Set(this.selectedIds)
      return this.entries.filter((e) => idSet.has(e.id))
    },
    queuedEntries(): ClipboardEntry[] {
      return this.queueIds
        .map((id) => this.entries.find((e) => e.id === id))
        .filter((e): e is ClipboardEntry => Boolean(e))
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
      this.selectedIds = this.selectedIds.filter((x) => x !== id)
      this.queueIds = this.queueIds.filter((x) => x !== id)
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
      this.selectedIds = []
      this.queueIds = []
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
        await invoke('paste_and_restore', { text, plainOnly })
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

    toggleSelect(id: string) {
      if (this.selectedIds.includes(id)) {
        this.selectedIds = this.selectedIds.filter((x) => x !== id)
      } else {
        this.selectedIds = [...this.selectedIds, id]
      }
    },

    clearSelection() {
      this.selectedIds = []
    },

    combineSelectedText(): string {
      return this.selectedEntries.map((e) => e.text).join('\n\n---\n\n')
    },

    enqueue(id: string) {
      if (!this.queueIds.includes(id)) {
        this.queueIds = [...this.queueIds, id]
      }
    },

    clearQueue() {
      this.queueIds = []
    },

    async pasteNextInQueue() {
      const uiStore = useUiStore()
      while (this.queueIds.length > 0) {
        const nextId = this.queueIds[0]
        this.queueIds = this.queueIds.slice(1)
        const item = this.entries.find((e) => e.id === nextId)
        if (item) {
          await this.pasteText(item.text, false)
          return
        }
      }
      uiStore.showAiNotice(t('clipboardHistory.queueEmpty'))
      window.setTimeout(() => uiStore.clearAiNotice(), 2000)
    },

    async runClipboardOcr(): Promise<string> {
      if (!isTauri()) {
        throw new Error(t('clipboardHistory.ocrFailed', { error: 'Browser web mode' }))
      }
      this.ocrRunning = true
      try {
        const text = await invoke<string>('ocr_clipboard_image_cmd')
        return text
      } finally {
        this.ocrRunning = false
      }
    },
  },
})
