<script setup lang="ts">
/**
 * 桌面端轻量剪贴板历史视图（纯文本捕获、置顶、多选拼装、顺序粘贴队列、WinRT 图片 OCR）
 */
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { useClipboardStore } from '@/stores/clipboardStore'
import { useUiStore } from '@/stores/uiStore'
import { isTauri } from '@/utils/isTauri'
import AppIcon from '@shared/ui/components/AppIcon.vue'

const emit = defineEmits<{
  sendToAi: [text: string]
  saveAsPrompt: [text: string]
}>()

const { t } = useI18n()
const clipboardStore = useClipboardStore()
const uiStore = useUiStore()

const entries = computed(() => clipboardStore.filteredEntries)

onMounted(() => {
  if (clipboardStore.entries.length === 0) {
    clipboardStore.loadHistory()
  }
})

const handleOcr = async () => {
  try {
    const text = await clipboardStore.runClipboardOcr()
    if (!text) {
      uiStore.showAiError(t('clipboardHistory.ocrEmpty'))
      return
    }
    uiStore.openToolbox(text)
    uiStore.showAiNotice(t('clipboardHistory.ocrDone', { count: text.length }))
    setTimeout(() => uiStore.clearAiNotice(), 2600)
  } catch (err) {
    uiStore.showAiError(
      t('clipboardHistory.ocrFailed', { error: err instanceof Error ? err.message : String(err) }),
    )
  }
}

const openSticker = (text: string, sourceApp?: string) => {
  if (!isTauri()) return
  invoke('open_sticker_window', {
    title: sourceApp || t('stickers.title'),
    content: text,
  }).catch(() => {})
}

const handleCombineToAi = () => {
  const combined = clipboardStore.combineSelectedText()
  if (combined) {
    emit('sendToAi', combined)
    clipboardStore.clearSelection()
  }
}

const handleCombineToPrompt = () => {
  const combined = clipboardStore.combineSelectedText()
  if (combined) {
    emit('saveAsPrompt', combined)
    clipboardStore.clearSelection()
  }
}
</script>

<template>
  <div class="flex-1 min-h-0 flex flex-col bg-white dark:bg-background-dark">
    <!-- 控制栏：监听开关 / OCR / 顺序队列 / 清空 -->
    <div class="flex items-center gap-1.5 px-3 py-2 border-b border-black/5 dark:border-white/5 shrink-0 flex-wrap">
      <button
        class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs border transition-colors"
        :class="clipboardStore.paused
          ? 'bg-amber-50 dark:bg-amber-950/60 border-amber-300 dark:border-amber-800 text-amber-700 dark:text-amber-300'
          : 'border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark text-muted'"
        @click="clipboardStore.toggleMonitorPaused()"
      >
        <AppIcon
          :name="clipboardStore.paused ? 'refresh' : 'shield'"
          :size="12"
        />
        <span>{{ clipboardStore.paused ? t('clipboardHistory.resumeMonitor') : t('clipboardHistory.pauseMonitor') }}</span>
      </button>

      <button
        class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark text-foreground dark:text-foreground-dark disabled:opacity-50"
        :disabled="clipboardStore.ocrRunning"
        @click="handleOcr"
      >
        <AppIcon
          name="scan-text"
          :size="12"
          class="text-primary"
        />
        <span>{{ clipboardStore.ocrRunning ? t('clipboardHistory.ocrRunning') : t('clipboardHistory.ocrFromClipboard') }}</span>
      </button>

      <button
        v-if="clipboardStore.queueIds.length > 0"
        class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs bg-primary text-white hover:bg-primary-hover"
        @click="clipboardStore.pasteNextInQueue()"
      >
        <AppIcon
          name="list-checks"
          :size="12"
        />
        <span>{{ t('clipboardHistory.queueNext', { count: clipboardStore.queueIds.length }) }}</span>
      </button>

      <button
        v-if="entries.length > 0"
        class="ml-auto px-2 py-1 rounded-md text-xs text-muted hover:text-error hover:bg-error/10 transition-colors"
        @click="clipboardStore.clearUnpinned()"
      >
        {{ t('clipboardHistory.clearUnpinned') }}
      </button>
    </div>

    <!-- 多选拼装条 -->
    <div
      v-if="clipboardStore.selectedIds.length > 0"
      class="flex items-center justify-between gap-2 px-3 py-1.5 bg-primary/10 dark:bg-primary/20 border-b border-primary/20 text-xs shrink-0"
    >
      <span class="font-medium text-primary">
        {{ t('clipboardHistory.selectedCount', { count: clipboardStore.selectedIds.length }) }}
      </span>
      <div class="flex items-center gap-1.5">
        <button
          class="px-2 py-0.5 rounded bg-white dark:bg-background-dark border border-black/10 dark:border-white/10 hover:border-primary"
          @click="handleCombineToPrompt"
        >
          {{ t('editor.newPrompt') }}
        </button>
        <button
          class="px-2 py-0.5 rounded bg-primary text-white hover:bg-primary-hover"
          @click="handleCombineToAi"
        >
          {{ t('clipboardHistory.assembleSelected', { count: clipboardStore.selectedIds.length }) }}
        </button>
        <button
          class="px-1.5 py-0.5 text-muted hover:text-foreground dark:hover:text-foreground-dark"
          @click="clipboardStore.clearSelection()"
        >
          {{ t('clipboardHistory.clearSelection') }}
        </button>
      </div>
    </div>

    <!-- 历史条目列表 -->
    <div class="flex-1 min-h-0 overflow-y-auto p-2 space-y-1.5">
      <div
        v-if="entries.length === 0"
        class="h-full min-h-[160px] flex flex-col items-center justify-center text-center px-6 text-muted"
      >
        <AppIcon
          name="clipboard"
          :size="28"
          class="opacity-35 mb-2"
        />
        <p class="text-sm font-medium">
          {{ t('clipboardHistory.empty') }}
        </p>
        <p class="text-xs opacity-75 mt-1">
          {{ t('clipboardHistory.emptyHint') }}
        </p>
      </div>

      <div
        v-for="(entry, idx) in entries"
        :key="entry.id"
        class="group p-2.5 rounded-lg border transition-colors"
        :class="clipboardStore.selectedIds.includes(entry.id)
          ? 'border-primary/50 bg-primary/5 dark:bg-primary/15'
          : 'border-black/5 dark:border-white/10 hover:bg-surface/60 dark:hover:bg-surface-dark/60'"
      >
        <div class="flex items-start gap-2">
          <input
            type="checkbox"
            class="mt-1 shrink-0"
            :checked="clipboardStore.selectedIds.includes(entry.id)"
            @change="clipboardStore.toggleSelect(entry.id)"
          >
          <div
            class="flex-1 min-w-0 cursor-pointer"
            @click="clipboardStore.pasteText(entry.text)"
          >
            <div class="flex items-center gap-1.5 mb-0.5">
              <span
                v-if="idx < 9"
                class="text-[10px] font-mono px-1 rounded bg-surface dark:bg-surface-dark text-muted"
              >#{{ idx + 1 }}</span>
              <AppIcon
                v-if="entry.pinned"
                name="pin"
                :size="11"
                class="text-primary shrink-0"
              />
              <span
                v-if="entry.sourceApp"
                class="text-[10px] px-1.5 py-0.2 rounded bg-black/5 dark:bg-white/10 text-muted truncate max-w-[140px]"
              >{{ entry.sourceApp }}</span>
              <span class="text-[10px] text-muted/70 ml-auto shrink-0">{{ entry.createdAt.slice(11, 16) }}</span>
            </div>
            <p class="text-xs text-foreground dark:text-foreground-dark line-clamp-2 break-words whitespace-pre-wrap">
              {{ entry.text }}
            </p>
          </div>
        </div>

        <div class="flex items-center gap-1 mt-1.5 pl-6 opacity-80 group-hover:opacity-100">
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="clipboardStore.togglePin(entry.id)"
          >
            {{ entry.pinned ? t('clipboardHistory.unpin') : t('clipboardHistory.pin') }}
          </button>
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="clipboardStore.enqueue(entry.id)"
          >
            {{ t('clipboardHistory.queueAdd') }}
          </button>
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="uiStore.openToolbox(entry.text)"
          >
            {{ t('clipboardHistory.sendToToolbox') }}
          </button>
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="emit('sendToAi', entry.text)"
          >
            {{ t('clipboardHistory.sendToAi') }}
          </button>
          <button
            v-if="isTauri()"
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="openSticker(entry.text, entry.sourceApp)"
          >
            {{ t('preview.stickerShort') }}
          </button>
          <button
            class="ml-auto px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted"
            @click="clipboardStore.copyText(entry.text)"
          >
            {{ t('clipboardHistory.copy') }}
          </button>
          <button
            class="px-1.5 py-0.5 rounded text-[11px] text-muted hover:text-error hover:bg-error/10"
            @click="clipboardStore.deleteEntry(entry.id)"
          >
            {{ t('common.delete') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
