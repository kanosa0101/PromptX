<template>
  <div class="help-panel p-4 bg-white dark:bg-background-dark">
    <div class="flex items-center justify-between mb-4 pb-2 border-b border-black/5 dark:border-white/5">
      <div class="flex items-center gap-2">
        <img
          :src="brandMarkImg"
          alt=""
          aria-hidden="true"
          class="w-5 h-5 object-contain shrink-0"
        >
        <h3 class="text-base font-medium text-foreground dark:text-foreground-dark">
          {{ t('help.title') }}
        </h3>
      </div>
      <button
        class="p-1.5 rounded-lg hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark flex items-center justify-center transition-colors"
        :aria-label="t('help.closeHelp')"
        @click="$emit('close')"
      >
        <AppIcon
          name="close"
          :size="15"
        />
      </button>
    </div>

    <!-- 快捷键 -->
    <section class="mb-4">
      <h4 class="text-sm font-medium text-foreground dark:text-foreground-dark mb-2">
        {{ t('help.shortcuts') }}
      </h4>
      <div class="space-y-1.5">
        <div
          v-for="item in shortcuts"
          :key="item.keys"
          class="flex items-start justify-between gap-3 text-sm"
        >
          <span class="text-gray-500 dark:text-gray-400">{{ item.desc }}</span>
          <kbd
            class="shrink-0 px-1.5 py-0.5 rounded border border-surface dark:border-surface-dark bg-gray-50 dark:bg-surface-dark text-xs text-foreground dark:text-foreground-dark"
          >{{ item.keys }}</kbd>
        </div>
      </div>
      <p class="mt-2 text-xs text-gray-400 dark:text-gray-500">
        {{ t('help.hotkeyChangeHint') }}
      </p>
    </section>

    <!-- 输出方式 -->
    <section class="mb-4 border-t border-surface dark:border-surface-dark pt-3">
      <h4 class="text-sm font-medium text-foreground dark:text-foreground-dark mb-2">
        {{ t('help.outputMethods') }}
      </h4>
      <p class="text-sm text-gray-500 dark:text-gray-400 leading-relaxed">
        {{ t('help.outputMethodInsert') }}
      </p>
    </section>

    <!-- AI 优化 -->
    <section class="mb-4 border-t border-surface dark:border-surface-dark pt-3">
      <h4 class="text-sm font-medium text-foreground dark:text-foreground-dark mb-2">
        {{ t('help.aiOptimizeSection') }}
      </h4>
      <i18n-t
        keypath="help.outputMethodOptimize"
        tag="p"
        class="text-sm text-gray-500 dark:text-gray-400 leading-relaxed"
      >
        <template #hotkey>
          <kbd class="px-1 rounded border border-surface dark:border-surface-dark text-xs">Alt+Shift+O</kbd>
        </template>
      </i18n-t>
    </section>

    <!-- 数据说明 -->
    <section class="border-t border-surface dark:border-surface-dark pt-3">
      <h4 class="text-sm font-medium text-foreground dark:text-foreground-dark mb-2">
        {{ t('help.dataTitle') }}
      </h4>
      <p class="text-sm text-gray-500 dark:text-gray-400 leading-relaxed">
        {{ t('help.dataHint') }}
      </p>
    </section>

    <footer class="mt-4 pt-3 border-t border-surface dark:border-surface-dark text-xs text-gray-400 dark:text-gray-500">
      {{ t('help.extVersion', { version: appVersion }) }}
    </footer>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import AppIcon from '@shared/ui/components/AppIcon.vue'
import brandMarkImg from '@shared/ui/assets/brand-mark.png'

const { t } = useI18n()

defineEmits<{ close: [] }>()

const appVersion = chrome.runtime.getManifest().version

const shortcuts = [
  { keys: 'Alt+Space', desc: t('help.extOpenPanel') },
  { keys: 'Ctrl+Shift+P', desc: t('help.extOpenPanelAlt') },
  { keys: 'Alt+Shift+X', desc: t('windowSettings.toolboxHotkey') },
  { keys: 'Ctrl+\\', desc: t('preview.toggleDualPane') },
  { keys: '↑ / ↓', desc: t('help.extNavigate') },
  { keys: 'Enter / Ctrl+Enter', desc: `${t('help.extOutput')} / ${t('preview.copyOnly')}` },
  { keys: 'Ctrl+P', desc: t('preview.pinTop') },
  { keys: 'Tab / Shift+Tab', desc: t('help.switchSpace') },
  { keys: 'Ctrl+N', desc: t('help.newPrompt') },
  { keys: 'Esc', desc: t('help.extClearSearch') },
]
</script>

<style scoped>
.help-panel {
  min-height: 100%;
}
</style>
