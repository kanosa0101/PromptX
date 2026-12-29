<script setup lang="ts">
/**
 * 全屏冻结拉框截图遮罩窗（index.html?view=screenshot）
 * 鼠标拖框选区，松开弹出简洁操作条：[翻译] [提取文字] [贴图] [复制] [取消]
 */
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { useSettingsStore } from '@/stores/settingsStore'
import AppIcon from '@shared/ui/components/AppIcon.vue'

interface ScreenshotMeta {
  width: number
  height: number
  dataUrl: string
}

const { t } = useI18n()
const settingsStore = useSettingsStore()

const dataUrl = ref('')
const naturalW = ref(0)
const naturalH = ref(0)
const containerRef = ref<HTMLElement | null>(null)

const dragging = ref(false)
const startX = ref(0)
const startY = ref(0)
const endX = ref(0)
const endY = ref(0)
const hasSelection = ref(false)

const rect = computed(() => {
  const x = Math.min(startX.value, endX.value)
  const y = Math.min(startY.value, endY.value)
  const w = Math.abs(endX.value - startX.value)
  const h = Math.abs(endY.value - startY.value)
  return { x, y, w, h }
})

const pixelSizeLabel = computed(() => {
  const el = containerRef.value
  if (!el || !el.clientWidth || !el.clientHeight) return `${Math.round(rect.value.w)} × ${Math.round(rect.value.h)}`
  const pw = Math.round((rect.value.w / el.clientWidth) * naturalW.value)
  const ph = Math.round((rect.value.h / el.clientHeight) * naturalH.value)
  return `${pw} × ${ph}`
})

const toolbarStyle = computed(() => {
  const el = containerRef.value
  const ch = el?.clientHeight || window.innerHeight
  const cw = el?.clientWidth || window.innerWidth
  const top = rect.value.y + rect.value.h + 10 + 42 < ch ? rect.value.y + rect.value.h + 10 : Math.max(8, rect.value.y - 44)
  const left = Math.min(Math.max(8, rect.value.x), Math.max(8, cw - 330))
  return { left: `${left}px`, top: `${top}px` }
})

const cancelCapture = () => {
  invoke('cancel_screenshot_capture').catch(() => {})
}

const submitAction = (action: 'translate' | 'ocr' | 'pin_image' | 'copy_image') => {
  const el = containerRef.value
  if (!el || rect.value.w < 4 || rect.value.h < 4) {
    cancelCapture()
    return
  }
  const cw = el.clientWidth || window.innerWidth
  const ch = el.clientHeight || window.innerHeight
  invoke('finish_screenshot_selection', {
    action,
    xRatio: rect.value.x / cw,
    yRatio: rect.value.y / ch,
    wRatio: rect.value.w / cw,
    hRatio: rect.value.h / ch,
  }).catch(() => {
    cancelCapture()
  })
}

const onMouseDown = (e: MouseEvent) => {
  if (e.button === 2) {
    cancelCapture()
    return
  }
  if ((e.target as HTMLElement)?.closest('[data-screenshot-toolbar]')) {
    return
  }
  dragging.value = true
  hasSelection.value = false
  startX.value = e.clientX
  startY.value = e.clientY
  endX.value = e.clientX
  endY.value = e.clientY
}

const onMouseMove = (e: MouseEvent) => {
  if (!dragging.value) return
  endX.value = e.clientX
  endY.value = e.clientY
}

const onMouseUp = () => {
  if (!dragging.value) return
  dragging.value = false
  hasSelection.value = rect.value.w >= 4 && rect.value.h >= 4
}

const onKeyDown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') {
    e.preventDefault()
    cancelCapture()
  } else if (e.key === 'Enter' && hasSelection.value) {
    e.preventDefault()
    submitAction(settingsStore.screenshotDefaultAction === 'ocr' ? 'ocr' : 'translate')
  }
}

onMounted(async () => {
  window.addEventListener('keydown', onKeyDown)
  const session = await invoke<ScreenshotMeta | null>('get_screenshot_session').catch(() => null)
  if (!session) {
    cancelCapture()
    return
  }
  naturalW.value = session.width
  naturalH.value = session.height
  dataUrl.value = session.dataUrl
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeyDown)
})
</script>

<template>
  <div
    ref="containerRef"
    class="fixed inset-0 select-none overflow-hidden cursor-crosshair bg-black"
    @mousedown="onMouseDown"
    @mousemove="onMouseMove"
    @mouseup="onMouseUp"
    @contextmenu.prevent="cancelCapture"
  >
    <!-- 冻结桌面底图 -->
    <img
      v-if="dataUrl"
      :src="dataUrl"
      alt=""
      draggable="false"
      class="w-full h-full object-fill pointer-events-none"
    >

    <!-- 未拖框时的半透明蒙层与操作提示 -->
    <div
      v-if="!dragging && !hasSelection"
      class="fixed inset-0 bg-black/35 pointer-events-none flex items-start justify-center pt-10"
    >
      <div class="px-4 py-1.5 rounded-full bg-slate-900/85 text-white text-xs shadow-lg border border-white/15 backdrop-blur">
        {{ t('screenshot.hint') }}
      </div>
    </div>

    <!-- 选区高亮窗口（四周暗遮罩由大 box-shadow 生成） -->
    <div
      v-if="dragging || hasSelection"
      class="fixed border-2 border-primary pointer-events-none"
      :style="{
        left: `${rect.x}px`,
        top: `${rect.y}px`,
        width: `${rect.w}px`,
        height: `${rect.h}px`,
        boxShadow: '0 0 0 9999px rgba(0, 0, 0, 0.45)',
      }"
    >
      <span class="absolute -top-6 left-0 px-1.5 py-0.5 rounded bg-slate-900/90 text-white text-[10px] font-mono whitespace-nowrap">
        {{ pixelSizeLabel }}
      </span>
    </div>

    <!-- 选区浮动操作条 -->
    <div
      v-if="hasSelection && !dragging"
      data-screenshot-toolbar
      class="fixed z-50 flex items-center gap-1 p-1.5 rounded-xl bg-white/95 dark:bg-slate-900/95 border border-black/10 dark:border-white/15 shadow-2xl backdrop-blur cursor-default"
      :style="toolbarStyle"
    >
      <button
        class="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg text-xs font-medium bg-primary text-white hover:bg-primary-hover transition-colors"
        @click="submitAction('translate')"
      >
        <AppIcon
          name="languages"
          :size="13"
        />
        <span>{{ t('screenshot.toolbar.translate') }}</span>
      </button>
      <button
        class="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg text-xs text-foreground dark:text-foreground-dark hover:bg-surface dark:hover:bg-surface-dark transition-colors"
        @click="submitAction('ocr')"
      >
        <AppIcon
          name="scan-text"
          :size="13"
        />
        <span>{{ t('screenshot.toolbar.ocr') }}</span>
      </button>
      <button
        class="inline-flex items-center gap-1 px-2 py-1 rounded-lg text-xs text-foreground dark:text-foreground-dark hover:bg-surface dark:hover:bg-surface-dark transition-colors"
        @click="submitAction('pin_image')"
      >
        <AppIcon
          name="pin"
          :size="13"
        />
        <span>{{ t('screenshot.toolbar.pin') }}</span>
      </button>
      <button
        class="inline-flex items-center gap-1 px-2 py-1 rounded-lg text-xs text-foreground dark:text-foreground-dark hover:bg-surface dark:hover:bg-surface-dark transition-colors"
        @click="submitAction('copy_image')"
      >
        <AppIcon
          name="copy"
          :size="13"
        />
        <span>{{ t('screenshot.toolbar.copy') }}</span>
      </button>
      <button
        class="p-1 rounded-lg text-muted hover:text-error hover:bg-error/10 transition-colors"
        :title="t('screenshot.toolbar.cancel')"
        @click="cancelCapture"
      >
        <AppIcon
          name="close"
          :size="14"
        />
      </button>
    </div>
  </div>
</template>
