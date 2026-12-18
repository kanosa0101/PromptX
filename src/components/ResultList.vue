<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePromptStore } from '@/stores/promptStore'
import PromptItem from '@/components/PromptItem.vue'
import emptyPromptsImg from '@shared/ui/assets/empty-prompts.png'

const { t } = useI18n()
const promptStore = usePromptStore()

const filteredPrompts = computed(() => promptStore.filteredPrompts)
const selectedIndex = computed(() => promptStore.selectedIndex)

// 点击选中项（不直接输出，Enter 才输出）
const onItemClick = (index: number) => {
  promptStore.moveSelection(index - promptStore.selectedIndex)
}
</script>

<template>
  <div
    class="result-list flex-1 min-h-0 overflow-y-auto py-1 bg-white dark:bg-background-dark"
    role="listbox"
    :aria-label="t('search.listLabel')"
  >
    <!-- 结果列表 -->
    <PromptItem
      v-for="(prompt, index) in filteredPrompts"
      :key="prompt.id"
      :prompt="prompt"
      :index="index"
      :selected="index === selectedIndex"
      @click="onItemClick(index)"
    />

    <!-- 空状态 -->
    <div
      v-if="filteredPrompts.length === 0"
      class="empty-state h-full min-h-[200px] flex flex-col items-center justify-center px-6 py-6 text-center"
    >
      <img
        :src="emptyPromptsImg"
        alt=""
        aria-hidden="true"
        class="w-32 h-[86px] object-contain mb-2.5 opacity-90 dark:opacity-85 select-none pointer-events-none"
      >
      <p class="text-foreground/80 dark:text-foreground-dark/80 text-sm font-medium">
        {{ t('search.noResults') }}
      </p>
      <p class="text-xs text-muted/75 mt-1">
        {{ t('search.createHint') }}
      </p>
    </div>
  </div>
</template>