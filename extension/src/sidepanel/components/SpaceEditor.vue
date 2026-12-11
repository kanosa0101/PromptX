<template>
  <div class="space-editor-panel p-4 bg-white dark:bg-background-dark">
    <div class="flex items-center justify-between mb-4 pb-2 border-b border-black/5 dark:border-white/5">
      <h3 class="text-base font-medium text-foreground dark:text-foreground-dark">
        {{ t('spaceEditor.manageSpaces') }}
      </h3>
      <button
        class="p-1.5 rounded-lg hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark flex items-center justify-center transition-colors"
        :aria-label="t('common.close')"
        @click="emit('close')"
      >
        <AppIcon
          name="close"
          :size="15"
        />
      </button>
    </div>

    <!-- 空间列表 -->
    <div class="space-list mb-4">
      <div
        v-for="space in spaces"
        :key="space.id"
        class="space-item flex items-center justify-between p-2.5 rounded-lg border border-black/10 dark:border-white/10 mb-2"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <span
            class="w-7 h-7 rounded-md flex items-center justify-center text-white shrink-0"
            :style="{ backgroundColor: space.color }"
          >
            <SpaceIcon
              :icon="space.icon"
              :size="15"
            />
          </span>
          <span class="text-sm text-foreground dark:text-foreground-dark truncate">{{ space.name }}</span>
        </div>
        <div class="flex gap-1 shrink-0">
          <button
            class="px-2 py-1 text-xs rounded hover:bg-surface dark:hover:bg-surface-dark text-muted"
            @click="editSpace(space)"
          >
            {{ t('common.edit') }}
          </button>
          <button
            v-if="space.id !== 'space_default'"
            class="px-2 py-1 text-xs rounded hover:bg-red-100 dark:hover:bg-red-900/30 text-red-500"
            @click="deleteSpace(space.id)"
          >
            {{ t('common.delete') }}
          </button>
        </div>
      </div>
    </div>

    <!-- 新建空间 -->
    <button
      class="w-full inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-lg text-sm bg-primary text-white hover:bg-primary-hover transition-colors"
      @click="showCreateForm = true"
    >
      <AppIcon
        name="plus"
        :size="14"
      />
      <span>{{ t('spaceEditor.newSpace') }}</span>
    </button>

    <!-- 创建/编辑表单 -->
    <div
      v-if="showCreateForm || editingSpace"
      class="mt-4 p-3 bg-surface-soft-light dark:bg-surface-dark rounded-lg border border-black/5 dark:border-white/5"
    >
      <div class="space-y-3">
        <div>
          <label class="block text-sm text-foreground dark:text-foreground-dark mb-1.5">{{ t('common.icon') }}</label>
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="ic in iconOptions"
              :key="ic"
              type="button"
              class="w-8 h-8 rounded-lg flex items-center justify-center transition-colors"
              :class="[
                form.icon === ic
                  ? 'bg-primary text-white shadow-sm'
                  : 'bg-white dark:bg-background-dark text-foreground dark:text-foreground-dark hover:bg-primary/15 hover:text-primary border border-black/5 dark:border-white/10'
              ]"
              @click="form.icon = ic"
            >
              <SpaceIcon
                :icon="ic"
                :size="15"
              />
            </button>
          </div>
        </div>
        <div>
          <label class="block text-sm text-foreground dark:text-foreground-dark mb-1">{{ t('common.name') }}</label>
          <input
            v-model="form.name"
            type="text"
            class="w-full px-2.5 py-1.5 rounded-md border border-black/10 dark:border-white/10 text-sm bg-white/60 dark:bg-background-dark/60"
            :placeholder="t('spaceEditor.namePlaceholder')"
          >
        </div>
        <div>
          <label class="block text-sm text-foreground dark:text-foreground-dark mb-1.5">{{ t('common.color') }}</label>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="color in colorOptions"
              :key="color"
              type="button"
              class="w-6 h-6 rounded-full flex items-center justify-center"
              :class="{ 'ring-2 ring-offset-1 ring-primary': form.color === color }"
              :style="{ backgroundColor: color }"
              @click="form.color = color"
            >
              <AppIcon
                v-if="form.color === color"
                name="check"
                :size="12"
                class="text-white"
              />
            </button>
          </div>
        </div>
      </div>
      <div class="flex gap-2 mt-3">
        <button
          class="flex-1 px-2 py-1 text-sm rounded bg-surface dark:bg-surface-hover-dark"
          @click="cancelEdit"
        >
          {{ t('common.cancel') }}
        </button>
        <button
          class="flex-1 px-2 py-1 text-sm rounded bg-primary text-white"
          :disabled="!form.name"
          @click="saveSpace"
        >
          {{ t('common.save') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePromptStore } from '@/sidepanel/stores/promptStore'
import { useUiStore } from '../stores/uiStore'
import { SPACE_ICON_OPTIONS, SPACE_COLOR_OPTIONS } from '@shared/spaceOptions'
import type { Space } from '@/types'
import AppIcon from '@shared/ui/components/AppIcon.vue'
import SpaceIcon from '@shared/ui/components/SpaceIcon.vue'

const { t } = useI18n()

const emit = defineEmits<{
  close: []
}>()

const promptStore = usePromptStore()
const uiStore = useUiStore()

const spaces = computed(() => promptStore.spaces)

const showCreateForm = ref(false)
const editingSpace = ref<Space | null>(null)

const form = reactive({
  icon: '📁',
  name: '',
  color: '#3B82F6'
})

// 可选图标/颜色（双端共用，见 shared/spaceOptions.ts）
const iconOptions = SPACE_ICON_OPTIONS
const colorOptions = SPACE_COLOR_OPTIONS

const editSpace = (space: Space) => {
  editingSpace.value = space
  form.icon = space.icon
  form.name = space.name
  form.color = space.color
  showCreateForm.value = false
}

const deleteSpace = (id: string) => {
  uiStore.openConfirmDialog(
    t('spaceEditor.confirmDeleteWithPrompts'),
    async () => {
      // 走 store 动作：统一处理提示词迁移、当前空间切换与持久化
      // （此前内联实现漏了 currentSpaceId 重置，删除当前空间后列表空白）
      await promptStore.deleteSpace(id)
    },
    t('spaceTabs.deleteSpace')
  )
}

const cancelEdit = () => {
  showCreateForm.value = false
  editingSpace.value = null
  form.name = ''
  form.icon = '📁'
  form.color = '#3B82F6'
}

const saveSpace = async () => {
  const name = form.name.trim()
  if (!name) return

  if (editingSpace.value) {
    await promptStore.updateSpace(editingSpace.value.id, {
      name,
      icon: form.icon,
      color: form.color
    })
  } else {
    // 创建新空间
    await promptStore.createSpace({
      name,
      icon: form.icon,
      color: form.color
    })
  }

  cancelEdit()
}
</script>