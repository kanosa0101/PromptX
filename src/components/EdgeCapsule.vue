<script setup lang="ts">
/**
 * 贴边悬浮迷你胶囊（index.html?view=capsule）
 * 失焦隐藏主窗口后驻留屏幕右侧边缘，有新剪贴板记录时流光脉冲提示，单击即展开主面板。
 */
import { onMounted, onUnmounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import brandMarkImg from '@shared/ui/assets/brand-mark.png'
import AppIcon from '@shared/ui/components/AppIcon.vue'

const { t } = useI18n()
const pulsing = ref(false)
let unlisten: UnlistenFn | null = null
let pulseTimer: ReturnType<typeof setTimeout> | null = null

const expandMain = () => {
  invoke('expand_from_capsule').catch(() => {})
}

onMounted(async () => {
  unlisten = await listen('clipboard-pulse', () => {
    pulsing.value = true
    if (pulseTimer) clearTimeout(pulseTimer)
    pulseTimer = setTimeout(() => {
      pulsing.value = false
    }, 1400)
  }).catch(() => null)
})

onUnmounted(() => {
  unlisten?.()
  if (pulseTimer) clearTimeout(pulseTimer)
})
</script>

<template>
  <div class="w-screen h-screen flex items-center justify-center p-1 bg-transparent select-none">
    <button
      class="w-full h-full rounded-2xl border backdrop-blur-md shadow-xl flex flex-col items-center justify-center gap-1.5 transition-all duration-200 cursor-pointer group"
      :class="pulsing
        ? 'bg-primary/90 border-primary/50 text-white scale-105 shadow-primary/40'
        : 'bg-white/90 dark:bg-slate-900/90 border-black/10 dark:border-white/15 hover:bg-white dark:hover:bg-slate-800'"
      :title="t('capsule.tooltip')"
      @click="expandMain"
    >
      <div
        data-tauri-drag-region
        class="w-5 h-1 rounded-full bg-black/15 dark:bg-white/25 cursor-move"
        @click.stop
      />
      <img
        :src="brandMarkImg"
        alt="PromptX"
        class="w-5 h-5 object-contain group-hover:scale-110 transition-transform"
      >
      <AppIcon
        name="chevron-down"
        :size="11"
        class="opacity-50 rotate-90"
      />
    </button>
  </div>
</template>
