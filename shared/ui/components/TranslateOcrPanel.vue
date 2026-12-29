<!--
  独立快捷翻译 & 截图 OCR 结果面板（桌面端 + 浏览器扩展端共用）
  严格独立于 AI 提示词优化；支持流式译文、语言切换、去 PDF 断行、复制、原位替换与置顶对照贴纸。
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { TranslateTargetLang } from '../../types'
import { removePdfLineBreaks } from '../../textClean'
import AppIcon from './AppIcon.vue'

const props = withDefaults(
  defineProps<{
    mode: 'translate' | 'ocr' | 'screenshot-translate'
    sourceText: string
    resultText: string
    targetLang: TranslateTargetLang
    streaming: boolean
    error: string
    canReplace?: boolean
    showSticker?: boolean
    imageDataUrl?: string
    showVisionRetry?: boolean
    compact?: boolean
  }>(),
  {
    canReplace: false,
    showSticker: true,
    imageDataUrl: '',
    showVisionRetry: false,
    compact: false,
  },
)

const emit = defineEmits<{
  close: []
  'update:sourceText': [value: string]
  'update:targetLang': [value: TranslateTargetLang]
  translate: []
  stop: []
  copy: [text: string]
  replace: [text: string]
  pinSticker: [title: string, content: string]
  openSettings: []
  retryVision: []
}>()

const { t } = useI18n()

const sourceExpanded = ref(props.mode !== 'screenshot-translate')
const cleanedTip = ref(false)

watch(
  () => props.mode,
  (m) => {
    sourceExpanded.value = m !== 'screenshot-translate'
  },
)

const panelTitle = computed(() => {
  if (props.mode === 'ocr') return t('translate.ocrTitle')
  if (props.mode === 'screenshot-translate') return t('translate.screenshotTitle')
  return t('translate.title')
})

const langs: TranslateTargetLang[] = ['auto', 'zh-CN', 'zh-TW', 'en', 'ja', 'ko']

const handleLangChange = (e: Event) => {
  const value = (e.target as HTMLSelectElement).value as TranslateTargetLang
  emit('update:targetLang', value)
  if (props.mode !== 'ocr' && (props.sourceText.trim() || props.imageDataUrl)) {
    emit('translate')
  }
}

const handleCleanPdfBreaks = () => {
  const next = removePdfLineBreaks(props.sourceText)
  if (next !== props.sourceText) {
    emit('update:sourceText', next)
    cleanedTip.value = true
    setTimeout(() => {
      cleanedTip.value = false
    }, 1500)
  }
}

const handlePinSticker = () => {
  const text = props.mode === 'ocr' ? props.sourceText : props.resultText || props.sourceText
  if (!text.trim()) return
  emit('pinSticker', panelTitle.value, text)
}
</script>

<template>
  <div class="fixed inset-0 z-40 flex items-center justify-center bg-black/35 backdrop-blur-[2px] p-3">
    <div class="w-full max-w-[540px] max-h-full flex flex-col rounded-xl bg-white dark:bg-background-dark text-foreground dark:text-foreground-dark border border-black/10 dark:border-white/15 shadow-2xl overflow-hidden">
      <!-- 顶栏 -->
      <div class="flex items-center justify-between gap-2 px-3.5 py-2.5 border-b border-black/5 dark:border-white/10 shrink-0">
        <div class="flex items-center gap-2 min-w-0">
          <AppIcon
            :name="mode === 'ocr' ? 'scan-text' : 'languages'"
            :size="15"
            class="text-primary shrink-0"
          />
          <span class="text-sm font-medium truncate">{{ panelTitle }}</span>
        </div>

        <div class="flex items-center gap-1.5 shrink-0">
          <select
            v-if="mode !== 'ocr'"
            :value="targetLang"
            class="px-2 py-1 rounded-md border border-black/10 dark:border-white/15 text-xs bg-surface/60 dark:bg-surface-dark/60 text-foreground dark:text-foreground-dark outline-none focus:border-primary"
            @change="handleLangChange"
          >
            <option
              v-for="lang in langs"
              :key="lang"
              :value="lang"
              class="bg-white dark:bg-background-dark"
            >
              {{ t(`translate.langs.${lang}`) }}
            </option>
          </select>

          <button
            class="p-1 rounded-md hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark transition-colors"
            :aria-label="t('common.close')"
            @click="emit('close')"
          >
            <AppIcon
              name="close"
              :size="15"
            />
          </button>
        </div>
      </div>

      <!-- 主体区域 -->
      <div class="flex-1 min-h-0 overflow-y-auto p-3.5 space-y-2.5">
        <!-- 截图缩略预览（截图识别/截图翻译模式） -->
        <div
          v-if="imageDataUrl && !compact"
          class="flex items-center gap-2 p-1.5 rounded-lg bg-surface/50 dark:bg-surface-dark/50 border border-black/5 dark:border-white/10"
        >
          <img
            :src="imageDataUrl"
            alt=""
            class="max-h-14 max-w-[160px] object-contain rounded border border-black/10 dark:border-white/10"
          >
          <button
            v-if="showVisionRetry && !streaming"
            class="ml-auto inline-flex items-center gap-1 px-2 py-1 rounded-md text-[11px] border border-black/10 dark:border-white/15 hover:bg-white dark:hover:bg-background-dark text-muted hover:text-primary"
            @click="emit('retryVision')"
          >
            <AppIcon
              name="sparkles"
              :size="12"
            />
            <span>{{ t('screenshot.retryVision') }}</span>
          </button>
        </div>

        <!-- 错误提示 -->
        <div
          v-if="error"
          class="flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-red-50 dark:bg-red-950/60 border border-red-200 dark:border-red-800 text-red-700 dark:text-red-300 text-xs"
        >
          <span class="break-words min-w-0 flex-1">{{ error }}</span>
          <button
            class="shrink-0 px-2 py-0.5 rounded border border-red-300 dark:border-red-700 hover:bg-red-100 dark:hover:bg-red-900/50 font-medium"
            @click="emit('openSettings')"
          >
            {{ t('optimizer.openSettings') }}
          </button>
        </div>

        <!-- OCR 模式：直接编辑提取文字 -->
        <template v-if="mode === 'ocr'">
          <textarea
            :value="sourceText"
            :placeholder="t('translate.sourcePlaceholder')"
            class="w-full min-h-[160px] p-2.5 rounded-lg border border-black/10 dark:border-white/15 bg-surface/30 dark:bg-black/20 text-sm leading-relaxed outline-none focus:border-primary resize-y"
            @input="emit('update:sourceText', ($event.target as HTMLTextAreaElement).value)"
          />
          <div
            v-if="cleanedTip"
            class="text-[11px] text-green-600 dark:text-green-400"
          >
            {{ t('textClean.cleanedNotice') }}
          </div>
        </template>

        <!-- 翻译 / 截图翻译模式 -->
        <template v-else>
          <div>
            <div class="flex items-center justify-between mb-1">
              <button
                class="inline-flex items-center gap-1 text-[11px] text-muted hover:text-foreground dark:hover:text-foreground-dark"
                @click="sourceExpanded = !sourceExpanded"
              >
                <AppIcon
                  :name="sourceExpanded ? 'chevron-up' : 'chevron-down'"
                  :size="12"
                />
                <span>{{ sourceExpanded ? t('translate.hideSource') : t('translate.showSource') }}</span>
              </button>
              <button
                v-if="sourceExpanded && !streaming"
                class="text-[11px] text-primary hover:underline font-medium disabled:opacity-40"
                :disabled="!sourceText.trim() && !imageDataUrl"
                @click="emit('translate')"
              >
                {{ t('translate.translateNow') }}
              </button>
            </div>

            <textarea
              v-if="sourceExpanded"
              :value="sourceText"
              :placeholder="t('translate.sourcePlaceholder')"
              class="w-full min-h-[72px] p-2 rounded-lg border border-black/10 dark:border-white/15 bg-surface/30 dark:bg-black/20 text-xs leading-relaxed outline-none focus:border-primary resize-y"
              @input="emit('update:sourceText', ($event.target as HTMLTextAreaElement).value)"
            />
          </div>

          <div class="rounded-lg border border-black/10 dark:border-white/15 bg-surface/40 dark:bg-surface-dark/40 p-3 min-h-[96px] max-h-[200px] overflow-y-auto">
            <div
              v-if="streaming && !resultText"
              class="flex items-center gap-2 text-xs text-muted"
            >
              <AppIcon
                name="sparkles"
                :size="13"
                class="text-primary animate-pulse"
              />
              <span>{{ t('translate.translating') }}</span>
            </div>
            <pre
              v-else-if="resultText"
              class="whitespace-pre-wrap break-words font-sans text-sm leading-relaxed select-text"
            >{{ resultText }}</pre>
            <p
              v-else
              class="text-xs text-muted/75"
            >
              {{ t('translate.resultPlaceholder') }}
            </p>
          </div>
        </template>
      </div>

      <!-- 底部操作栏 -->
      <div class="flex items-center justify-between gap-2 px-3.5 py-2.5 border-t border-black/5 dark:border-white/10 bg-surface/40 dark:bg-surface-dark/30 shrink-0 flex-wrap">
        <div class="flex items-center gap-1.5">
          <button
            v-if="mode === 'ocr'"
            class="px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/15 hover:bg-white dark:hover:bg-background-dark disabled:opacity-40"
            :disabled="!sourceText.trim()"
            @click="handleCleanPdfBreaks"
          >
            {{ t('textClean.cleanPdfBreaks') }}
          </button>
          <button
            v-if="mode === 'ocr'"
            class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-xs border border-primary/30 text-primary bg-primary/10 hover:bg-primary/15 disabled:opacity-40"
            :disabled="!sourceText.trim()"
            @click="emit('translate')"
          >
            <AppIcon
              name="languages"
              :size="12"
            />
            <span>{{ t('translate.translateNow') }}</span>
          </button>
          <button
            v-if="mode !== 'ocr' && sourceText.trim()"
            class="px-2 py-1 rounded-md text-xs text-muted hover:text-foreground dark:hover:text-foreground-dark"
            @click="emit('copy', sourceText)"
          >
            {{ t('translate.copySource') }}
          </button>
        </div>

        <div class="flex items-center gap-1.5 flex-wrap justify-end">
          <button
            v-if="streaming"
            class="px-2.5 py-1 rounded-md text-xs border border-red-300 dark:border-red-700 text-red-600 dark:text-red-300 hover:bg-red-50 dark:hover:bg-red-950/50"
            @click="emit('stop')"
          >
            {{ t('translate.stop') }}
          </button>

          <button
            v-if="showSticker"
            class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/15 hover:bg-white dark:hover:bg-background-dark disabled:opacity-40"
            :disabled="!(mode === 'ocr' ? sourceText : (resultText || sourceText)).trim()"
            @click="handlePinSticker"
          >
            <AppIcon
              name="pin"
              :size="12"
            />
            <span>{{ t('preview.stickerShort') }}</span>
          </button>

          <button
            v-if="canReplace && mode !== 'ocr'"
            class="px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/15 hover:bg-white dark:hover:bg-background-dark disabled:opacity-40"
            :disabled="!resultText.trim() || streaming"
            @click="emit('replace', resultText)"
          >
            {{ t('translate.replaceSelection') }}
          </button>

          <button
            class="inline-flex items-center gap-1 px-3 py-1 rounded-md text-xs bg-primary text-white hover:bg-primary-hover font-medium disabled:opacity-40"
            :disabled="!(mode === 'ocr' ? sourceText : resultText).trim()"
            @click="emit('copy', mode === 'ocr' ? sourceText : resultText)"
          >
            <AppIcon
              name="copy"
              :size="12"
            />
            <span>{{ mode === 'ocr' ? t('clipboardHistory.copy') : t('translate.copyTranslation') }}</span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
