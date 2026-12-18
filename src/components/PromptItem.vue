<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { SearchResult } from '@/types'
import { highlightMatches, truncate } from '@/composables/useSearch'
import { useUiStore } from '@/stores/uiStore'
import { usePromptStore } from '@/stores/promptStore'
import AppIcon from '@shared/ui/components/AppIcon.vue'

const props = defineProps<{
  prompt: SearchResult
  selected: boolean
  index?: number
}>()

defineEmits<{
  click: []
}>()

const { t } = useI18n()
const uiStore = useUiStore()
const promptStore = usePromptStore()

// 格式化匹配高亮
const formatTitle = (prompt: SearchResult) => {
  const titleMatches = prompt.matches?.filter((m) => m.key === 'title')
  return highlightMatches(prompt.title, titleMatches)
}

// 格式化内容摘要
const formatContent = (prompt: SearchResult) => {
  const contentMatches = prompt.matches?.filter((m) => m.key === 'content')
  const truncated = truncate(prompt.content, 80)
  return highlightMatches(truncated, contentMatches)
}

// 格式化创建日期（YYYY-MM-DD）
const formatDate = (iso: string) => (iso ? iso.slice(0, 10) : '')

// 格式化变量显示
const formatVariables = (variables: { name: string }[]) => {
  return variables.map(v => '{{' + v.name + '}}').join(' ')
}

// 编辑
const handleEdit = () => {
  uiStore.openPromptEditor(props.prompt)
}

// 收藏/取消收藏（收藏项在列表中置顶展示）
const handleToggleFavorite = () => {
  promptStore.updatePrompt(props.prompt.id, { favorite: !props.prompt.favorite })
}

// 置顶/取消置顶
const handleTogglePin = () => {
  promptStore.togglePinPrompt(props.prompt)
}

// 删除
const handleDelete = () => {
  uiStore.openConfirmDialog(
    t('confirmDialog.confirmDeletePrompt'),
    () => {
      promptStore.deletePrompt(props.prompt.id)
    },
    t('confirmDialog.deletePromptTitle')
  )
}
</script>

<template>
  <div
    class="prompt-item px-4 py-3 cursor-pointer transition-all duration-150 relative mx-2 my-0.5 rounded-lg border"
    role="option"
    :aria-selected="selected"
    :class="[
      selected
        ? 'bg-primary/10 dark:bg-primary-dark/20 border-primary/40 shadow-sm'
        : 'border-transparent hover:bg-surface/60 dark:hover:bg-surface-dark/60'
    ]"
    @click="$emit('click')"
  >
    <!-- 操作按钮（选中时显示） -->
    <div
      v-if="selected"
      class="absolute right-2.5 top-2.5 flex gap-1"
    >
      <button
        class="p-1.5 rounded-md transition-colors hover:bg-primary/15 text-muted hover:text-primary flex items-center justify-center"
        :aria-label="t('common.edit')"
        :title="t('promptItem.editTooltip')"
        @click.stop="handleEdit"
      >
        <AppIcon
          name="edit"
          :size="13"
        />
      </button>
      <button
        class="p-1.5 rounded-md transition-colors hover:bg-error/15 text-muted hover:text-error flex items-center justify-center"
        :aria-label="t('common.delete')"
        :title="t('promptItem.deleteTooltip')"
        @click.stop="handleDelete"
      >
        <AppIcon
          name="trash"
          :size="13"
        />
      </button>
    </div>

    <!-- 标题与内容摘要：内容经 highlightMatches 转义（shared/search.ts，有 XSS 测试覆盖） -->
    <div class="flex items-center gap-1.5 min-w-0 pr-16">
      <span
        v-if="index !== undefined && index < 9"
        class="shrink-0 text-[10px] font-mono px-1 py-0 rounded bg-surface dark:bg-surface-dark text-muted"
      >#{{ index + 1 }}</span>
      <AppIcon
        v-if="prompt.pinned"
        name="pin"
        :size="12"
        class="text-primary shrink-0"
      />
      <!-- eslint-disable vue/no-v-html -->
      <div
        class="font-medium text-sm text-foreground dark:text-foreground-dark truncate"
        v-html="formatTitle(prompt)"
      />
      <!-- eslint-enable vue/no-v-html -->
    </div>
    <!-- eslint-disable vue/no-v-html -->
    <div
      class="text-xs text-muted mt-1 line-clamp-1"
      v-html="formatContent(prompt)"
    />
    <!-- eslint-enable vue/no-v-html -->

    <!-- 标签 + 创建日期 -->
    <div class="flex items-center justify-between gap-2 mt-2">
      <div class="flex flex-wrap gap-1 min-w-0">
        <span
          v-for="tag in prompt.tags"
          :key="tag"
          class="text-xs px-2 py-0.5 rounded-md bg-surface/60 dark:bg-surface-dark/60 border border-black/5 dark:border-white/10 text-muted"
        >
          {{ tag }}
        </span>
      </div>
      <button
        class="shrink-0 p-0.5 rounded transition-colors flex items-center justify-center"
        :class="prompt.pinned ? 'text-primary' : 'text-muted/45 hover:text-primary'"
        :aria-label="prompt.pinned ? t('preview.unpinTop') : t('preview.pinTop')"
        :title="prompt.pinned ? t('preview.unpinTop') : t('preview.pinTop')"
        @click.stop="handleTogglePin"
      >
        <AppIcon
          name="pin"
          :size="12"
        />
      </button>
      <button
        class="shrink-0 p-0.5 rounded transition-colors flex items-center justify-center"
        :class="prompt.favorite ? 'text-amber-400' : 'text-muted/50 hover:text-amber-400'"
        :aria-label="prompt.favorite ? t('promptItem.unfavorite') : t('promptItem.favorite')"
        :title="prompt.favorite ? t('promptItem.unfavorite') : t('promptItem.favoriteHint')"
        @click.stop="handleToggleFavorite"
      >
        <AppIcon
          name="star"
          :size="13"
          :filled="prompt.favorite"
        />
      </button>
      <span
        class="shrink-0 text-xs text-muted/60"
        :title="t('promptItem.createdAt', { date: prompt.createdAt })"
      >{{ formatDate(prompt.createdAt) }}</span>
    </div>

    <!-- 变量提示 -->
    <div
      v-if="prompt.variables.length > 0"
      class="text-xs text-primary mt-1.5 font-mono"
    >
      {{ formatVariables(prompt.variables) }}
    </div>
  </div>
</template>