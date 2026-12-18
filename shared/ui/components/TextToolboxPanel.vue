<!--
  独立本地文本工具箱面板（桌面端 + 浏览器扩展端共用）
  严格独立于 AI 快捷优化：所有 14 项操作均在本地确定性执行，毫秒级完成，不请求任何外部 AI。
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  TEXT_TRANSFORM_ACTIONS,
  applyTextTransform,
  type TextTransformCategory,
} from '../../textToolbox'
import type { TextTransformKind } from '../../types'
import AppIcon from './AppIcon.vue'

const props = withDefaults(
  defineProps<{
    initialText?: string
    compact?: boolean
    showSticker?: boolean
  }>(),
  {
    initialText: '',
    compact: false,
    showSticker: true,
  },
)

const emit = defineEmits<{
  copy: [text: string]
  paste: [text: string]
  sendToAi: [text: string]
  pinSticker: [text: string]
}>()

const { t } = useI18n()

const sourceText = ref(props.initialText)
const previousText = ref<string | null>(null)
const activeCategory = ref<'all' | TextTransformCategory>('all')
const statusMsg = ref<string | null>(null)
const errorMsg = ref<string | null>(null)

watch(
  () => props.initialText,
  (val) => {
    if (val && val !== sourceText.value && sourceText.value.trim() === '') {
      sourceText.value = val
    }
  },
)

const visibleActions = computed(() => {
  if (activeCategory.value === 'all') return TEXT_TRANSFORM_ACTIONS
  return TEXT_TRANSFORM_ACTIONS.filter((a) => a.category === activeCategory.value)
})

const runTransform = (kind: TextTransformKind) => {
  errorMsg.value = null
  const result = applyTextTransform(sourceText.value, kind)
  if (result.error) {
    errorMsg.value = `${t('toolbox.invalidJson')}: ${result.error}`
    return
  }
  if (result.changed) {
    previousText.value = sourceText.value
    sourceText.value = result.text
    statusMsg.value = t(`toolbox.actions.${toCamelKey(kind)}`)
    setTimeout(() => {
      statusMsg.value = null
    }, 1800)
  }
}

function toCamelKey(kind: TextTransformKind): string {
  return kind.replace(/_([a-z])/g, (_, ch: string) => ch.toUpperCase())
}

const undoLast = () => {
  if (previousText.value !== null) {
    sourceText.value = previousText.value
    previousText.value = null
  }
}
</script>

<template>
  <div class="flex flex-col h-full min-h-0 p-3 gap-2.5 bg-white dark:bg-background-dark text-foreground dark:text-foreground-dark">
    <div class="flex items-center justify-between gap-2 shrink-0">
      <div class="flex items-center gap-1.5 min-w-0">
        <AppIcon
          name="scissors"
          :size="14"
          class="text-primary shrink-0"
        />
        <span class="text-xs font-medium truncate">{{ t('toolbox.title') }}</span>
        <span
          v-if="!compact"
          class="text-[11px] text-muted truncate"
        >· {{ t('toolbox.subtitle') }}</span>
      </div>
      <div class="flex items-center gap-1 shrink-0">
        <button
          v-if="previousText !== null"
          class="px-2 py-0.5 rounded text-[11px] border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark"
          @click="undoLast"
        >
          {{ t('toolbox.undo') }}
        </button>
        <button
          v-if="sourceText"
          class="px-2 py-0.5 rounded text-[11px] text-muted hover:text-error"
          @click="sourceText = ''; previousText = null; errorMsg = null"
        >
          {{ t('toolbox.clear') }}
        </button>
      </div>
    </div>

    <!-- 分类筛选条 -->
    <div class="flex items-center gap-1 shrink-0 flex-wrap">
      <button
        v-for="cat in (['all', 'clean', 'format', 'case'] as const)"
        :key="cat"
        class="px-2.5 py-0.5 rounded-full text-[11px] font-medium transition-colors"
        :class="activeCategory === cat
          ? 'bg-primary text-white'
          : 'bg-surface/80 dark:bg-surface-dark/80 text-muted hover:text-foreground dark:hover:text-foreground-dark'"
        @click="activeCategory = cat"
      >
        {{ cat === 'all' ? t('toolbox.allCategories') : t(`toolbox.categories.${cat}`) }}
      </button>
      <span
        v-if="statusMsg"
        class="ml-auto text-[11px] text-green-600 dark:text-green-400"
      >✓ {{ statusMsg }}</span>
      <span
        v-else-if="errorMsg"
        class="ml-auto text-[11px] text-error truncate max-w-[55%]"
      >{{ errorMsg }}</span>
    </div>

    <!-- 14 项确定性动作网格 -->
    <div class="flex flex-wrap gap-1.5 shrink-0">
      <button
        v-for="action in visibleActions"
        :key="action.id"
        class="px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 bg-surface/50 dark:bg-surface-dark/50 hover:bg-primary/10 hover:border-primary/40 hover:text-primary transition-colors"
        :disabled="!sourceText.trim()"
        @click="runTransform(action.id)"
      >
        {{ t(action.labelKey) }}
      </button>
    </div>

    <!-- 待处理文本 / 实时转换区 -->
    <textarea
      v-model="sourceText"
      :placeholder="t('toolbox.inputPlaceholder')"
      class="flex-1 min-h-[84px] w-full p-2.5 rounded-lg border border-black/10 dark:border-white/10 bg-surface/30 dark:bg-black/20 text-xs font-mono leading-relaxed outline-none focus:border-primary resize-none"
    />

    <!-- 底部动作条 -->
    <div class="flex items-center justify-between gap-2 shrink-0 flex-wrap">
      <span class="text-[11px] text-muted">{{ sourceText.length }} {{ t('toolbox.chars') }}</span>
      <div class="flex items-center gap-1.5 flex-wrap justify-end">
        <button
          v-if="showSticker"
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark disabled:opacity-40"
          :disabled="!sourceText"
          @click="emit('pinSticker', sourceText)"
        >
          <AppIcon
            name="pin"
            :size="12"
          />
          <span>{{ t('toolbox.pin') }}</span>
        </button>
        <button
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark disabled:opacity-40"
          :disabled="!sourceText"
          @click="emit('sendToAi', sourceText)"
        >
          <AppIcon
            name="sparkles"
            :size="12"
            class="text-primary"
          />
          <span>{{ t('toolbox.sendToAi') }}</span>
        </button>
        <button
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark disabled:opacity-40"
          :disabled="!sourceText"
          @click="emit('copy', sourceText)"
        >
          <AppIcon
            name="copy"
            :size="12"
          />
          <span>{{ t('toolbox.copyResult') }}</span>
        </button>
        <button
          class="inline-flex items-center gap-1 px-3 py-1 rounded-md text-xs bg-primary text-white hover:bg-primary-hover disabled:opacity-40"
          :disabled="!sourceText"
          @click="emit('paste', sourceText)"
        >
          <AppIcon
            name="arrow-right"
            :size="12"
          />
          <span>{{ t('toolbox.applyAndPaste') }}</span>
        </button>
      </div>
    </div>
  </div>
</template>
