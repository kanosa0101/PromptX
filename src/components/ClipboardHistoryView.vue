<script setup lang="ts">
/**
 * 桌面端轻量剪贴板历史视图：
 * 保留纯文本回溯、置顶、暂停监听、剪贴板图片识别/翻译，
 * 每条记录直连日常高频动作：去 Markdown / 翻译 / 存为提示词 / 复制 / 删除。
 */
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useClipboardStore } from '@/stores/clipboardStore'
import { useSettingsStore } from '@/stores/settingsStore'
import { useUiStore } from '@/stores/uiStore'
import { stripMarkdown } from '@shared/textClean'
import { isTauri } from '@/utils/isTauri'
import AppIcon from '@shared/ui/components/AppIcon.vue'

const emit = defineEmits<{
  translateText: [text: string]
  saveAsPrompt: [text: string]
  ocrClipboardImage: [mode: 'ocr' | 'translate']
}>()

const { t } = useI18n()
const clipboardStore = useClipboardStore()
const settingsStore = useSettingsStore()
const uiStore = useUiStore()

const entries = computed(() => clipboardStore.filteredEntries)

onMounted(() => {
  if (clipboardStore.entries.length === 0) {
    clipboardStore.loadHistory()
  }
})

const handleStripMarkdown = async (text: string) => {
  const cleaned = stripMarkdown(text)
  await clipboardStore.copyText(cleaned, false)
  uiStore.showAiNotice(t('textClean.stripMarkdownDone'))
  window.setTimeout(() => uiStore.clearAiNotice(), 2200)
}
</script>

<template>
  <div class="flex-1 min-h-0 flex flex-col bg-white dark:bg-background-dark">
    <!-- 控制栏 -->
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
        v-if="isTauri()"
        class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark text-foreground dark:text-foreground-dark disabled:opacity-50"
        :disabled="clipboardStore.ocrRunning"
        @click="emit('ocrClipboardImage', 'ocr')"
      >
        <AppIcon
          name="scan-text"
          :size="12"
          class="text-primary"
        />
        <span>{{ clipboardStore.ocrRunning ? t('clipboardHistory.ocrRunning') : t('screenshot.ocrFromClipboard') }}</span>
      </button>

      <button
        v-if="isTauri()"
        class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark text-foreground dark:text-foreground-dark disabled:opacity-50"
        :disabled="clipboardStore.ocrRunning"
        :title="settingsStore.visionOcrEnabled ? t('screenshot.visionLabel') : ''"
        @click="emit('ocrClipboardImage', 'translate')"
      >
        <AppIcon
          name="languages"
          :size="12"
          class="text-primary"
        />
        <span>{{ t('screenshot.translateClipboardImage') }}</span>
      </button>

      <button
        v-if="entries.length > 0"
        class="ml-auto px-2 py-1 rounded-md text-xs text-muted hover:text-error hover:bg-error/10 transition-colors"
        @click="clipboardStore.clearUnpinned()"
      >
        {{ t('clipboardHistory.clearUnpinned') }}
      </button>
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
        class="group p-2.5 rounded-lg border border-black/5 dark:border-white/10 hover:bg-surface/60 dark:hover:bg-surface-dark/60 transition-colors"
      >
        <div
          class="cursor-pointer"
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
              class="text-[10px] px-1.5 rounded bg-black/5 dark:bg-white/10 text-muted truncate max-w-[140px]"
            >{{ entry.sourceApp }}</span>
            <span class="text-[10px] text-muted/70 ml-auto shrink-0">{{ entry.createdAt.slice(11, 16) }}</span>
          </div>
          <p class="text-xs text-foreground dark:text-foreground-dark line-clamp-2 break-words whitespace-pre-wrap">
            {{ entry.text }}
          </p>
        </div>

        <div class="flex items-center gap-1 mt-1.5 opacity-85 group-hover:opacity-100 flex-wrap">
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="handleStripMarkdown(entry.text)"
          >
            {{ t('textClean.stripMarkdown') }}
          </button>
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="emit('translateText', entry.text)"
          >
            {{ t('translate.translateNow') }}
          </button>
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="emit('saveAsPrompt', entry.text)"
          >
            {{ t('clipboardHistory.saveAsPrompt') }}
          </button>
          <button
            class="px-1.5 py-0.5 rounded text-[11px] hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-primary"
            @click="clipboardStore.togglePin(entry.id)"
          >
            {{ entry.pinned ? t('clipboardHistory.unpin') : t('clipboardHistory.pin') }}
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
