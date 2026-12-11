<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSettingsStore } from '@/stores/settingsStore'

const { t } = useI18n()
const settingsStore = useSettingsStore()

const hotkey = computed(() => settingsStore.globalHotkey || 'Alt+Space')
</script>

<template>
  <div
    class="status-bar shrink-0 flex items-center justify-center flex-wrap gap-x-2.5 gap-y-0.5 px-4 py-1.5 text-[11px] text-muted border-t border-black/5 dark:border-white/5 bg-surface/50 dark:bg-surface-dark/40"
    role="status"
  >
    <span>{{ t('statusBar.wake', { hotkey }) }}</span>
    <span class="opacity-35">·</span>
    <span>{{ t('statusBar.new') }}</span>
    <span class="opacity-35">·</span>
    <span>{{ t('statusBar.edit') }}</span>
    <span class="opacity-35">·</span>
    <span>{{ t('statusBar.delete') }}</span>
    <span class="opacity-35">·</span>
    <span>{{ t('statusBar.switch') }}</span>
    <span class="opacity-35">·</span>
    <span>{{ t('statusBar.output') }}</span>
  </div>
</template>
