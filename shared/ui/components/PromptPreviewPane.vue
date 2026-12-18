<!--
  提示词右栏实时预览与快速输出面板（桌面端双栏 & 扩展端详情共用）
  展示完整正文、标签、空间归属、系统/自定义变量快捷填写与一键动作（粘贴/仅复制/贴到屏幕/编辑）。
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Prompt, Space } from '../../types'
import { replaceVariables } from '../../variable'
import AppIcon from './AppIcon.vue'
import SpaceIcon from './SpaceIcon.vue'

const props = withDefaults(
  defineProps<{
    prompt: Prompt | null
    spaces?: Space[]
    clipboardPreview?: string
    showSticker?: boolean
  }>(),
  {
    spaces: undefined,
    clipboardPreview: undefined,
    showSticker: true,
  },
)

const emit = defineEmits<{
  paste: [prompt: Prompt, resolvedText?: string]
  copyOnly: [prompt: Prompt, resolvedText?: string]
  pinSticker: [prompt: Prompt, resolvedText?: string]
  edit: [prompt: Prompt]
  togglePin: [prompt: Prompt]
}>()

const { t } = useI18n()

const customVarValues = ref<Record<string, string>>({})

const customVariables = computed(() =>
  (props.prompt?.variables ?? []).filter((v) => v.type === 'custom'),
)

watch(
  () => props.prompt?.id,
  () => {
    const next: Record<string, string> = {}
    for (const v of customVariables.value) {
      if (v.defaultValue) {
        next[v.name] = v.defaultValue
      }
    }
    customVarValues.value = next
  },
  { immediate: true },
)

const resolvedContent = computed(() => {
  if (!props.prompt) return ''
  if (customVariables.value.length === 0 && !props.clipboardPreview) {
    return props.prompt.content
  }
  const merged: Record<string, string> = { ...customVarValues.value }
  if (props.clipboardPreview) {
    merged.clipboard = props.clipboardPreview
  }
  return replaceVariables(props.prompt.content, merged)
})

const canDirectResolve = computed(() => {
  if (!props.prompt) return false
  if (customVariables.value.length === 0) return true
  return customVariables.value.every((v) => !!customVarValues.value[v.name]?.trim())
})

const spaceInfo = computed(() => props.spaces?.find((s) => s.id === props.prompt?.spaceId))

const handleAction = (mode: 'paste' | 'copyOnly' | 'pinSticker') => {
  if (!props.prompt) return
  const text = customVariables.value.length > 0 && canDirectResolve.value
    ? resolvedContent.value
    : undefined
  if (mode === 'paste') emit('paste', props.prompt, text)
  else if (mode === 'copyOnly') emit('copyOnly', props.prompt, text)
  else emit('pinSticker', props.prompt, text ?? props.prompt.content)
}
</script>

<template>
  <aside class="flex flex-col h-full min-h-0 bg-surface/35 dark:bg-surface-dark/25 border-l border-black/5 dark:border-white/5 p-3">
    <template v-if="prompt">
      <!-- 顶部标题与空间/状态栏 -->
      <div class="flex items-start justify-between gap-2 pb-2 border-b border-black/5 dark:border-white/5 shrink-0">
        <div class="min-w-0">
          <div class="flex items-center gap-1.5">
            <h4 class="text-sm font-semibold text-foreground dark:text-foreground-dark truncate">
              {{ prompt.title }}
            </h4>
            <span
              v-if="prompt.pinned"
              class="inline-flex items-center gap-0.5 px-1.5 py-0.5 rounded bg-primary/15 text-primary text-[10px] font-medium shrink-0"
            >
              <AppIcon
                name="pin"
                :size="10"
              />
              {{ t('preview.pinnedLabel') }}
            </span>
          </div>
          <div class="flex items-center gap-2 mt-1 text-[11px] text-muted">
            <span
              v-if="spaceInfo"
              class="inline-flex items-center gap-1"
            >
              <SpaceIcon
                :icon="spaceInfo.icon"
                :size="11"
              />
              <span>{{ spaceInfo.name }}</span>
            </span>
            <span>· {{ t('preview.metadataUses', { count: prompt.usageCount }) }}</span>
          </div>
        </div>
        <div class="flex items-center gap-1 shrink-0">
          <button
            class="p-1 rounded-md hover:bg-surface dark:hover:bg-surface-dark transition-colors"
            :class="prompt.pinned ? 'text-primary' : 'text-muted hover:text-foreground dark:hover:text-foreground-dark'"
            :title="prompt.pinned ? t('preview.unpinTop') : t('preview.pinTop')"
            @click="emit('togglePin', prompt)"
          >
            <AppIcon
              name="pin"
              :size="13"
            />
          </button>
          <button
            class="p-1 rounded-md text-muted hover:text-primary hover:bg-surface dark:hover:bg-surface-dark transition-colors"
            :title="t('common.edit')"
            @click="emit('edit', prompt)"
          >
            <AppIcon
              name="edit"
              :size="13"
            />
          </button>
        </div>
      </div>

      <!-- 自定义变量内联快捷输入区 -->
      <div
        v-if="customVariables.length > 0"
        class="mt-2 p-2 rounded-lg bg-white/70 dark:bg-black/20 border border-black/5 dark:border-white/10 space-y-1.5 shrink-0"
      >
        <div class="text-[11px] font-medium text-primary">
          {{ t('preview.quickFillVars') }}
        </div>
        <div
          v-for="v in customVariables"
          :key="v.name"
          class="flex items-center gap-2"
        >
          <label class="text-[11px] text-muted w-20 truncate shrink-0">{{ v.name }}</label>
          <input
            v-model="customVarValues[v.name]"
            type="text"
            :placeholder="v.defaultValue || v.name"
            class="flex-1 min-w-0 px-2 py-0.5 rounded border border-black/10 dark:border-white/10 bg-white dark:bg-background-dark text-xs outline-none focus:border-primary"
          >
        </div>
      </div>

      <!-- 完整正文实时预览 -->
      <div class="flex-1 min-h-0 overflow-y-auto mt-2 pr-1">
        <pre class="text-xs text-foreground/90 dark:text-foreground-dark/90 whitespace-pre-wrap break-words font-sans leading-relaxed select-text">{{ resolvedContent }}</pre>
      </div>

      <!-- 标签栏 -->
      <div
        v-if="prompt.tags.length > 0"
        class="flex flex-wrap gap-1 mt-2 pt-2 border-t border-black/5 dark:border-white/5 shrink-0"
      >
        <span
          v-for="tag in prompt.tags"
          :key="tag"
          class="text-[11px] px-1.5 py-0.5 rounded bg-white/80 dark:bg-surface-dark text-muted border border-black/5 dark:border-white/5"
        >
          {{ tag }}
        </span>
      </div>

      <!-- 底部多模式动作按钮 -->
      <div class="flex items-center gap-1.5 mt-2.5 pt-2 border-t border-black/5 dark:border-white/5 shrink-0">
        <button
          v-if="showSticker"
          class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark transition-colors"
          :title="t('preview.pinSticker')"
          @click="handleAction('pinSticker')"
        >
          <AppIcon
            name="layers"
            :size="12"
          />
          <span>{{ t('preview.stickerShort') }}</span>
        </button>
        <button
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark transition-colors ml-auto"
          :title="'Ctrl+Enter'"
          @click="handleAction('copyOnly')"
        >
          <AppIcon
            name="copy"
            :size="12"
          />
          <span>{{ t('preview.copyOnly') }}</span>
        </button>
        <button
          class="inline-flex items-center gap-1 px-3 py-1 rounded-md text-xs bg-primary text-white hover:bg-primary-hover transition-colors"
          :title="'Enter'"
          @click="handleAction('paste')"
        >
          <AppIcon
            name="arrow-right"
            :size="12"
          />
          <span>{{ t('preview.pasteNow') }}</span>
        </button>
      </div>
    </template>

    <div
      v-else
      class="flex-1 flex flex-col items-center justify-center text-center text-muted text-xs px-4"
    >
      <AppIcon
        name="columns"
        :size="24"
        class="opacity-35 mb-2"
      />
      <span>{{ t('preview.selectPromptHint') }}</span>
    </div>
  </aside>
</template>
