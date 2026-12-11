<template>
  <div class="promptx-container bg-background-light dark:bg-background-dark text-foreground-light dark:text-foreground-dark">
    <div
      v-if="!showSpaceEditor && !showSettings && !showHelp && !showTemplateMarket"
      class="flex-1 min-h-0 flex flex-col"
    >
      <!-- 搜索栏 -->
      <div class="search-bar">
        <div class="relative flex items-center">
          <AppIcon
            name="search"
            :size="15"
            class="absolute left-3 text-gray-400 pointer-events-none"
          />
          <input
            ref="searchInputRef"
            v-model="localQuery"
            type="text"
            :placeholder="t('search.placeholder')"
            class="search-input pl-9"
            @input="onSearchInput"
          >
        </div>
        <div class="flex items-center gap-1.5 mt-2">
          <button
            class="btn btn-secondary inline-flex items-center gap-1 text-xs px-2.5 py-1.5"
            @click="openEditor"
          >
            <AppIcon
              name="plus"
              :size="13"
            />
            <span>{{ t('app.newButton') }}</span>
          </button>
          <button
            class="btn btn-secondary inline-flex items-center gap-1 text-xs px-2.5 py-1.5"
            @click="openSpaceEditor"
          >
            <AppIcon
              name="folder"
              :size="13"
            />
            <span>{{ t('app.newSpaceButton') }}</span>
          </button>
          <button
            class="btn btn-secondary inline-flex items-center gap-1 text-xs px-2.5 py-1.5"
            @click="refreshSelection"
          >
            <AppIcon
              name="refresh"
              :size="12"
            />
            <span>{{ t('app.refreshSelection') }}</span>
          </button>
          <div class="ml-auto flex items-center gap-1">
            <button
              class="btn btn-secondary p-1.5 flex items-center justify-center"
              :aria-label="t('market.title')"
              :title="t('market.title')"
              @click="openTemplateMarket"
            >
              <AppIcon
                name="book-open"
                :size="14"
              />
            </button>
            <button
              class="btn btn-secondary p-1.5 flex items-center justify-center"
              :aria-label="t('help.title')"
              :title="t('help.title')"
              @click="openHelpPanel"
            >
              <AppIcon
                name="help"
                :size="14"
              />
            </button>
            <button
              class="btn btn-secondary p-1.5 flex items-center justify-center"
              :aria-label="t('common.settings')"
              :title="t('common.settings')"
              @click="openSettingsPanel"
            >
              <AppIcon
                name="settings"
                :size="14"
              />
            </button>
          </div>
        </div>
      </div>

      <!-- 命名空间标签（可拖拽排序） -->
      <div class="space-tabs">
        <button
          v-for="(space, index) in spaces"
          :key="space.id"
          :class="['space-tab', {
            active: space.id === currentSpaceId,
            'opacity-40': dragIndex === index,
            'ring-2 ring-blue-400': dragOverIndex === index && dragIndex !== index
          }]"
          draggable="true"
          :title="t('spaceTabs.dragToReorder')"
          @click="selectSpace(space.id)"
          @dragstart="onDragStart(index, $event)"
          @dragover="onDragOver(index, $event)"
          @drop="onDrop(index)"
          @dragend="resetDragState"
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
        </button>
      </div>

      <!-- 选中文本提示 -->
      <div
        v-if="pageSelection"
        class="p-2 mx-2 mt-2 bg-blue-50 dark:bg-blue-900/30 rounded-lg text-xs border border-blue-200/70 dark:border-blue-800/60"
      >
        <span class="text-gray-500 dark:text-gray-400">{{ t('app.currentSelection') }}</span>
        <span class="text-blue-600 dark:text-blue-300 ml-1">{{ truncate(pageSelection, 50) }}</span>
      </div>

      <!-- 结果列表 -->
      <div class="result-list">
        <template v-if="isLoading">
          <div class="loading">
            <div class="spinner" />
          </div>
        </template>
        <template v-else-if="filteredPrompts.length === 0">
          <div class="empty-state flex flex-col items-center justify-center flex-1">
            <img
              :src="emptyPromptsImg"
              alt=""
              aria-hidden="true"
              class="w-28 h-[76px] object-contain mx-auto mb-2.5 opacity-90 dark:opacity-85 select-none pointer-events-none"
            >
            <p>{{ t('search.noResults') }}</p>
            <p class="text-xs mt-1.5 text-gray-400 dark:text-gray-500">
              {{ t('search.createHint') }}
            </p>
          </div>
        </template>
        <template v-else>
          <div
            v-for="(prompt, index) in filteredPrompts"
            :key="prompt.id"
            :class="['prompt-item', { selected: index === selectedIndex }]"
            @click="selectPrompt(index)"
          >
            <!-- 内容经 highlightMatches 转义（shared/search.ts，有 XSS 测试覆盖） -->
            <!-- eslint-disable vue/no-v-html -->
            <div
              class="prompt-title"
              v-html="highlightMatches(prompt.title, prompt.matches?.filter(m => m.key === 'title'))"
            />
            <div
              class="prompt-content"
              v-html="highlightMatches(truncate(prompt.content, 60), prompt.matches?.filter(m => m.key === 'content'))"
            />
            <!-- eslint-enable vue/no-v-html -->
            <div class="flex items-center justify-between gap-2 mt-1">
              <div class="prompt-tags min-w-0">
                <span
                  v-for="tag in prompt.tags"
                  :key="tag"
                  class="tag"
                >
                  {{ tag }}
                </span>
              </div>
              <div class="flex items-center gap-1.5 shrink-0">
                <button
                  class="p-0.5 rounded transition-colors flex items-center justify-center"
                  :class="prompt.favorite
                    ? 'text-amber-400'
                    : 'text-gray-400 dark:text-gray-500 hover:text-amber-400'"
                  :aria-label="prompt.favorite ? t('promptItem.unfavorite') : t('promptItem.favorite')"
                  :title="prompt.favorite ? t('promptItem.unfavorite') : t('promptItem.favoriteHint')"
                  @click.stop="toggleFavorite(prompt)"
                >
                  <AppIcon
                    name="star"
                    :size="13"
                    :filled="prompt.favorite"
                  />
                </button>
                <span
                  class="text-xs text-gray-400 dark:text-gray-500"
                  :title="t('promptItem.createdAt', { date: prompt.createdAt })"
                >
                  {{ formatDate(prompt.createdAt) }}
                </span>
              </div>
            </div>
          </div>
        </template>
      </div>

      <!-- AI 优化进行中（Side Panel 打开时由 background 推送） -->
      <div
        v-if="aiOptimizing"
        class="mx-2 my-1 px-3 py-2 rounded-lg bg-blue-50 dark:bg-blue-900/30 border border-blue-200 dark:border-blue-800 text-blue-700 dark:text-blue-300 text-xs flex items-start gap-2"
      >
        <AppIcon
          name="sparkles"
          :size="14"
          class="shrink-0 mt-0.5 animate-pulse"
        />
        <div class="min-w-0 flex-1">
          <div>{{ t('app.aiOptimizing') }}</div>
          <div
            v-if="aiStreamText"
            class="truncate opacity-70 mt-0.5"
          >
            {{ aiStreamText }}
          </div>
        </div>
      </div>

      <!-- AI 优化失败（background 推送；可前往设置或重试） -->
      <div
        v-if="aiError"
        class="mx-2 my-1 px-3 py-2 rounded-lg bg-red-50 dark:bg-red-900/30 border border-red-300 dark:border-red-800 text-red-700 dark:text-red-300 text-xs shadow-lg flex items-center justify-between gap-2"
      >
        <div class="flex items-center gap-1.5 min-w-0 flex-1">
          <AppIcon
            name="alert-triangle"
            :size="14"
            class="shrink-0"
          />
          <span class="leading-snug break-words">{{ aiError }}</span>
        </div>
        <div class="flex items-center gap-1.5 shrink-0">
          <button
            class="px-2 py-0.5 rounded border border-red-400 dark:border-red-700 bg-red-100/60 dark:bg-red-900/40 hover:bg-red-200/60 dark:hover:bg-red-800/60 text-red-800 dark:text-red-200 font-medium"
            @click="openSettingsFromAiError"
          >
            {{ t('optimizer.openSettings') }}
          </button>
          <button
            class="px-2 py-0.5 rounded border border-red-400 dark:border-red-700 hover:bg-red-100 dark:hover:bg-red-900 text-red-800 dark:text-red-200 font-medium"
            @click="retryOptimize"
          >
            {{ t('optimizer.retry') }}
          </button>
          <button
            class="shrink-0 opacity-70 hover:opacity-100 p-0.5 rounded flex items-center"
            :title="t('common.close')"
            @click="uiStore.clearAiError()"
          >
            <AppIcon
              name="close"
              :size="13"
            />
          </button>
        </div>
      </div>

      <!-- 状态栏 -->
      <div class="status-bar text-center">
        <span>{{ t('statusBar.extLegend') }}</span>
      </div>
    </div>

    <!-- 次级全屏子面板 -->
    <div
      v-else
      class="flex-1 min-h-0 overflow-y-auto"
    >
      <!-- 空间编辑器 -->
      <SpaceEditor
        v-if="showSpaceEditor"
        @close="onSpaceEditorClose"
      />

      <!-- 设置面板 -->
      <SettingsPanel
        v-if="showSettings"
        @close="onSettingsClose"
      />

      <!-- 使用说明 -->
      <HelpPanel
        v-if="showHelp"
        @close="onHelpClose"
      />

      <!-- 模板库 -->
      <TemplateMarketPanel
        v-if="showTemplateMarket"
        @close="uiStore.closeTemplateMarket"
        @import="onMarketImport"
      />
    </div>

    <!-- AI 优化结果预览 -->
    <OptimizePreviewPanel
      v-if="optimizePreviewData"
      :text="optimizePreviewData.text"
      :streaming="optimizePreviewData.streaming"
      :mode="optimizePreviewData.mode"
      @apply="onPreviewApply"
      @cancel="onPreviewCancel"
    />

    <!-- 输出状态提示 -->
    <div
      v-if="outputStatus === 'success'"
      class="output-success"
    >
      {{ t('app.outputSuccess') }}
    </div>
    <div
      v-if="outputStatus === 'clipboard'"
      class="output-clipboard"
    >
      {{ t('app.outputClipboard') }}
    </div>

    <!-- 变量表单 -->
    <VariableForm
      v-if="showVariableForm"
      :variables="customVariables"
      @confirm="onVariableConfirm"
      @cancel="onVariableCancel"
    />

    <!-- 提示词编辑器 -->
    <PromptEditor
      v-if="showEditor"
      :prompt="editingPrompt"
      :spaces="spaces"
      @save="onEditorSave"
      @delete="onEditorDelete"
      @cancel="onEditorCancel"
    />

    <!-- 确认对话框 -->
    <ConfirmDialog
      v-if="showConfirmDialog"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePromptStore } from './stores/promptStore'
import { onNmDataChanged } from '@/lib/nm'
import { useUiStore } from './stores/uiStore'
import { useKeyboardNavigation } from './composables/useKeyboardNavigation'
import { STORAGE_KEY, loadAppData } from '@/lib/storage'
import { applyTheme } from '@/lib/theme'
import { highlightMatches, truncate } from './composables/useSearch'
import { clearDraft } from '@shared/draft'
import type { Prompt } from '@/types'
import VariableForm from './components/VariableForm.vue'
import PromptEditor from './components/PromptEditor.vue'
import SpaceEditor from './components/SpaceEditor.vue'
import SettingsPanel from './components/SettingsPanel.vue'
import HelpPanel from './components/HelpPanel.vue'
import ConfirmDialog from './components/ConfirmDialog.vue'
import OptimizePreviewPanel from '@shared/ui/components/OptimizePreviewPanel.vue'
import TemplateMarketPanel from '@shared/ui/components/TemplateMarketPanel.vue'
import AppIcon from '@shared/ui/components/AppIcon.vue'
import SpaceIcon from '@shared/ui/components/SpaceIcon.vue'
import emptyPromptsImg from '@shared/ui/assets/empty-prompts.png'
import type { MarketTemplate } from '@shared/templateMarket'

const promptStore = usePromptStore()
const uiStore = useUiStore()
const { t } = useI18n()

const searchInputRef = ref<HTMLInputElement>()
const outputStatus = ref<'success' | 'clipboard' | null>(null)

// 搜索输入：本地值防抖后推入 store（与桌面端行为一致，避免每键全量搜索）
const SEARCH_DEBOUNCE_MS = 300
const localQuery = ref('')
let searchDebounceTimer: number | undefined

const onSearchInput = () => {
  window.clearTimeout(searchDebounceTimer)
  searchDebounceTimer = window.setTimeout(() => {
    promptStore.setSearchQuery(localQuery.value)
  }, SEARCH_DEBOUNCE_MS)
}

// store 中的查询被外部清空（Esc 重置搜索）时同步回输入框，避免两者失协
watch(
  () => promptStore.searchQuery,
  (q) => {
    if (q !== localQuery.value) {
      window.clearTimeout(searchDebounceTimer)
      localQuery.value = q
    }
  }
)

// ===== 空间拖拽排序 =====
// 拖起某个标签放到另一个标签上即交换顺序，order 字段随后持久化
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
    const ids = promptStore.spaces.map((s) => s.id)
    const [moved] = ids.splice(from, 1)
    ids.splice(index, 0, moved)
    promptStore.reorderSpaces(ids)
  }
  resetDragState()
}

// 收藏/取消收藏（收藏项在列表中置顶展示）
const toggleFavorite = (prompt: Prompt) => {
  promptStore.updatePrompt(prompt.id, { favorite: !prompt.favorite })
}

// 从 store 获取数据
const spaces = computed(() => promptStore.spaces)
const currentSpaceId = computed(() => promptStore.currentSpaceId)
const pageSelection = computed(() => promptStore.pageSelection)
const isLoading = computed(() => promptStore.isLoading)
const filteredPrompts = computed(() => promptStore.filteredPrompts)
const selectedIndex = computed(() => promptStore.selectedIndex)

// 格式化创建日期（YYYY-MM-DD）
const formatDate = (iso: string) => (iso ? iso.slice(0, 10) : '')

// UI 状态
const showVariableForm = computed(() => uiStore.showVariableForm)
const customVariables = computed(() => uiStore.currentVariables)
const showEditor = computed(() => uiStore.showEditor)
const editingPrompt = computed(() => uiStore.editingPrompt)
const showSpaceEditor = computed(() => uiStore.showSpaceEditor)
const showSettings = computed(() => uiStore.showSettings)
const showHelp = computed(() => uiStore.showHelp)
const showTemplateMarket = computed(() => uiStore.showTemplateMarket)
const showConfirmDialog = computed(() => uiStore.showConfirmDialog)
const aiOptimizing = computed(() => uiStore.aiOptimizing)
const aiStreamText = computed(() => uiStore.aiStreamText)
const aiError = computed(() => uiStore.aiError)
const optimizePreviewData = computed(() => uiStore.optimizePreviewData)

// 键盘导航
useKeyboardNavigation()

// 空间选择
const selectSpace = (spaceId: string) => {
  promptStore.setCurrentSpace(spaceId)
}

// 提示词选择
const selectPrompt = (index: number) => {
  promptStore.setSelectedIndex(index)
}

// 刷新选区
const refreshSelection = async () => {
  await promptStore.refreshSelection()
}

// 打开编辑器
const openEditor = () => {
  uiStore.openEditor()
}

// 打开空间编辑器
const openSpaceEditor = () => {
  uiStore.openSpaceEditor()
}

// 打开设置面板（AI 配置、主题、导入导出）
const openSettingsPanel = () => {
  uiStore.openSettings()
}

// 打开使用说明
const openHelpPanel = () => {
  uiStore.openHelp()
}

// 打开模板库
const openTemplateMarket = () => {
  uiStore.openTemplateMarket()
}

// 模板库导入：以当前空间为目标创建提示词
const onMarketImport = async (template: MarketTemplate) => {
  try {
    await promptStore.createPrompt({
      title: template.title,
      content: template.content,
      tags: template.tags,
      spaceId: promptStore.currentSpaceId,
    })
    uiStore.closeTemplateMarket()
    outputStatus.value = null
  } catch (error) {
    console.error('Failed to import template:', error)
  }
}

// 关闭使用说明
const onHelpClose = () => {
  uiStore.closeHelp()
}

// 编辑器保存
const onEditorSave = async (promptData: { title: string; content: string; tags: string[]; spaceId: string }) => {
  if (editingPrompt.value) {
    await promptStore.updatePrompt(editingPrompt.value.id, promptData)
    // 保存成功后清除编辑器草稿（失败抛错时保留，再次打开可恢复）
    clearDraft(editingPrompt.value.id)
  } else {
    await promptStore.createPrompt(promptData)
    clearDraft('new')
  }
  uiStore.closeEditor()
}

// 编辑器取消
const onEditorCancel = () => {
  uiStore.closeEditor()
}

// 编辑器删除
const onEditorDelete = async (id: string) => {
  await promptStore.deletePrompt(id)
  uiStore.closeEditor()
}

// 空间编辑器关闭（创建/编辑/删除由组件内部完成）
const onSpaceEditorClose = () => {
  uiStore.closeSpaceEditor()
}

// 设置面板关闭
const onSettingsClose = () => {
  uiStore.closeSettings()
}

// 变量确认
const onVariableConfirm = async (values: Record<string, string>) => {
  const prompt = uiStore.currentPrompt
  if (prompt) {
    await promptStore.outputPrompt(prompt, values)
    outputStatus.value = promptStore.lastOutputMethod
    setTimeout(() => {
      outputStatus.value = null
    }, 2000)
  }
  uiStore.closeVariableForm()
}

// 变量取消
const onVariableCancel = () => {
  uiStore.closeVariableForm()
}

// AI 优化预览：确认应用 / 取消（实际执行在 background，其持有目标标签页上下文）
const onPreviewApply = () => {
  chrome.runtime.sendMessage({ action: 'px-optimize-preview-apply' }).catch(() => {})
  uiStore.closeOptimizePreview()
}

const onPreviewCancel = () => {
  chrome.runtime.sendMessage({ action: 'px-optimize-preview-cancel' }).catch(() => {})
  uiStore.closeOptimizePreview()
}

// 错误横幅：前往设置（API Key/服务地址等配置问题）
const openSettingsFromAiError = () => {
  uiStore.clearAiError()
  uiStore.openSettings()
}

// 错误横幅：重试（background 复用最后一次截取上下文重新优化；
// 成功重启时其 px-optimize-start 推送会顺带清除本横幅，被拒则横幅保留）
const retryOptimize = () => {
  chrome.runtime.sendMessage({ action: 'px-optimize-retry' }).catch(() => {})
}

let nmUnlisten: (() => void) | undefined

// background 的 AI 优化进度 / 预览推送（Side Panel 打开时才有接收方）
const onRuntimeMessage = (message: { action?: string; text?: string; mode?: 'selection' | 'clipboard'; message?: string }) => {
  switch (message.action) {
    case 'px-optimize-start':
      uiStore.startAiOptimizing()
      break
    case 'px-optimize-stream':
      uiStore.updateAiStream(message.text || '')
      break
    case 'px-optimize-done':
      uiStore.stopAiOptimizing()
      break
    case 'px-optimize-preview':
      uiStore.stopAiOptimizing()
      uiStore.openOptimizePreview(message.mode || 'selection', message.text || '')
      break
    case 'px-optimize-error':
      uiStore.stopAiOptimizing()
      uiStore.showAiError(message.message || '')
      // 与桌面端一致：错误横幅 8 秒后自动消失
      window.setTimeout(() => uiStore.clearAiError(), 8000)
      break
  }
}

// 初始化
const onStorageChanged = (changes: Record<string, unknown>, area: string) => {
  if (area === 'local' && changes[STORAGE_KEY]) {
    promptStore.refreshFromStorage()
  }
}

onMounted(async () => {
  // 打开侧边栏时立即应用已保存的主题（否则每次重开都是亮色）
  await applyStoredTheme()
  window
    .matchMedia('(prefers-color-scheme: dark)')
    .addEventListener('change', applyStoredTheme)

  await promptStore.loadData()
  searchInputRef.value?.focus()
  // 其他上下文（如 background 写入 AI 优化历史）改动存储时刷新列表
  chrome.storage.onChanged.addListener(onStorageChanged)
  // 长连接端口：background 据此判断 Side Panel 是否打开（预览确认仅此时可用）
  chrome.runtime.connect({ name: 'promptx-sidepanel' })
  chrome.runtime.onMessage.addListener(onRuntimeMessage)
  // 桌面端数据变更推送（NM 连接期间）→ 静默刷新列表
  nmUnlisten = onNmDataChanged(() => void promptStore.refreshFromStorage())
})


onUnmounted(() => {
  window.clearTimeout(searchDebounceTimer)
  chrome.runtime.onMessage.removeListener(onRuntimeMessage)
  nmUnlisten?.()
  window
    .matchMedia('(prefers-color-scheme: dark)')
    .removeEventListener('change', applyStoredTheme)
  chrome.storage.onChanged.removeListener(onStorageChanged)
})

// 读取存储中的主题设置并应用（system 模式跟随系统当前值）
const applyStoredTheme = async () => {
  const data = await loadAppData()
  applyTheme(data.settings?.theme || 'system')
}
</script>

<style scoped>
.promptx-container {
  height: 100vh;
  display: flex;
  flex-direction: column;
}
</style>