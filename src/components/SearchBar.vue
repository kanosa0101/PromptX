<script setup lang="ts">
import { computed, ref, watch, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePromptStore } from '@/stores/promptStore'
import { useClipboardStore } from '@/stores/clipboardStore'
import { useSettingsStore } from '@/stores/settingsStore'
import { useUiStore } from '@/stores/uiStore'
import { invoke } from '@tauri-apps/api/core'
import { isTauri } from '@/utils/isTauri'
import AppIcon from '@shared/ui/components/AppIcon.vue'

const emit = defineEmits<{
  openTranslate: [text: string]
  cleanMarkdown: []
}>()

const { t } = useI18n()
const promptStore = usePromptStore()
const clipboardStore = useClipboardStore()
const settingsStore = useSettingsStore()
const uiStore = useUiStore()

const localQuery = ref(
  uiStore.activeTab === 'clipboard' ? clipboardStore.searchQuery : promptStore.searchQuery,
)

let debounceTimer: ReturnType<typeof setTimeout> | null = null

function onInput() {
  if (debounceTimer) clearTimeout(debounceTimer)
  const delay = settingsStore.searchDebounce || 300
  debounceTimer = setTimeout(() => {
    if (uiStore.activeTab === 'clipboard') {
      clipboardStore.searchQuery = localQuery.value
    } else {
      promptStore.setSearchQuery(localQuery.value)
    }
  }, delay)
}

watch(
  () => uiStore.activeTab,
  (tab) => {
    if (debounceTimer) clearTimeout(debounceTimer)
    localQuery.value = tab === 'clipboard' ? clipboardStore.searchQuery : promptStore.searchQuery
    setTimeout(() => inputRef.value?.focus(), 40)
  },
)

watch(() => promptStore.searchQuery, (newVal) => {
  if (uiStore.activeTab !== 'clipboard' && newVal !== localQuery.value) {
    localQuery.value = newVal
  }
})

watch(() => clipboardStore.searchQuery, (newVal) => {
  if (uiStore.activeTab === 'clipboard' && newVal !== localQuery.value) {
    localQuery.value = newVal
  }
})

const inputRef = ref<HTMLInputElement>()
const inputPlaceholder = computed(() =>
  uiStore.activeTab === 'clipboard'
    ? t('clipboardHistory.searchPlaceholder')
    : t('search.placeholderDesktop'),
)

const triggerScreenshot = async () => {
  if (!isTauri()) return
  try {
    await invoke('start_screenshot_capture')
  } catch (err) {
    uiStore.showAiError(
      t('screenshot.captureFailed', { error: err instanceof Error ? err.message : String(err) }),
    )
  }
}

const triggerQuickTranslate = async () => {
  let text = ''
  if (isTauri()) {
    text = await invoke<string>('get_wakeup_clipboard').catch(() => '')
  } else {
    text = await navigator.clipboard.readText().catch(() => '')
  }
  emit('openTranslate', text)
}

watch(
  () =>
    uiStore.showSettings ||
    uiStore.showHelp ||
    uiStore.showPromptEditor ||
    uiStore.showSpaceEditor ||
    uiStore.showVariableForm ||
    Boolean(uiStore.translateModal),
  (isPanelOpen) => {
    if (!isPanelOpen) {
      setTimeout(() => inputRef.value?.focus(), 50)
    }
  },
)

onMounted(() => {
  inputRef.value?.focus()
})
</script>

<template>
  <div
    class="search-bar group bg-white dark:bg-background-dark border-b border-black/5 dark:border-white/5"
    role="search"
  >
    <div class="flex items-center gap-2.5 px-4 pt-2.5 pb-1.5">
      <span
        data-tauri-drag-region
        class="text-muted group-focus-within:text-primary transition-colors cursor-move flex items-center"
      >
        <AppIcon
          name="search"
          :size="17"
        />
      </span>

      <input
        ref="inputRef"
        v-model="localQuery"
        type="text"
        :placeholder="inputPlaceholder"
        :aria-label="inputPlaceholder"
        class="flex-1 bg-transparent outline-none text-[15px] placeholder:text-muted/70 text-foreground dark:text-foreground-dark"
        @input="onInput"
      >

      <div class="flex items-center gap-1 shrink-0">
        <button
          v-if="uiStore.activeTab === 'prompts'"
          class="p-1.5 rounded-lg transition-colors flex items-center justify-center"
          :class="uiStore.dualPane
            ? 'bg-primary/15 text-primary'
            : 'hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark'"
          :aria-label="t('preview.toggleDualPane')"
          :title="t('preview.toggleDualPane')"
          @click="uiStore.toggleDualPane()"
        >
          <AppIcon
            name="columns"
            :size="15"
          />
        </button>
        <button
          class="p-1.5 rounded-lg hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark transition-colors flex items-center justify-center"
          :aria-label="t('common.help')"
          :title="t('common.help')"
          @click="uiStore.openHelp()"
        >
          <AppIcon
            name="help"
            :size="16"
          />
        </button>
        <button
          class="p-1.5 rounded-lg hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark transition-colors flex items-center justify-center"
          :aria-label="t('common.settings')"
          :title="t('common.settings')"
          @click="uiStore.showSettingsPanel()"
        >
          <AppIcon
            name="settings"
            :size="16"
          />
        </button>
      </div>
    </div>

    <!-- 精简双页签（提示词 | 剪贴板）+ 三个高频直达动作（截图翻译/OCR · 快捷翻译 · 去 Markdown） -->
    <div class="flex items-center gap-1 px-4 pb-2">
      <button
        class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-md text-[11px] font-medium transition-colors"
        :class="uiStore.activeTab === 'prompts'
          ? 'bg-primary/12 dark:bg-primary/20 text-primary'
          : 'text-muted hover:text-foreground dark:hover:text-foreground-dark hover:bg-surface/70 dark:hover:bg-surface-dark/70'"
        @click="uiStore.setActiveTab('prompts')"
      >
        <AppIcon
          name="sparkles"
          :size="11"
        />
        <span>{{ t('tabs.prompts') }}</span>
      </button>
      <button
        class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-md text-[11px] font-medium transition-colors"
        :class="uiStore.activeTab === 'clipboard'
          ? 'bg-primary/12 dark:bg-primary/20 text-primary'
          : 'text-muted hover:text-foreground dark:hover:text-foreground-dark hover:bg-surface/70 dark:hover:bg-surface-dark/70'"
        @click="uiStore.setActiveTab('clipboard')"
      >
        <AppIcon
          name="clipboard"
          :size="11"
        />
        <span>{{ t('tabs.clipboard') }}</span>
        <span
          v-if="clipboardStore.entries.length > 0"
          class="text-[10px] opacity-70"
        >({{ clipboardStore.entries.length }})</span>
      </button>

      <div class="ml-auto flex items-center gap-1">
        <button
          v-if="isTauri()"
          class="inline-flex items-center gap-1 px-2 py-0.5 rounded-md text-[11px] text-muted hover:text-primary hover:bg-surface/80 dark:hover:bg-surface-dark/80 transition-colors"
          :title="`${t('screenshot.hotkeyLabel')} (${settingsStore.ocrHotkey || 'Ctrl+Shift+Q'})`"
          @click="triggerScreenshot"
        >
          <AppIcon
            name="camera"
            :size="12"
          />
          <span>{{ t('screenshot.toolbar.translate') }}/{{ t('screenshot.toolbar.ocr') }}</span>
        </button>
        <button
          class="inline-flex items-center gap-1 px-2 py-0.5 rounded-md text-[11px] text-muted hover:text-primary hover:bg-surface/80 dark:hover:bg-surface-dark/80 transition-colors"
          :title="`${t('translate.title')} (${settingsStore.translateHotkey || 'Ctrl+Alt+T'})`"
          @click="triggerQuickTranslate"
        >
          <AppIcon
            name="languages"
            :size="12"
          />
          <span>{{ t('translate.translateNow') }}</span>
        </button>
        <button
          class="inline-flex items-center gap-1 px-2 py-0.5 rounded-md text-[11px] text-muted hover:text-primary hover:bg-surface/80 dark:hover:bg-surface-dark/80 transition-colors"
          :title="`${t('textClean.stripMarkdown')} (${settingsStore.markdownCleanHotkey || 'Ctrl+Shift+M'})`"
          @click="emit('cleanMarkdown')"
        >
          <AppIcon
            name="eraser"
            :size="12"
          />
          <span>{{ t('textClean.stripMarkdown') }}</span>
        </button>
      </div>
    </div>
  </div>
</template>
