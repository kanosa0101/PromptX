<script setup lang="ts">
import { computed, onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { usePromptStore } from '@/stores/promptStore'
import { useClipboardStore } from '@/stores/clipboardStore'
import { useSettingsStore } from '@/stores/settingsStore'
import { useUiStore } from '@/stores/uiStore'
import { useAiOptimizer } from '@/composables/useAiOptimizer'
import { translateText, visionOcrImage, visionTranslateImage, describeAiError } from '@/services/ai'
import { stripMarkdown } from '@shared/textClean'
import type { Prompt, TranslateTargetLang } from '@/types'
import SearchBar from '@/components/SearchBar.vue'
import SpaceTabs from '@/components/SpaceTabs.vue'
import ResultList from '@/components/ResultList.vue'
import StatusBar from '@/components/StatusBar.vue'
import ClipboardHistoryView from '@/components/ClipboardHistoryView.vue'
import DesktopSticker from '@/components/DesktopSticker.vue'
import ScreenshotOverlay from '@/components/ScreenshotOverlay.vue'
import VariableForm from '@/components/VariableForm.vue'
import SettingsPanel from '@/components/SettingsPanel.vue'
import PromptEditor from '@/components/PromptEditor.vue'
import HelpPanel from '@/components/HelpPanel.vue'
import SpaceEditor from '@/components/SpaceEditor.vue'
import ConfirmDialog from '@shared/components/ConfirmDialog.vue'
import OptimizePreviewPanel from '@shared/ui/components/OptimizePreviewPanel.vue'
import TemplateMarketPanel from '@shared/ui/components/TemplateMarketPanel.vue'
import PromptPreviewPane from '@shared/ui/components/PromptPreviewPane.vue'
import TranslateOcrPanel from '@shared/ui/components/TranslateOcrPanel.vue'
import AppIcon from '@shared/ui/components/AppIcon.vue'
import type { MarketTemplate } from '@shared/templateMarket'
import { clearDraft } from '@shared/draft'
import { check as checkForAppUpdate } from '@tauri-apps/plugin-updater'
import { isTauri } from '@/utils/isTauri'

const { t } = useI18n()
const promptStore = usePromptStore()
const clipboardStore = useClipboardStore()
const settingsStore = useSettingsStore()
const uiStore = useUiStore()

const windowView = computed(() => new URLSearchParams(window.location.search).get('view'))

const aiOptimizer = useAiOptimizer()
let translateController: AbortController | null = null
let extraUnlistens: UnlistenFn[] = []

const aiConfig = () => ({
  aiBaseUrl: settingsStore.aiBaseUrl,
  aiApiKey: settingsStore.aiApiKey,
  aiModel: settingsStore.aiModel,
  optimizeTemplate: settingsStore.optimizeTemplate,
  optimizeThinking: settingsStore.optimizeThinking,
  aiPrivacyScrub: settingsStore.aiPrivacyScrub,
  translateTargetLang: settingsStore.translateTargetLang,
  visionOcrEnabled: settingsStore.visionOcrEnabled,
  visionModel: settingsStore.visionModel,
})

const stopTranslateStream = () => {
  translateController?.abort()
  translateController = null
  uiStore.patchTranslateModal({ streaming: false })
}

const runTextTranslation = async (
  sourceText: string,
  targetLang: TranslateTargetLang,
  mode: 'translate' | 'screenshot-translate' = 'translate',
  canReplace = false,
  imageDataUrl = '',
) => {
  translateController?.abort()
  const controller = new AbortController()
  translateController = controller

  uiStore.openTranslateModal({
    mode,
    sourceText,
    resultText: '',
    targetLang,
    streaming: Boolean(sourceText.trim()),
    error: '',
    canReplace,
    imageDataUrl,
  })

  if (!sourceText.trim()) return

  try {
    const result = await translateText(
      aiConfig(),
      sourceText,
      targetLang,
      controller.signal,
      (_delta, full) => {
        uiStore.patchTranslateModal({ resultText: full })
      },
    )
    uiStore.patchTranslateModal({ resultText: result, streaming: false })
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    if (msg !== '已取消') {
      uiStore.patchTranslateModal({ error: describeAiError(err, t), streaming: false })
    }
  } finally {
    if (translateController === controller) {
      translateController = null
    }
  }
}

const runVisionScreenshot = async (mode: 'ocr' | 'translate', imageDataUrl: string) => {
  translateController?.abort()
  const controller = new AbortController()
  translateController = controller
  const lang = settingsStore.translateTargetLang || 'auto'

  uiStore.openTranslateModal({
    mode: mode === 'ocr' ? 'ocr' : 'screenshot-translate',
    sourceText: '',
    resultText: '',
    targetLang: lang,
    streaming: true,
    error: '',
    canReplace: false,
    imageDataUrl,
  })

  try {
    if (mode === 'ocr') {
      const text = await visionOcrImage(aiConfig(), imageDataUrl, controller.signal, (_d, full) => {
        uiStore.patchTranslateModal({ sourceText: full })
      })
      uiStore.patchTranslateModal({ sourceText: text, streaming: false })
    } else {
      const translated = await visionTranslateImage(
        aiConfig(),
        imageDataUrl,
        lang,
        controller.signal,
        (_d, full) => {
          uiStore.patchTranslateModal({ resultText: full })
        },
      )
      uiStore.patchTranslateModal({ resultText: translated, streaming: false })
    }
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    if (msg !== '已取消') {
      uiStore.patchTranslateModal({ error: describeAiError(err, t), streaming: false })
    }
  } finally {
    if (translateController === controller) {
      translateController = null
    }
  }
}

const handleTranslatePanelTrigger = async () => {
  const modal = uiStore.translateModal
  if (!modal) return
  if (modal.mode === 'ocr') {
    await runTextTranslation(modal.sourceText, modal.targetLang, 'screenshot-translate', false, modal.imageDataUrl)
    return
  }
  if (!modal.sourceText.trim() && modal.imageDataUrl) {
    await runVisionScreenshot('translate', modal.imageDataUrl)
    return
  }
  await runTextTranslation(modal.sourceText, modal.targetLang, modal.mode, modal.canReplace, modal.imageDataUrl)
}

const handleTranslateReplace = async (text: string) => {
  uiStore.closeTranslateModal()
  if (isTauri()) {
    await invoke('translate_replace_selection', { text }).catch((err) => {
      uiStore.showAiError(err instanceof Error ? err.message : String(err))
    })
  } else {
    await navigator.clipboard.writeText(text)
  }
}

const handleClipboardOcrOrTranslate = async (mode: 'ocr' | 'translate') => {
  try {
    if (settingsStore.visionOcrEnabled) {
      const dataUrl = await clipboardStore.getClipboardImageDataUrl()
      await runVisionScreenshot(mode, dataUrl)
      return
    }
    const text = await clipboardStore.runClipboardOcr()
    if (!text) {
      uiStore.showAiError(t('clipboardHistory.ocrEmpty'))
      return
    }
    if (mode === 'ocr') {
      uiStore.openTranslateModal({
        mode: 'ocr',
        sourceText: text,
        targetLang: settingsStore.translateTargetLang || 'auto',
      })
    } else {
      await runTextTranslation(text, settingsStore.translateTargetLang || 'auto', 'screenshot-translate')
    }
  } catch (err) {
    uiStore.showAiError(
      t('clipboardHistory.ocrFailed', { error: err instanceof Error ? err.message : String(err) }),
    )
  }
}

const handleCleanClipboardMarkdown = async (rawText?: string, pasteNow = false) => {
  let text = rawText ?? ''
  if (!text) {
    if (isTauri()) {
      text = await invoke<string>('get_wakeup_clipboard').catch(() => '')
    } else {
      text = await navigator.clipboard.readText().catch(() => '')
    }
  }
  if (!text.trim()) {
    uiStore.showAiNotice(t('textClean.stripMarkdownEmpty'))
    window.setTimeout(() => uiStore.clearAiNotice(), 2200)
    return
  }
  const cleaned = stripMarkdown(text)
  if (isTauri()) {
    await invoke('clean_markdown_paste', { text: cleaned, pasteNow }).catch(() => {})
  } else {
    await navigator.clipboard.writeText(cleaned).catch(() => {})
  }
  uiStore.showAiNotice(t('textClean.stripMarkdownDone'))
  window.setTimeout(() => uiStore.clearAiNotice(), 2400)
}

const handleSavePrompt = async (prompt: Prompt) => {
  try {
    await promptStore.savePrompt(prompt)
    await promptStore.loadPrompts()
    clearDraft(prompt.id?.trim() || 'new')
    uiStore.closePromptEditor()
  } catch (error) {
    uiStore.showSystemNotice(t('settings.saveFailed', { error: error instanceof Error ? error.message : String(error) }))
  }
}

const handleMarketImport = async (template: MarketTemplate) => {
  try {
    await promptStore.createPrompt({
      title: template.title,
      content: template.content,
      tags: template.tags,
      spaceId: promptStore.currentSpaceId,
    })
    uiStore.closeTemplateMarket()
    uiStore.showAiNotice(t('market.imported', { title: template.title }))
    window.setTimeout(() => uiStore.clearAiNotice(), 3000)
  } catch (error) {
    uiStore.showSystemNotice(t('settings.saveFailed', { error: error instanceof Error ? error.message : String(error) }))
  }
}

const handlePreviewApply = async () => {
  const preview = uiStore.optimizePreviewData
  if (!preview || preview.streaming) return
  try {
    if (isTauri()) {
      if (preview.mode === 'clipboard') {
        await invoke('clipboard_optimize_apply_result', { text: preview.text })
      } else {
        await invoke('optimize_apply_result', { text: preview.text })
      }
    } else {
      await navigator.clipboard.writeText(preview.text)
    }
    uiStore.showAiNotice(t('optimizer.donePasted'))
    window.setTimeout(() => uiStore.clearAiNotice(), 3000)
  } catch (error) {
    uiStore.showAiError(t('settings.saveFailed', { error: error instanceof Error ? error.message : String(error) }))
  } finally {
    uiStore.closeOptimizePreview()
  }
}

const handlePreviewCancel = () => {
  const preview = uiStore.optimizePreviewData
  uiStore.closeOptimizePreview()
  if (isTauri()) {
    invoke(preview?.mode === 'clipboard' ? 'clipboard_optimize_cancel' : 'optimize_cancel').catch(() => {})
  }
}

const handlePreviewRegenerate = async () => {
  await aiOptimizer.regenerate()
}

const handleUseFallback = async () => {
  await aiOptimizer.useFallbackOptimize()
}

const handleRetryCapture = async () => {
  await aiOptimizer.retryCapture()
}

const openSettingsFromAiError = () => {
  uiStore.clearAiError()
  uiStore.closeTranslateModal()
  uiStore.showSettingsPanel()
}

const handleRegenerate = async () => {
  uiStore.clearAiNotice()
  uiStore.clearAiError()
  await aiOptimizer.regenerate()
}

const handleRestoreOriginalClipboard = async () => {
  await aiOptimizer.restoreOriginalClipboard()
}

const handleOpenSticker = (title: string, content: string) => {
  if (!isTauri() || !content) return
  invoke('open_sticker_window', { title, content }).catch(() => {})
}

const handleSaveClipboardAsPrompt = (text: string) => {
  uiStore.openPromptEditor({
    id: '',
    title: '',
    content: text,
    tags: [],
    spaceId: promptStore.currentSpaceId,
    variables: [],
    usageCount: 0,
    lastUsedAt: null,
    createdAt: '',
    updatedAt: '',
    favorite: false,
  })
}

const handleKeyDown = async (e: KeyboardEvent) => {
  if (windowView.value === 'screenshot' || windowView.value === 'sticker') {
    return
  }

  if (uiStore.translateModal) {
    if (e.key === 'Escape') {
      e.preventDefault()
      stopTranslateStream()
      uiStore.closeTranslateModal()
    }
    return
  }

  if ((e.ctrlKey || e.metaKey) && e.key === '\\') {
    e.preventDefault()
    if (uiStore.activeTab === 'prompts') {
      uiStore.toggleDualPane()
    }
    return
  }

  if (
    uiStore.showSettings ||
    uiStore.showPromptEditor ||
    uiStore.showVariableForm ||
    uiStore.showHelp ||
    uiStore.showTemplateMarket ||
    uiStore.showSpaceEditor ||
    uiStore.showConfirmDialog
  ) {
    if (e.key === 'Escape') {
      e.preventDefault()
      if (uiStore.showConfirmDialog) uiStore.closeConfirmDialog()
      else if (uiStore.showVariableForm) uiStore.closeVariableForm()
      else if (uiStore.showPromptEditor) uiStore.closePromptEditor()
      else if (uiStore.showSpaceEditor) uiStore.closeSpaceEditor()
      else if (uiStore.showSettings) uiStore.hideSettings()
      else if (uiStore.showHelp) uiStore.closeHelp()
      else if (uiStore.showTemplateMarket) uiStore.closeTemplateMarket()
    }
    return
  }

  if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && /^[1-9]$/.test(e.key)) {
    e.preventDefault()
    const idx = Number(e.key) - 1
    if (uiStore.activeTab === 'prompts') {
      const target = promptStore.filteredPrompts[idx]
      if (target) await promptStore.selectAndOutput(target)
    } else if (uiStore.activeTab === 'clipboard') {
      const target = clipboardStore.filteredEntries[idx]
      if (target) await clipboardStore.pasteText(target.text)
    }
    return
  }

  if (e.key === 'Escape') {
    e.preventDefault()
    if (uiStore.activeTab !== 'prompts') {
      uiStore.setActiveTab('prompts')
      return
    }
    if (isTauri()) {
      await invoke('hide_window')
    }
    return
  }

  if (uiStore.activeTab !== 'prompts') {
    return
  }

  if (e.key === 'ArrowDown') {
    e.preventDefault()
    promptStore.moveSelection(1)
    return
  }
  if (e.key === 'ArrowUp') {
    e.preventDefault()
    promptStore.moveSelection(-1)
    return
  }

  if (e.key === 'Enter') {
    e.preventDefault()
    const selected = promptStore.selectedPrompt
    if (selected) {
      await promptStore.selectAndOutput(selected, {
        copyOnly: e.ctrlKey || e.metaKey,
        plainOnly: e.shiftKey,
      })
    }
    return
  }

  if (e.key === 'Tab') {
    e.preventDefault()
    if (e.shiftKey) promptStore.prevSpace()
    else promptStore.nextSpace()
    return
  }

  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'p') {
    e.preventDefault()
    const selected = promptStore.selectedPrompt
    if (selected) await promptStore.togglePinPrompt(selected)
    return
  }

  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 't') {
    e.preventDefault()
    const selected = promptStore.selectedPrompt
    if (selected) handleOpenSticker(selected.title, selected.content)
    return
  }

  if ((e.ctrlKey || e.metaKey) && e.key === 'n') {
    e.preventDefault()
    uiStore.openPromptEditor()
    return
  }
  if ((e.ctrlKey || e.metaKey) && e.key === 'e') {
    e.preventDefault()
    const selected = promptStore.selectedPrompt
    if (selected) uiStore.openPromptEditor(selected)
    return
  }
  if ((e.ctrlKey || e.metaKey) && e.key === 'd') {
    e.preventDefault()
    const selected = promptStore.selectedPrompt
    if (selected) {
      uiStore.openConfirmDialog(
        t('confirmDialog.confirmDeletePrompt'),
        () => {
          promptStore.deletePrompt(selected.id)
        },
        t('confirmDialog.deletePromptTitle'),
      )
    }
    return
  }
  if ((e.ctrlKey || e.metaKey) && e.key === ',') {
    e.preventDefault()
    uiStore.toggleSettings()
  }
}

const handleSystemThemeChange = () => {
  if (settingsStore.theme === 'system') {
    settingsStore.applyTheme()
  }
}

const checkHotkeyStatus = async () => {
  if (!isTauri()) return
  try {
    const status = await invoke<{ name: string; hotkey: string; ok: boolean }[]>('get_hotkey_status')
    const failed = status.filter((s) => !s.ok)
    if (failed.length > 0) {
      uiStore.showSystemNotice(
        failed.map((s) => t('settings.hotkey.registerFailedStartup', { name: s.name, hotkey: s.hotkey })).join('；'),
      )
    } else {
      uiStore.clearSystemNotice()
    }
  } catch {
    // ignore
  }
}

const checkAppUpdate = async () => {
  if (!isTauri()) return
  try {
    const update = await checkForAppUpdate()
    if (update && !uiStore.systemNotice) {
      uiStore.showSystemNotice(t('settings.updater.startupNotice', { version: update.version }))
    }
  } catch {
    // ignore
  }
}

onMounted(async () => {
  await settingsStore.loadSettings()
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', handleSystemThemeChange)

  if (windowView.value === 'screenshot' || windowView.value === 'sticker') {
    return
  }

  await promptStore.loadPrompts()
  await checkHotkeyStatus()
  await aiOptimizer.start()

  if (isTauri()) {
    extraUnlistens = await Promise.all([
      listen('clipboard-history-updated', () => {
        clipboardStore.loadHistory()
      }),
      listen<{ text: string; canReplace: boolean }>('promptx-translate-captured', ({ payload }) => {
        runTextTranslation(
          payload.text || '',
          settingsStore.translateTargetLang || 'auto',
          'translate',
          Boolean(payload.canReplace),
        )
      }),
      listen<{ mode: 'ocr' | 'translate'; text: string; imageDataUrl: string }>(
        'promptx-screenshot-ocr',
        ({ payload }) => {
          if (!payload.text) {
            uiStore.openTranslateModal({
              mode: 'ocr',
              sourceText: '',
              error: t('clipboardHistory.ocrEmpty'),
              targetLang: settingsStore.translateTargetLang || 'auto',
              imageDataUrl: payload.imageDataUrl || '',
            })
            return
          }
          if (payload.mode === 'ocr') {
            uiStore.openTranslateModal({
              mode: 'ocr',
              sourceText: payload.text,
              targetLang: settingsStore.translateTargetLang || 'auto',
              imageDataUrl: payload.imageDataUrl || '',
            })
          } else {
            runTextTranslation(
              payload.text,
              settingsStore.translateTargetLang || 'auto',
              'screenshot-translate',
              false,
              payload.imageDataUrl || '',
            )
          }
        },
      ),
      listen<{ mode: 'ocr' | 'translate'; imageDataUrl: string }>(
        'promptx-screenshot-vision',
        ({ payload }) => {
          runVisionScreenshot(payload.mode, payload.imageDataUrl)
        },
      ),
      listen<{ mode: 'ocr' | 'translate'; error: string; imageDataUrl?: string }>(
        'promptx-screenshot-ocr-error',
        ({ payload }) => {
          uiStore.openTranslateModal({
            mode: payload.mode === 'ocr' ? 'ocr' : 'screenshot-translate',
            sourceText: '',
            error: t('clipboardHistory.ocrFailed', { error: payload.error }),
            targetLang: settingsStore.translateTargetLang || 'auto',
            imageDataUrl: payload.imageDataUrl || '',
          })
        },
      ),
      listen<{ text: string }>('promptx-clean-markdown-hotkey', ({ payload }) => {
        handleCleanClipboardMarkdown(payload.text, false)
      }),
    ])
  }

  checkAppUpdate()
  window.addEventListener('keydown', handleKeyDown)
  if (isTauri()) {
    invoke('ai_debug_log', {
      message: `[FE] ready. prompts: ${promptStore.prompts.length}, spaces: ${promptStore.spaces.length}`,
    }).catch(() => {})
  }
})

onUnmounted(() => {
  stopTranslateStream()
  aiOptimizer.stop()
  extraUnlistens.forEach((fn) => fn())
  extraUnlistens = []
  window.removeEventListener('keydown', handleKeyDown)
  window.matchMedia('(prefers-color-scheme: dark)').removeEventListener('change', handleSystemThemeChange)
})
</script>

<template>
  <ScreenshotOverlay v-if="windowView === 'screenshot'" />
  <DesktopSticker v-else-if="windowView === 'sticker'" />
  <div
    v-else
    class="app-container h-screen flex flex-col overflow-hidden rounded-xl bg-white dark:bg-background-dark text-foreground dark:text-foreground-dark border border-black/10 dark:border-white/10 shadow-2xl"
  >
    <div
      data-tauri-drag-region
      class="h-1.5 w-full shrink-0 cursor-move"
    />

    <!-- 系统通知横幅 -->
    <div
      v-if="uiStore.systemNotice"
      class="animate-fade-in fixed top-4 left-3 right-3 z-50 flex items-start justify-between gap-2 px-3 py-2 rounded-lg bg-amber-50/95 dark:bg-amber-950/95 backdrop-blur border border-amber-300/80 dark:border-amber-800 text-amber-700 dark:text-amber-300 text-xs shadow-lg"
    >
      <div class="flex items-start gap-1.5 min-w-0">
        <AppIcon
          name="alert-triangle"
          :size="14"
          class="shrink-0 mt-0.5"
        />
        <span class="leading-snug">{{ uiStore.systemNotice }}</span>
      </div>
      <button
        class="shrink-0 opacity-70 hover:opacity-100 p-0.5 rounded"
        @click="uiStore.clearSystemNotice"
      >
        <AppIcon
          name="close"
          :size="13"
        />
      </button>
    </div>

    <!-- 智能剪贴板候选横幅 -->
    <div
      v-if="uiStore.aiFallbackData"
      class="animate-fade-in fixed top-4 left-3 right-3 z-50 p-3 rounded-lg bg-amber-50/95 dark:bg-amber-950/95 backdrop-blur border border-amber-300/80 dark:border-amber-800 text-amber-900 dark:text-amber-200 text-xs shadow-xl flex flex-col gap-2"
    >
      <div class="flex items-center justify-between font-medium">
        <span class="flex items-center gap-1.5">
          <AppIcon
            name="lightbulb"
            :size="14"
            class="shrink-0 text-amber-500"
          />
          <span>{{ t('optimizer.fallbackNotice', { count: uiStore.aiFallbackData.text.length }) }}</span>
        </span>
        <button
          class="opacity-70 hover:opacity-100 p-0.5 rounded"
          @click="uiStore.clearAiFallback"
        >
          <AppIcon
            name="close"
            :size="13"
          />
        </button>
      </div>
      <div class="max-h-16 overflow-y-auto px-2 py-1 rounded bg-amber-100/60 dark:bg-amber-900/40 text-amber-800 dark:text-amber-300 font-mono text-[11px] truncate">
        {{ uiStore.aiFallbackData.text }}
      </div>
      <div class="flex justify-end gap-2 pt-1">
        <button
          class="px-2.5 py-1 rounded border border-amber-400 dark:border-amber-700 hover:bg-amber-200/50 dark:hover:bg-amber-900/50"
          @click="handleRetryCapture"
        >
          {{ t('optimizer.retryCapture') }}
        </button>
        <button
          class="px-3 py-1 rounded bg-primary text-white hover:bg-primary-hover font-medium shadow-sm"
          @click="handleUseFallback"
        >
          {{ t('optimizer.useClipboardOptimize') }}
        </button>
      </div>
    </div>

    <!-- AI 错误横幅 -->
    <div
      v-if="uiStore.aiError"
      class="animate-fade-in fixed top-4 left-3 right-3 z-50 flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-red-50/95 dark:bg-red-950/95 backdrop-blur border border-red-300/80 dark:border-red-800 text-red-700 dark:text-red-300 text-xs shadow-lg"
    >
      <div class="flex items-center gap-1.5 min-w-0 flex-1">
        <AppIcon
          name="alert-triangle"
          :size="14"
          class="shrink-0"
        />
        <span class="leading-snug break-words">{{ uiStore.aiError }}</span>
      </div>
      <div class="flex items-center gap-1.5 shrink-0">
        <button
          class="px-2 py-0.5 rounded border border-red-400 dark:border-red-700 bg-red-100/60 dark:bg-red-900/40 hover:bg-red-200/60 dark:hover:bg-red-800/60 text-red-800 dark:text-red-200 font-medium"
          @click="openSettingsFromAiError"
        >
          {{ t('optimizer.openSettings') }}
        </button>
        <button
          v-if="uiStore.lastOptimization?.originalText"
          class="px-2 py-0.5 rounded border border-red-400 dark:border-red-700 hover:bg-red-100 dark:hover:bg-red-900 text-red-800 dark:text-red-200 font-medium"
          @click="handleRegenerate"
        >
          {{ t('optimizer.retry') }}
        </button>
        <button
          class="shrink-0 opacity-70 hover:opacity-100 p-0.5 rounded"
          @click="uiStore.clearAiError"
        >
          <AppIcon
            name="close"
            :size="13"
          />
        </button>
      </div>
    </div>

    <!-- 成功提示横幅 -->
    <div
      v-if="uiStore.aiNotice"
      class="animate-fade-in fixed top-4 left-3 right-3 z-50 flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-green-50/95 dark:bg-green-950/95 backdrop-blur border border-green-300/80 dark:border-green-800 text-green-700 dark:text-green-300 text-xs shadow-lg"
    >
      <div class="flex items-center gap-2 min-w-0 flex-1">
        <AppIcon
          name="check-circle"
          :size="14"
          class="shrink-0"
        />
        <span class="truncate leading-snug">{{ uiStore.aiNotice }}</span>
      </div>
      <div class="flex items-center gap-1.5 shrink-0">
        <button
          v-if="uiStore.lastOptimization?.originalText"
          class="px-2 py-0.5 rounded border border-green-400 dark:border-green-700 hover:bg-green-100 dark:hover:bg-green-900 text-green-800 dark:text-green-200 font-medium"
          @click="handleRegenerate"
        >
          {{ t('optimizer.regenerate') }}
        </button>
        <button
          v-if="uiStore.lastOptimization?.originalClipboard && uiStore.lastOptimization.originalClipboard !== uiStore.lastOptimization.optimizedText"
          class="px-2 py-0.5 rounded border border-green-400 dark:border-green-700 hover:bg-green-100 dark:hover:bg-green-900 text-green-800 dark:text-green-200"
          :title="t('optimizer.restoreClipboardHint')"
          @click="handleRestoreOriginalClipboard"
        >
          {{ t('optimizer.restoreClipboard') }}
        </button>
        <button
          class="shrink-0 opacity-70 hover:opacity-100 p-0.5 rounded"
          @click="uiStore.clearAiNotice"
        >
          <AppIcon
            name="close"
            :size="13"
          />
        </button>
      </div>
    </div>

    <!-- AI 优化进行中 -->
    <div
      v-if="uiStore.aiOptimizing"
      class="animate-fade-in fixed bottom-3 left-3 right-3 z-50 flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-blue-50/95 dark:bg-blue-950/95 backdrop-blur border border-blue-300/80 dark:border-blue-800 text-blue-700 dark:text-blue-300 text-xs shadow-lg"
    >
      <div class="flex items-start gap-2 min-w-0 flex-1">
        <AppIcon
          name="sparkles"
          :size="14"
          class="shrink-0 mt-0.5 animate-pulse"
        />
        <div class="leading-snug min-w-0 flex-1">
          <div>{{ t('app.aiOptimizing') }}</div>
          <div
            v-if="uiStore.aiStreamText"
            class="text-xs opacity-70 truncate"
          >
            {{ uiStore.aiStreamText }}
          </div>
        </div>
      </div>
      <button
        class="shrink-0 px-2 py-0.5 rounded border border-blue-300 dark:border-blue-700 hover:bg-blue-100 dark:hover:bg-blue-900"
        @click="aiOptimizer.cancelOptimize()"
      >
        {{ t('app.cancelOptimize') }}
      </button>
    </div>

    <!-- 主界面 -->
    <div
      v-if="!uiStore.showSettings && !uiStore.showPromptEditor && !(uiStore.showVariableForm && uiStore.currentPrompt) && !uiStore.showHelp && !uiStore.showTemplateMarket && !uiStore.showSpaceEditor"
      class="flex-1 min-h-0 flex flex-col"
    >
      <SearchBar
        @open-translate="(text) => runTextTranslation(text, settingsStore.translateTargetLang || 'auto', 'translate', false)"
        @clean-markdown="handleCleanClipboardMarkdown(undefined, false)"
      />

      <template v-if="uiStore.activeTab === 'prompts'">
        <SpaceTabs />
        <div class="flex-1 min-h-0 flex overflow-hidden">
          <div class="flex-1 min-w-0 flex flex-col min-h-0">
            <ResultList />
          </div>
          <PromptPreviewPane
            v-if="uiStore.dualPane"
            class="w-[330px] shrink-0"
            :prompt="promptStore.selectedPrompt ?? null"
            :spaces="promptStore.spaces"
            @paste="(p, resolved) => promptStore.selectAndOutput(p, { resolvedOverride: resolved })"
            @copy-only="(p, resolved) => promptStore.selectAndOutput(p, { copyOnly: true, resolvedOverride: resolved })"
            @pin-sticker="(p, resolved) => handleOpenSticker(p.title, resolved ?? p.content)"
            @edit="(p) => uiStore.openPromptEditor(p)"
            @toggle-pin="(p) => promptStore.togglePinPrompt(p)"
          />
        </div>
        <StatusBar />
      </template>

      <ClipboardHistoryView
        v-else-if="uiStore.activeTab === 'clipboard'"
        @translate-text="(text) => runTextTranslation(text, settingsStore.translateTargetLang || 'auto', 'translate', false)"
        @save-as-prompt="handleSaveClipboardAsPrompt"
        @ocr-clipboard-image="handleClipboardOcrOrTranslate"
      />
    </div>

    <!-- 次级功能面板 -->
    <div
      v-else
      class="flex-1 min-h-0 overflow-y-auto"
    >
      <SpaceEditor
        v-if="uiStore.showSpaceEditor"
        :space="uiStore.editingSpace"
        @close="uiStore.closeSpaceEditor"
      />
      <HelpPanel
        v-if="uiStore.showHelp"
        @close="uiStore.closeHelp"
      />
      <TemplateMarketPanel
        v-if="uiStore.showTemplateMarket"
        @close="uiStore.closeTemplateMarket"
        @import="handleMarketImport"
      />
      <VariableForm
        v-if="uiStore.showVariableForm"
        :prompt="uiStore.currentPrompt"
        @confirm="promptStore.outputWithVariables"
        @cancel="uiStore.closeVariableForm"
      />
      <SettingsPanel
        v-if="uiStore.showSettings"
        @close="uiStore.hideSettings"
      />
      <PromptEditor
        v-if="uiStore.showPromptEditor"
        :prompt="uiStore.editingPrompt"
        @save="handleSavePrompt"
        @close="uiStore.closePromptEditor"
      />
    </div>

    <!-- 快捷翻译 / 截图 OCR / 截图翻译结果面板 -->
    <TranslateOcrPanel
      v-if="uiStore.translateModal"
      :mode="uiStore.translateModal.mode"
      :source-text="uiStore.translateModal.sourceText"
      :result-text="uiStore.translateModal.resultText"
      :target-lang="uiStore.translateModal.targetLang"
      :streaming="uiStore.translateModal.streaming"
      :error="uiStore.translateModal.error"
      :can-replace="uiStore.translateModal.canReplace"
      :image-data-url="uiStore.translateModal.imageDataUrl"
      :show-vision-retry="Boolean(uiStore.translateModal.imageDataUrl)"
      @update:source-text="(v) => uiStore.patchTranslateModal({ sourceText: v })"
      @update:target-lang="(v) => uiStore.patchTranslateModal({ targetLang: v })"
      @translate="handleTranslatePanelTrigger"
      @stop="stopTranslateStream"
      @copy="(text) => clipboardStore.copyText(text, false)"
      @replace="handleTranslateReplace"
      @pin-sticker="handleOpenSticker"
      @open-settings="openSettingsFromAiError"
      @retry-vision="() => uiStore.translateModal?.imageDataUrl && runVisionScreenshot(uiStore.translateModal.mode === 'ocr' ? 'ocr' : 'translate', uiStore.translateModal.imageDataUrl)"
      @close="stopTranslateStream(); uiStore.closeTranslateModal()"
    />

    <!-- AI 优化结果预览 -->
    <OptimizePreviewPanel
      v-if="uiStore.optimizePreviewData"
      :text="uiStore.optimizePreviewData.text"
      :streaming="uiStore.optimizePreviewData.streaming"
      :mode="uiStore.optimizePreviewData.mode"
      @apply="handlePreviewApply"
      @cancel="handlePreviewCancel"
      @regenerate="handlePreviewRegenerate"
    />

    <ConfirmDialog
      v-if="uiStore.showConfirmDialog"
      :title="uiStore.confirmDialogTitle"
      :message="uiStore.confirmDialogMessage"
      @confirm="uiStore.confirmAction"
      @cancel="uiStore.closeConfirmDialog"
    />
  </div>
</template>

<style scoped>
.app-container {
  user-select: none;
}
</style>
