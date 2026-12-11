<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePromptStore } from '@/stores/promptStore'
import { useUiStore } from '@/stores/uiStore'
import AppIcon from '@shared/ui/components/AppIcon.vue'
import SpaceIcon from '@shared/ui/components/SpaceIcon.vue'

const { t } = useI18n()
const promptStore = usePromptStore()
const uiStore = useUiStore()

const spaces = computed(() => promptStore.spaces)
const currentSpaceId = computed(() => promptStore.currentSpaceId)

const selectSpace = (spaceId: string) => {
  promptStore.setCurrentSpace(spaceId)
}

const editSpace = (spaceId: string) => {
  const space = promptStore.spaces.find(s => s.id === spaceId)
  if (space) {
    uiStore.openSpaceEditor(space)
  }
}

const showCreateSpace = () => {
  uiStore.openSpaceEditor()
}

const deleteSpace = (spaceId: string) => {
  if (spaceId === 'space_default') return
  const promptCount = promptStore.prompts.filter(p => p.spaceId === spaceId).length
  const msg = promptCount > 0
    ? t('spaceTabs.confirmDeleteWithPrompts', { count: promptCount })
    : t('spaceTabs.confirmDelete')
  uiStore.openConfirmDialog(
    msg,
    () => {
      promptStore.deleteSpace(spaceId)
    },
    t('spaceTabs.deleteSpace')
  )
}

// ===== 拖拽排序 =====
// 拖起某个标签放到另一个标签上即交换顺序，order 字段随后端持久化
const dragIndex = ref<number | null>(null)
const dragOverIndex = ref<number | null>(null)

const resetDragState = () => {
  dragIndex.value = null
  dragOverIndex.value = null
}

const onDragStart = (index: number, e: DragEvent) => {
  dragIndex.value = index
  if (e.dataTransfer) {
    e.dataTransfer.effectAllowed = 'move'
    // 部分浏览器要求设置数据后拖拽才会真正开始
    e.dataTransfer.setData('text/plain', String(index))
  }
}

const onDragOver = (index: number, e: DragEvent) => {
  e.preventDefault()
  if (e.dataTransfer) {
    e.dataTransfer.dropEffect = 'move'
  }
  dragOverIndex.value = index
}

const onDrop = (index: number) => {
  const from = dragIndex.value
  if (from !== null && from !== index) {
    const ids = promptStore.spaces.map(s => s.id)
    const [moved] = ids.splice(from, 1)
    ids.splice(index, 0, moved)
    promptStore.reorderSpaces(ids)
  }
  resetDragState()
}
</script>

<template>
  <div
    class="space-tabs flex items-center gap-1.5 px-4 py-2 bg-white dark:bg-background-dark border-b border-black/5 dark:border-white/5 overflow-x-auto"
    role="tablist"
  >
    <!-- 空间标签（可拖拽排序） -->
    <button
      v-for="(space, index) in spaces"
      :key="space.id"
      role="tab"
      :aria-selected="space.id === currentSpaceId"
      draggable="true"
      :title="t('spaceTabs.dragToReorder')"
      class="inline-flex items-center gap-1.5 shrink-0 px-3 py-1 rounded-full text-xs font-medium transition-all duration-150 group relative cursor-grab active:cursor-grabbing"
      :class="[
        space.id === currentSpaceId
          ? 'bg-primary text-white shadow-sm'
          : 'bg-surface/60 dark:bg-surface-dark/60 hover:bg-surface dark:hover:bg-surface-dark text-foreground dark:text-foreground-dark',
        dragIndex === index ? 'opacity-40' : '',
        dragOverIndex === index && dragIndex !== index
          ? 'ring-2 ring-primary ring-offset-1'
          : ''
      ]"
      @click="selectSpace(space.id)"
      @dblclick="editSpace(space.id)"
      @dragstart="onDragStart(index, $event)"
      @dragover="onDragOver(index, $event)"
      @drop="onDrop(index)"
      @dragend="resetDragState"
      @dragleave="dragOverIndex === index && (dragOverIndex = null)"
    >
      <span
        class="w-1.5 h-1.5 rounded-full shrink-0"
        :style="{ backgroundColor: space.id === currentSpaceId ? 'rgba(255,255,255,0.85)' : space.color }"
      />
      <SpaceIcon
        :icon="space.icon"
        :size="13"
        class="shrink-0"
      />
      <span>{{ space.name }}</span>
      <!-- 编辑按钮（悬停时显示） -->
      <span
        class="ml-0.5 opacity-0 group-hover:opacity-100 transition-opacity flex items-center"
        :class="space.id === currentSpaceId ? 'hover:text-white/80' : 'hover:text-primary'"
        :title="t('spaceTabs.editSpace')"
        @click.stop="editSpace(space.id)"
      >
        <AppIcon
          name="edit"
          :size="11"
        />
      </span>
      <!-- 删除按钮（悬停时显示，默认空间不可删除） -->
      <span
        v-if="space.id !== 'space_default'"
        class="opacity-0 group-hover:opacity-100 transition-opacity flex items-center"
        :class="space.id === currentSpaceId ? 'hover:text-red-200' : 'hover:text-error'"
        :title="t('spaceTabs.deleteSpace')"
        @click.stop="deleteSpace(space.id)"
      >
        <AppIcon
          name="close"
          :size="11"
        />
      </span>
    </button>

    <!-- 新建空间按钮 -->
    <button
      class="inline-flex items-center justify-center shrink-0 w-7 h-7 rounded-full text-muted hover:text-primary hover:bg-surface dark:hover:bg-surface-dark transition-colors"
      :aria-label="t('spaceTabs.create')"
      :title="t('spaceTabs.create')"
      @click="showCreateSpace"
    >
      <AppIcon
        name="plus"
        :size="14"
      />
    </button>
  </div>
</template>
