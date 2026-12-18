<script setup lang="ts">
/**
 * AI 快捷优化设置区块：服务配置 + 快捷键 + 推理模式 + 优化模板
 * 数据直接读写 settingsStore；状态提示通过 status 事件交由父级展示
 */
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSettingsStore } from '@/stores/settingsStore'
import { testAiConnection, describeAiError } from '@/services/ai'
import { DEFAULT_OPTIMIZE_TEMPLATE } from '@/types'
import HotkeyRow from './HotkeyRow.vue'
import AppIcon from '@shared/ui/components/AppIcon.vue'

const props = defineProps<{
  /** 正在捕获的快捷键字段（捕获按键的监听在父级） */
  capturingField: string | null
}>()

const emit = defineEmits<{
  capture: [field: 'optimizeHotkey' | 'clipboardOptimizeHotkey']
  cancel: []
  status: [message: string]
}>()

const { t } = useI18n()
const settingsStore = useSettingsStore()

const optimizeHotkey = computed(() => settingsStore.optimizeHotkey)
const clipboardOptimizeHotkey = computed(() => settingsStore.clipboardOptimizeHotkey)

// AI 优化设置（输入防抖自动保存 + 失焦/窗口隐藏/卸载兜底，防止未失焦即关机丢失）
const aiBaseUrl = ref(settingsStore.aiBaseUrl)
const aiApiKey = ref(settingsStore.aiApiKey)
const aiModel = ref(settingsStore.aiModel)
const optimizeTemplate = ref(settingsStore.optimizeTemplate)
const optimizeThinking = ref(settingsStore.optimizeThinking)
const optimizePreview = ref(settingsStore.optimizePreview)
const aiPrivacyScrub = ref(settingsStore.aiPrivacyScrub ?? true)
const isTestingAi = ref(false)
const showApiKey = ref(false)

type TextAiField = 'aiBaseUrl' | 'aiApiKey' | 'aiModel' | 'optimizeTemplate'
const AUTO_SAVE_DELAY_MS = 400
const inflightValues: Partial<Record<TextAiField, string>> = {}
let autoSaveTimer: ReturnType<typeof setTimeout> | null = null

const clearAutoSaveTimer = () => {
  if (autoSaveTimer) {
    clearTimeout(autoSaveTimer)
    autoSaveTimer = null
  }
}

const syncFieldFromStore = (next: string, prev: string | undefined, localRef: { value: string }, trim = true) => {
  const current = trim ? localRef.value.trim() : localRef.value
  if (prev === undefined || current === prev) {
    localRef.value = next
  }
}

// 响应 store 加载后的异步更新（如钥匙串加载完附加 key），且不覆盖用户正在输入的未保存修改
watch(
  () => settingsStore.aiApiKey,
  (next, prev) => syncFieldFromStore(next, prev, aiApiKey, true)
)
watch(
  () => settingsStore.aiBaseUrl,
  (next, prev) => syncFieldFromStore(next, prev, aiBaseUrl, true)
)
watch(
  () => settingsStore.aiModel,
  (next, prev) => syncFieldFromStore(next, prev, aiModel, true)
)
watch(
  () => settingsStore.optimizeTemplate,
  (next, prev) => syncFieldFromStore(next, prev, optimizeTemplate, false)
)
watch(
  () => settingsStore.optimizeThinking,
  (v) => {
    optimizeThinking.value = v
  }
)
watch(
  () => settingsStore.optimizePreview,
  (v) => {
    optimizePreview.value = v
  }
)
watch(
  () => settingsStore.aiPrivacyScrub,
  (v) => {
    aiPrivacyScrub.value = v ?? true
  }
)

const collectDirtyUpdates = (trimInputs: boolean) => {
  const nextBaseUrl = aiBaseUrl.value.trim()
  const nextApiKey = aiApiKey.value.trim()
  const nextModel = aiModel.value.trim()
  if (trimInputs) {
    aiBaseUrl.value = nextBaseUrl
    aiApiKey.value = nextApiKey
    aiModel.value = nextModel
  }

  const candidates: Record<TextAiField, string> = {
    aiBaseUrl: nextBaseUrl,
    aiApiKey: nextApiKey,
    aiModel: nextModel,
    optimizeTemplate: optimizeTemplate.value,
  }
  const updates: Partial<Record<TextAiField, string>> = {}
  for (const key of Object.keys(candidates) as TextAiField[]) {
    const baseline = inflightValues[key] ?? settingsStore[key]
    if (candidates[key] !== baseline) {
      updates[key] = candidates[key]
    }
  }
  return Object.keys(updates).length > 0 ? updates : null
}

const flushAiFields = async (trimInputs = false) => {
  clearAutoSaveTimer()
  const updates = collectDirtyUpdates(trimInputs)
  if (!updates) return

  const keys = Object.keys(updates) as TextAiField[]
  for (const key of keys) {
    inflightValues[key] = updates[key]
  }
  try {
    await settingsStore.updateSettings(updates)
  } finally {
    for (const key of keys) {
      if (inflightValues[key] === updates[key]) {
        delete inflightValues[key]
      }
    }
  }
}

const saveAiFields = (trimInputs = false) => {
  flushAiFields(trimInputs).catch((error) => {
    emit('status', t('aiSettings.saveFailed', { error: error instanceof Error ? error.message : String(error) }))
  })
}

const scheduleAutoSave = () => {
  clearAutoSaveTimer()
  autoSaveTimer = setTimeout(() => {
    saveAiFields(false)
  }, AUTO_SAVE_DELAY_MS)
}

const handleWindowFocusLost = () => {
  saveAiFields(false)
}

const handleVisibilityChange = () => {
  if (document.hidden) {
    saveAiFields(false)
  }
}

onMounted(() => {
  window.addEventListener('blur', handleWindowFocusLost)
  window.addEventListener('pagehide', handleWindowFocusLost)
  document.addEventListener('visibilitychange', handleVisibilityChange)
})

// 组件卸载时确保未失焦/防抖中的修改立即落盘保存
onUnmounted(() => {
  window.removeEventListener('blur', handleWindowFocusLost)
  window.removeEventListener('pagehide', handleWindowFocusLost)
  document.removeEventListener('visibilitychange', handleVisibilityChange)
  flushAiFields(true).catch(() => {})
})

// 恢复默认优化模板：清空 = 使用内置默认（模板正文单源维护在 shared/types.ts）
const resetTemplate = () => {
  optimizeTemplate.value = ''
  saveAiFields(false)
  emit('status', t('aiSettings.templateReset'))
}

// 把内置默认模板填入编辑框，便于在其基础上自定义（输入防抖/失焦后保存）
const fillDefaultTemplate = () => {
  optimizeTemplate.value = DEFAULT_OPTIMIZE_TEMPLATE
  scheduleAutoSave()
}

// 切换推理模式（即时保存）
const toggleThinking = () => {
  settingsStore.updateSettings({ optimizeThinking: optimizeThinking.value }).catch((error) => {
    emit('status', t('settings.saveFailed', { error: error instanceof Error ? error.message : String(error) }))
  })
}

// 切换优化结果预览确认（即时保存）
const togglePreview = () => {
  settingsStore.updateSettings({ optimizePreview: optimizePreview.value }).catch((error) => {
    emit('status', t('aiSettings.saveFailed', { error: error instanceof Error ? error.message : String(error) }))
  })
}

// 切换请求前敏感信息可逆脱敏
const togglePrivacyScrub = () => {
  settingsStore.updateSettings({ aiPrivacyScrub: aiPrivacyScrub.value }).catch((error) => {
    emit('status', t('aiSettings.saveFailed', { error: error instanceof Error ? error.message : String(error) }))
  })
}

// 测试 AI 连接（自动同步当前表单最新值并测试）
const handleTestAi = async () => {
  isTestingAi.value = true
  emit('status', t('aiSettings.testingConn'))
  try {
    await flushAiFields(true)
    const reply = await testAiConnection(
      aiBaseUrl.value.trim(),
      aiApiKey.value.trim(),
      aiModel.value.trim(),
      optimizeThinking.value
    )
    emit('status', t('aiSettings.testSuccess', { reply: reply.slice(0, 30) }))
  } catch (error) {
    emit('status', t('aiSettings.testFailed', { error: describeAiError(error, t) }))
  } finally {
    isTestingAi.value = false
  }
}
</script>

<template>
  <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4">
    <div class="flex items-center justify-between mb-2">
      <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark">
        <AppIcon
          name="sparkles"
          :size="14"
          class="text-primary"
        />
        <span>{{ t('aiSettings.sectionTitle') }}</span>
      </h4>
      <button
        class="px-3 py-1 rounded-md text-xs border border-black/10 dark:border-white/10 hover:bg-surface dark:hover:bg-surface-dark text-foreground dark:text-foreground-dark disabled:opacity-50 transition-colors"
        :disabled="isTestingAi"
        @click="handleTestAi"
      >
        {{ isTestingAi ? t('aiSettings.testing') : t('aiSettings.testConnection') }}
      </button>
    </div>

    <div class="setting-item flex items-center justify-between py-1.5">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">API Key</span>
      <div class="flex items-center w-44 px-2 py-1 rounded-md border border-black/10 dark:border-white/10 bg-white/60 dark:bg-black/20 gap-1.5 focus-within:border-primary">
        <input
          v-model="aiApiKey"
          :type="showApiKey ? 'text' : 'password'"
          placeholder="sk-..."
          class="min-w-0 flex-1 text-sm bg-transparent text-foreground dark:text-foreground-dark outline-none"
          @input="scheduleAutoSave"
          @change="saveAiFields(true)"
          @blur="saveAiFields(true)"
          @keydown.enter="saveAiFields(true); ($event.target as HTMLElement)?.blur()"
        >
        <button
          type="button"
          class="shrink-0 p-0.5 rounded text-muted hover:text-foreground dark:hover:text-foreground-dark leading-none flex items-center justify-center transition-colors"
          :aria-label="showApiKey ? t('aiSettings.hideApiKey') : t('aiSettings.showApiKey')"
          :title="showApiKey ? t('aiSettings.hideApiKey') : t('aiSettings.showApiKey')"
          @mousedown.prevent
          @click="showApiKey = !showApiKey"
        >
          <AppIcon
            :name="showApiKey ? 'eye-off' : 'eye'"
            :size="14"
          />
        </button>
      </div>
    </div>

    <div class="setting-item flex items-center justify-between py-1.5">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiSettings.baseUrl') }}</span>
      <input
        v-model="aiBaseUrl"
        type="text"
        placeholder="https://api.deepseek.com"
        class="w-40 px-2 py-1 rounded border border-surface dark:border-surface-dark text-sm bg-transparent text-foreground dark:text-foreground-dark"
        @input="scheduleAutoSave"
        @change="saveAiFields(true)"
        @blur="saveAiFields(true)"
        @keydown.enter="saveAiFields(true); ($event.target as HTMLElement)?.blur()"
      >
    </div>

    <div class="setting-item flex items-center justify-between py-1.5">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiSettings.model') }}</span>
      <input
        v-model="aiModel"
        type="text"
        placeholder="deepseek-flash"
        class="w-40 px-2 py-1 rounded border border-surface dark:border-surface-dark text-sm bg-transparent text-foreground dark:text-foreground-dark"
        @input="scheduleAutoSave"
        @change="saveAiFields(true)"
        @blur="saveAiFields(true)"
        @keydown.enter="saveAiFields(true); ($event.target as HTMLElement)?.blur()"
      >
    </div>

    <HotkeyRow
      :label="t('aiSettings.optimizeHotkey')"
      :hotkey="optimizeHotkey"
      :capturing="props.capturingField === 'optimizeHotkey'"
      @start="emit('capture', 'optimizeHotkey')"
      @cancel="emit('cancel')"
    />

    <HotkeyRow
      :label="t('aiSettings.clipboardHotkey')"
      :hotkey="clipboardOptimizeHotkey"
      :capturing="props.capturingField === 'clipboardOptimizeHotkey'"
      :hint="t('aiSettings.clipboardHotkeyHint')"
      @start="emit('capture', 'clipboardOptimizeHotkey')"
      @cancel="emit('cancel')"
    />

    <div class="setting-item flex items-center justify-between py-1.5">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiSettings.thinkingMode') }}</span>
      <label class="flex items-center gap-1.5 text-xs text-muted cursor-pointer">
        <input
          v-model="optimizeThinking"
          type="checkbox"
          class="w-4 h-4"
          @change="toggleThinking"
        >
        {{ t('aiSettings.thinkingLabel') }}
      </label>
    </div>

    <div
      class="setting-item flex items-center justify-between py-1.5"
      :title="t('aiSettings.previewHint')"
    >
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiSettings.previewLabel') }}</span>
      <input
        v-model="optimizePreview"
        type="checkbox"
        class="w-4 h-4"
        @change="togglePreview"
      >
    </div>

    <div
      class="setting-item flex items-center justify-between py-1.5"
      :title="t('aiPrivacy.scrubHint')"
    >
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark flex items-center gap-1.5">
        <AppIcon
          name="shield"
          :size="13"
          class="text-primary"
        />
        <span>{{ t('aiPrivacy.scrubLabel') }}</span>
      </span>
      <input
        v-model="aiPrivacyScrub"
        type="checkbox"
        class="w-4 h-4"
        @change="togglePrivacyScrub"
      >
    </div>

    <div class="py-1.5">
      <div class="flex items-center justify-between">
        <span class="setting-label text-xs text-muted">{{ t('aiSettings.templateLabel') }}</span>
        <div class="flex gap-3">
          <button
            class="text-xs text-primary hover:underline"
            @click="fillDefaultTemplate"
          >
            {{ t('aiSettings.fillDefault') }}
          </button>
          <button
            class="text-xs text-primary hover:underline"
            @click="resetTemplate"
          >
            {{ t('aiSettings.resetDefault') }}
          </button>
        </div>
      </div>
      <textarea
        v-model="optimizeTemplate"
        rows="3"
        :placeholder="t('aiSettings.templatePlaceholder')"
        class="w-full mt-1 px-2 py-1 rounded border border-surface dark:border-surface-dark text-xs bg-transparent text-foreground dark:text-foreground-dark resize-none"
        @input="scheduleAutoSave"
        @change="saveAiFields(false)"
        @blur="saveAiFields(false)"
      />
    </div>
  </div>
</template>
