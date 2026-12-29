import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { isTauri } from '@/utils/isTauri'
import type { Prompt, Space, TranslateTargetLang } from '@/types'

export type DesktopTab = 'prompts' | 'clipboard'

export interface TranslateModalState {
  mode: 'translate' | 'ocr' | 'screenshot-translate'
  sourceText: string
  resultText: string
  targetLang: TranslateTargetLang
  streaming: boolean
  error: string
  canReplace: boolean
  imageDataUrl: string
}

export const useUiStore = defineStore('ui', {
  state: () => ({
    activeTab: 'prompts' as DesktopTab,
    dualPane: false,
    showSettings: false,
    showPromptEditor: false,
    showVariableForm: false,
    showHelp: false,
    showTemplateMarket: false,
    showSpaceEditor: false,
    showConfirmDialog: false,
    confirmDialogMessage: '',
    confirmDialogTitle: '',
    confirmDialogCallback: null as (() => void) | null,
    currentPrompt: null as Prompt | null,
    editingPrompt: null as Prompt | null,
    editingSpace: null as Space | null,
    aiError: '',
    systemNotice: '',
    aiOptimizing: false,
    aiNotice: '',
    aiStreamText: '',
    optimizePreviewData: null as null | { mode: 'selection' | 'clipboard'; text: string; streaming: boolean },
    aiFallbackData: null as null | { text: string },
    lastOptimization: null as null | {
      originalText: string
      optimizedText: string
      mode: 'selection' | 'clipboard'
      originalClipboard?: string
    },
    translateModal: null as TranslateModalState | null,
  }),

  actions: {
    setActiveTab(tab: DesktopTab) {
      this.activeTab = tab
    },

    openTranslateModal(initial: Partial<TranslateModalState> & { mode: TranslateModalState['mode']; targetLang: TranslateTargetLang }) {
      this.translateModal = {
        mode: initial.mode,
        sourceText: initial.sourceText ?? '',
        resultText: initial.resultText ?? '',
        targetLang: initial.targetLang,
        streaming: initial.streaming ?? false,
        error: initial.error ?? '',
        canReplace: initial.canReplace ?? false,
        imageDataUrl: initial.imageDataUrl ?? '',
      }
    },

    patchTranslateModal(updates: Partial<TranslateModalState>) {
      if (this.translateModal) {
        Object.assign(this.translateModal, updates)
      }
    },

    closeTranslateModal() {
      this.translateModal = null
    },

    async toggleDualPane(force?: boolean) {
      const next = typeof force === 'boolean' ? force : !this.dualPane
      this.dualPane = next
      if (isTauri()) {
        await invoke('set_main_window_mode', { dualPane: next }).catch(() => {})
      }
    },

    showAiFallback(text: string) {
      this.aiFallbackData = { text }
      this.clearAiError()
    },

    clearAiFallback() {
      this.aiFallbackData = null
    },

    setLastOptimization(data: {
      originalText: string
      optimizedText: string
      mode: 'selection' | 'clipboard'
      originalClipboard?: string
    }) {
      this.lastOptimization = data
    },

    clearLastOptimization() {
      this.lastOptimization = null
    },

    showSystemNotice(message: string) {
      this.systemNotice = message
    },

    clearSystemNotice() {
      this.systemNotice = ''
    },

    showAiError(message: string) {
      this.aiError = message
    },

    clearAiError() {
      this.aiError = ''
    },

    startAiOptimizing() {
      this.aiOptimizing = true
      this.aiStreamText = ''
    },

    stopAiOptimizing() {
      this.aiOptimizing = false
      this.aiStreamText = ''
    },

    openOptimizePreview(mode: 'selection' | 'clipboard') {
      this.optimizePreviewData = { mode, text: '', streaming: true }
    },

    updateOptimizePreview(text: string) {
      if (this.optimizePreviewData) {
        this.optimizePreviewData.text = text
      }
    },

    finishOptimizePreview() {
      if (this.optimizePreviewData) {
        this.optimizePreviewData.streaming = false
      }
    },

    closeOptimizePreview() {
      this.optimizePreviewData = null
    },

    showAiNotice(message: string) {
      this.aiNotice = message
    },

    clearAiNotice() {
      this.aiNotice = ''
    },

    showSettingsPanel() {
      this.showSettings = true
    },

    hideSettings() {
      this.showSettings = false
    },

    toggleSettings() {
      this.showSettings = !this.showSettings
    },

    openPromptEditor(prompt?: Prompt) {
      this.editingPrompt = prompt || null
      this.showPromptEditor = true
    },

    closePromptEditor() {
      this.showPromptEditor = false
      this.editingPrompt = null
    },

    openVariableForm(prompt: Prompt) {
      this.currentPrompt = prompt
      this.showVariableForm = true
    },

    closeVariableForm() {
      this.showVariableForm = false
      this.currentPrompt = null
    },

    openHelp() {
      this.showHelp = true
    },

    closeHelp() {
      this.showHelp = false
    },

    toggleHelp() {
      this.showHelp = !this.showHelp
    },

    openTemplateMarket() {
      this.showTemplateMarket = true
    },

    closeTemplateMarket() {
      this.showTemplateMarket = false
    },

    openSpaceEditor(space?: Space) {
      this.editingSpace = space || null
      this.showSpaceEditor = true
    },

    closeSpaceEditor() {
      this.showSpaceEditor = false
      this.editingSpace = null
    },

    openConfirmDialog(message: string, callback: () => void, title?: string) {
      this.confirmDialogMessage = message
      this.confirmDialogTitle = title || ''
      this.confirmDialogCallback = callback
      this.showConfirmDialog = true
    },

    closeConfirmDialog() {
      this.showConfirmDialog = false
      this.confirmDialogMessage = ''
      this.confirmDialogTitle = ''
      this.confirmDialogCallback = null
    },

    confirmAction() {
      if (this.confirmDialogCallback) {
        this.confirmDialogCallback()
      }
      this.closeConfirmDialog()
    },
  },
})
