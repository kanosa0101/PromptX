<script setup lang="ts">
/**
 * 桌面置顶对照贴纸窗口（index.html?view=sticker&id=<id>）
 * 支持文本对照与截图区域图片贴图；Ctrl+滚轮调透明度、Alt+滚轮缩放、双击/Esc 关闭。
 */
import { onMounted, onUnmounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import AppIcon from '@shared/ui/components/AppIcon.vue'

interface StickerPayload {
  id: string
  title: string
  content: string
  imageDataUrl?: string
}

const { t } = useI18n()

const params = new URLSearchParams(window.location.search)
const stickerId = params.get('id') || ''

const title = ref(t('stickers.title'))
const content = ref('')
const imageDataUrl = ref('')
const zoom = ref(1)
const opacity = ref(0.95)
const copied = ref(false)

const closeSticker = () => {
  invoke('close_sticker_window', { id: stickerId }).catch(() => {})
}

const copyContent = async () => {
  if (!content.value) return
  try {
    await invoke('copy_text_only', { text: content.value, hideAfter: false })
  } catch {
    await navigator.clipboard.writeText(content.value).catch(() => {})
  }
  copied.value = true
  setTimeout(() => {
    copied.value = false
  }, 1500)
}

const handleWheel = (e: WheelEvent) => {
  if (e.ctrlKey || e.metaKey) {
    e.preventDefault()
    const delta = e.deltaY < 0 ? 0.08 : -0.08
    opacity.value = Math.min(1, Math.max(0.35, Number((opacity.value + delta).toFixed(2))))
  } else if (e.altKey && !imageDataUrl.value) {
    e.preventDefault()
    const delta = e.deltaY < 0 ? 0.1 : -0.1
    zoom.value = Math.min(2, Math.max(0.75, Number((zoom.value + delta).toFixed(2))))
  }
}

const handleKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') {
    e.preventDefault()
    closeSticker()
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeydown)
  if (stickerId) {
    const payload = await invoke<StickerPayload | null>('get_sticker_payload', { id: stickerId }).catch(() => null)
    if (payload) {
      title.value = payload.title || t('stickers.title')
      content.value = payload.content || ''
      imageDataUrl.value = payload.imageDataUrl || ''
    }
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <div
    class="w-screen h-screen flex flex-col overflow-hidden rounded-xl border border-black/15 dark:border-white/15 bg-amber-50/95 dark:bg-slate-900/95 text-foreground dark:text-foreground-dark shadow-2xl"
    :style="{ opacity }"
    @wheel="handleWheel"
  >
    <div
      data-tauri-drag-region
      class="flex items-center justify-between gap-2 px-3 py-1.5 bg-amber-100/80 dark:bg-slate-800/90 border-b border-black/5 dark:border-white/10 cursor-move shrink-0"
      @dblclick="closeSticker"
    >
      <div
        data-tauri-drag-region
        class="flex items-center gap-1.5 min-w-0"
      >
        <AppIcon
          name="pin"
          :size="12"
          class="text-primary shrink-0"
        />
        <span class="text-xs font-medium truncate">{{ title }}</span>
      </div>
      <div class="flex items-center gap-1 shrink-0">
        <button
          v-if="!imageDataUrl"
          class="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 text-muted hover:text-primary transition-colors"
          :title="copied ? t('stickers.copied') : t('stickers.copyText')"
          @click="copyContent"
        >
          <AppIcon
            :name="copied ? 'check' : 'copy'"
            :size="12"
          />
        </button>
        <button
          class="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 text-muted hover:text-error transition-colors"
          :title="t('stickers.close')"
          @click="closeSticker"
        >
          <AppIcon
            name="close"
            :size="12"
          />
        </button>
      </div>
    </div>

    <div
      v-if="imageDataUrl"
      class="flex-1 min-h-0 flex items-center justify-center p-1.5 bg-black/5 dark:bg-black/30 overflow-hidden"
    >
      <img
        :src="imageDataUrl"
        alt=""
        draggable="false"
        class="max-w-full max-h-full object-contain rounded"
      >
    </div>
    <div
      v-else
      class="flex-1 min-h-0 overflow-y-auto p-3"
    >
      <pre
        class="whitespace-pre-wrap break-words font-sans leading-relaxed select-text"
        :style="{ fontSize: `${Math.round(13 * zoom)}px` }"
      >{{ content }}</pre>
    </div>

    <div class="px-3 py-1 text-[10px] text-muted border-t border-black/5 dark:border-white/5 flex justify-between shrink-0">
      <span>{{ t('stickers.opacityHint') }}</span>
      <span>{{ Math.round(opacity * 100) }}%</span>
    </div>
  </div>
</template>
