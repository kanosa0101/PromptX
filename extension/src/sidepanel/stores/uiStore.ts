/**
 * UI Store - 扩展端 UI 状态管理
 */

import { defineStore } from 'pinia'
import type { Prompt, TranslateTargetLang, Variable } from '@/types'

export type ExtensionWorkspaceTab = 'prompts' | 'clipboard'

export interface ExtensionTranslateModal {
  sourceText: string
  resultText: string
  targetLang: TranslateTargetLang
  streaming: boolean
  error: string
  canReplace: boolean
}

export const useUiStore = defineStore('ui', {
  state: () => ({
    activeTab: 'prompts' as ExtensionWorkspaceTab,
    showPreviewPane: false,
    showVariableForm: false,
    currentPrompt: null as Prompt | null,
    currentVariables: [] as Variable[],
    showEditor: false,
    editingPrompt: null as Prompt | null,
    showSettings: false,
    showHelp: false,
    showTemplateMarket: false,
    showSpaceEditor: false,
    showConfirmDialog: false,
    confirmDialogTitle: '' as string,
    confirmDialogMessage: '' as string,
    confirmDialogCallback: null as (() => void) | null,
    aiOptimizing: false,
    aiStreamText: '',
    aiError: '',
    optimizePreviewData: null as null | { mode: 'selection' | 'clipboard'; text: string; streaming: boolean },
    translateModal: null as ExtensionTranslateModal | null,
  }),

  actions: {
    openVariableForm(prompt: Prompt, variables: Variable[]) {
      this.showVariableForm = true
      this.currentPrompt = prompt
      this.currentVariables = variables
    },
    closeVariableForm() {
      this.showVariableForm = false
      this.currentPrompt = null
      this.currentVariables = []
    },
    openEditor(prompt?: Prompt) {
      this.showEditor = true
      this.editingPrompt = prompt || null
    },
    closeEditor() {
      this.showEditor = false
      this.editingPrompt = null
    },
    openSettings() {
      this.showSettings = true
    },
    closeSettings() {
      this.showSettings = false
    },
    openHelp() {
      this.showHelp = true
    },
    closeHelp() {
      this.showHelp = false
    },
    openTemplateMarket() {
      this.showTemplateMarket = true
    },
    closeTemplateMarket() {
      this.showTemplateMarket = false
    },
    openSpaceEditor() {
      this.showSpaceEditor = true
    },
    closeSpaceEditor() {
      this.showSpaceEditor = false
    },
    openConfirmDialog(message: string, callback: () => void, title?: string) {
      this.showConfirmDialog = true
      this.confirmDialogTitle = title || ''
      this.confirmDialogMessage = message
      this.confirmDialogCallback = callback
    },
    closeConfirmDialog() {
      this.showConfirmDialog = false
      this.confirmDialogTitle = ''
      this.confirmDialogMessage = ''
      this.confirmDialogCallback = null
    },
    confirmAction() {
      if (this.confirmDialogCallback) {
        this.confirmDialogCallback()
      }
      this.closeConfirmDialog()
    },
    startAiOptimizing() {
      this.aiOptimizing = true
      this.aiStreamText = ''
      this.aiError = ''
    },
    stopAiOptimizing() {
      this.aiOptimizing = false
      this.aiStreamText = ''
    },
    updateAiStream(text: string) {
      this.aiStreamText = text
    },
    showAiError(message: string) {
      this.aiError = message
    },
    clearAiError() {
      this.aiError = ''
    },
    openOptimizePreview(mode: 'selection' | 'clipboard', text: string) {
      this.optimizePreviewData = { mode, text, streaming: false }
    },
    closeOptimizePreview() {
      this.optimizePreviewData = null
    },
    setActiveTab(tab: ExtensionWorkspaceTab) {
      this.activeTab = tab
    },
    togglePreviewPane(force?: boolean) {
      this.showPreviewPane = typeof force === 'boolean' ? force : !this.showPreviewPane
    },
    openTranslateModal(initial: Partial<ExtensionTranslateModal> & { targetLang: TranslateTargetLang }) {
      this.translateModal = {
        sourceText: initial.sourceText ?? '',
        resultText: initial.resultText ?? '',
        targetLang: initial.targetLang,
        streaming: initial.streaming ?? false,
        error: initial.error ?? '',
        canReplace: initial.canReplace ?? false,
      }
    },
    patchTranslateModal(updates: Partial<ExtensionTranslateModal>) {
      if (this.translateModal) {
        Object.assign(this.translateModal, updates)
      }
    },
    closeTranslateModal() {
      this.translateModal = null
    },
  },
})
