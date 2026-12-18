<template>
  <div class="settings-panel p-4 bg-white dark:bg-background-dark">
    <div class="flex items-center justify-between mb-4 pb-2 border-b border-black/5 dark:border-white/5">
      <div class="flex items-center gap-2">
        <img
          :src="brandMarkImg"
          alt=""
          aria-hidden="true"
          class="w-5 h-5 object-contain shrink-0"
        >
        <h3 class="text-base font-medium text-foreground dark:text-foreground-dark">
          {{ t('common.settings') }}
        </h3>
      </div>
      <button
        class="p-1.5 rounded-lg hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark flex items-center justify-center transition-colors"
        :aria-label="t('common.close')"
        @click="$emit('close')"
      >
        <AppIcon
          name="close"
          :size="15"
        />
      </button>
    </div>

    <!-- 主题设置 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('theme.label') }}</span>
      <select
        v-model="theme"
        class="px-3 py-1.5 rounded border border-surface dark:border-surface-dark text-sm bg-transparent text-foreground dark:text-foreground-dark"
        @change="saveTheme"
      >
        <option value="light">
          {{ t('theme.light') }}
        </option>
        <option value="dark">
          {{ t('theme.dark') }}
        </option>
        <option value="system">
          {{ t('theme.system') }}
        </option>
      </select>
    </div>

    <!-- 语言 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('common.language') }}</span>
      <select
        v-model="language"
        class="px-3 py-1.5 rounded border border-surface dark:border-surface-dark text-sm bg-transparent text-foreground dark:text-foreground-dark"
        @change="saveLanguage"
      >
        <option value="system">
          {{ t('language.system') }}
        </option>
        <option value="zh-CN">
          中文
        </option>
        <option value="en">
          English
        </option>
      </select>
    </div>

    <!-- 最大结果数 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('settings.maxResults') }}</span>
      <input
        v-model.number="maxResults"
        type="number"
        min="5"
        max="50"
        class="px-3 py-1.5 rounded border border-surface dark:border-surface-dark text-sm bg-transparent w-16 text-foreground dark:text-foreground-dark"
        @change="saveSettings()"
      >
    </div>

    <!-- AI 优化设置 -->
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
        <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiSettings.apiKey') }}</span>
        <div class="flex items-center w-44 px-2 py-1 rounded-md border border-black/10 dark:border-white/10 gap-1.5 focus-within:border-primary">
          <input
            v-model="aiApiKey"
            :type="showApiKey ? 'text' : 'password'"
            placeholder="sk-..."
            class="min-w-0 flex-1 text-sm bg-transparent text-foreground dark:text-foreground-dark outline-none"
            @input="scheduleSaveSettings"
            @change="saveSettings(true)"
            @blur="saveSettings(true)"
            @keydown.enter="saveSettings(true); ($event.target as HTMLElement)?.blur()"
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
          @input="scheduleSaveSettings"
          @change="saveSettings(true)"
          @blur="saveSettings(true)"
          @keydown.enter="saveSettings(true); ($event.target as HTMLElement)?.blur()"
        >
      </div>

      <div class="setting-item flex items-center justify-between py-1.5">
        <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiSettings.model') }}</span>
        <input
          v-model="aiModel"
          type="text"
          placeholder="deepseek-flash"
          class="w-40 px-2 py-1 rounded border border-surface dark:border-surface-dark text-sm bg-transparent text-foreground dark:text-foreground-dark"
          @input="scheduleSaveSettings"
          @change="saveSettings(true)"
          @blur="saveSettings(true)"
          @keydown.enter="saveSettings(true); ($event.target as HTMLElement)?.blur()"
        >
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
          @change="saveSettings()"
        >
      </div>

      <div class="setting-item flex items-center justify-between py-1.5">
        <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiSettings.thinkingMode') }}</span>
        <label class="flex items-center gap-1.5 text-xs text-muted cursor-pointer">
          <input
            v-model="optimizeThinking"
            type="checkbox"
            class="w-4 h-4"
            @change="saveSettings()"
          >
          {{ t('aiSettings.thinkingLabel') }}
        </label>
      </div>

      <div
        class="setting-item flex items-center justify-between py-1.5"
        :title="t('aiPrivacy.scrubHint')"
      >
        <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('aiPrivacy.scrubLabel') }}</span>
        <input
          v-model="aiPrivacyScrub"
          type="checkbox"
          class="w-4 h-4"
          @change="saveSettings()"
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
          @input="scheduleSaveSettings"
          @change="saveSettings(false)"
          @blur="saveSettings(false)"
        />
      </div>

      <p class="text-xs text-muted leading-relaxed">
        {{ t('aiSettings.extHint') }}
      </p>
    </div>

    <!-- 桌面端同步 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4">
      <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark mb-1">
        <AppIcon
          name="link"
          :size="14"
          class="text-primary"
        />
        <span>{{ t('nm.extTitle') }}</span>
      </h4>
      <div class="flex items-center justify-between gap-2 mb-2">
        <span
          class="text-xs"
          :class="nmConnected ? 'text-green-600 dark:text-green-400' : 'text-muted'"
        >
          {{ nmConnected ? t('nm.extConnected') : t('nm.extOffline') }}
        </span>
        <button
          class="shrink-0 px-3 py-1 rounded text-xs bg-primary text-white hover:bg-primary-hover"
          @click="nmConnected ? disconnectDesktop() : connectDesktop()"
        >
          {{ nmConnected ? t('nm.extDisconnect') : t('nm.extConnect') }}
        </button>
      </div>
      <div class="flex items-center justify-between gap-2">
        <div class="min-w-0">
          <div class="text-xs text-muted">
            {{ t('nm.extIdLabel') }}
          </div>
          <div class="text-xs font-mono truncate text-foreground dark:text-foreground-dark">
            {{ extensionId }}
          </div>
        </div>
        <button
          class="shrink-0 px-2 py-1 rounded text-xs border border-surface dark:border-surface-dark hover:bg-surface dark:hover:bg-surface-dark text-foreground dark:text-foreground-dark"
          @click="copyExtensionId"
        >
          {{ copyState ? t('nm.copied') : t('nm.copy') }}
        </button>
      </div>
      <p class="text-xs text-muted mt-2 leading-relaxed">
        {{ t('nm.extHint') }}
      </p>
    </div>

    <!-- E2EE WebDAV 同步 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4 space-y-2">
      <div class="flex items-center justify-between gap-2">
        <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark">
          <AppIcon
            name="cloud"
            :size="14"
            class="text-primary"
          />
          <span>{{ t('webdav.sectionTitle') }}</span>
        </h4>
        <button
          class="px-2.5 py-1 rounded text-xs bg-primary text-white hover:bg-primary-hover disabled:opacity-50 shrink-0"
          :disabled="webdavSyncing"
          @click="runWebdavSync"
        >
          {{ webdavSyncing ? t('webdav.syncing') : t('webdav.syncNow') }}
        </button>
      </div>
      <p class="text-xs text-muted leading-relaxed">
        {{ t('webdav.hint') }}
      </p>
      <div class="grid grid-cols-2 gap-1.5">
        <input
          v-model="webdavForm.url"
          type="text"
          :placeholder="t('webdav.urlPlaceholder')"
          class="col-span-2 px-2 py-1 rounded border border-surface dark:border-surface-dark text-xs bg-transparent text-foreground dark:text-foreground-dark"
          @blur="saveWebdav"
        >
        <input
          v-model="webdavForm.username"
          type="text"
          :placeholder="t('webdav.usernameLabel')"
          class="px-2 py-1 rounded border border-surface dark:border-surface-dark text-xs bg-transparent text-foreground dark:text-foreground-dark"
          @blur="saveWebdav"
        >
        <div class="flex items-center px-2 py-1 rounded border border-surface dark:border-surface-dark gap-1">
          <input
            v-model="webdavForm.password"
            :type="showWebdavPass ? 'text' : 'password'"
            :placeholder="t('webdav.passwordLabel')"
            class="min-w-0 flex-1 text-xs bg-transparent text-foreground dark:text-foreground-dark outline-none"
            @blur="saveWebdav"
          >
          <button
            type="button"
            class="text-muted hover:text-foreground dark:hover:text-foreground-dark"
            @click="showWebdavPass = !showWebdavPass"
          >
            <AppIcon
              :name="showWebdavPass ? 'eye-off' : 'eye'"
              :size="12"
            />
          </button>
        </div>
        <div class="col-span-2 flex items-center px-2 py-1 rounded border border-surface dark:border-surface-dark gap-1">
          <input
            v-model="webdavForm.syncPassphrase"
            :type="showWebdavPhrase ? 'text' : 'password'"
            :placeholder="t('webdav.passphraseLabel')"
            class="min-w-0 flex-1 text-xs bg-transparent text-foreground dark:text-foreground-dark outline-none"
            @blur="saveWebdav"
          >
          <button
            type="button"
            class="text-muted hover:text-foreground dark:hover:text-foreground-dark"
            @click="showWebdavPhrase = !showWebdavPhrase"
          >
            <AppIcon
              :name="showWebdavPhrase ? 'eye-off' : 'eye'"
              :size="12"
            />
          </button>
        </div>
      </div>
      <div class="flex items-center justify-between gap-2 text-[11px] text-muted">
        <span>{{ webdavForm.lastSyncAt ? t('webdav.lastSynced', { time: webdavForm.lastSyncAt.slice(0, 16).replace('T', ' ') }) : t('webdav.neverSynced') }}</span>
        <span
          v-if="webdavMessage"
          class="text-primary truncate max-w-[55%]"
        >{{ webdavMessage }}</span>
      </div>
    </div>

    <!-- 使用统计 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4">
      <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark mb-2.5">
        <AppIcon
          name="bar-chart"
          :size="14"
          class="text-primary"
        />
        <span>{{ t('settings.stats.title') }}</span>
      </h4>
      <div class="grid grid-cols-4 gap-2 text-center p-2.5 rounded-xl bg-surface/60 dark:bg-surface-dark/50 border border-black/5 dark:border-white/5">
        <div>
          <div class="text-base font-medium text-foreground dark:text-foreground-dark">
            {{ stats.count }}
          </div>
          <div class="text-xs text-muted">
            {{ t('settings.stats.prompts') }}
          </div>
        </div>
        <div>
          <div class="text-base font-medium text-foreground dark:text-foreground-dark">
            {{ stats.spaces }}
          </div>
          <div class="text-xs text-muted">
            {{ t('settings.stats.spaces') }}
          </div>
        </div>
        <div>
          <div class="text-base font-medium text-foreground dark:text-foreground-dark">
            {{ stats.totalUses }}
          </div>
          <div class="text-xs text-muted">
            {{ t('settings.stats.totalUses') }}
          </div>
        </div>
        <div>
          <div class="text-base font-medium text-foreground dark:text-foreground-dark">
            {{ stats.favorites }}
          </div>
          <div class="text-xs text-muted">
            {{ t('settings.stats.favorites') }}
          </div>
        </div>
      </div>
      <div
        v-if="stats.top.length"
        class="mt-3"
      >
        <div class="text-xs text-muted mb-1">
          {{ t('settings.stats.topUsed') }}
        </div>
        <div
          v-for="(p, i) in stats.top"
          :key="p.id"
          class="flex justify-between gap-2 text-xs py-0.5"
        >
          <span class="truncate text-foreground dark:text-foreground-dark">{{ i + 1 }}. {{ p.title }}</span>
          <span class="shrink-0 text-muted">{{ t('settings.stats.times', { count: p.usageCount }) }}</span>
        </div>
      </div>
      <div
        v-if="stats.lastUsed"
        class="text-xs text-muted mt-2"
      >
        {{ t('settings.stats.lastUsed', { time: stats.lastUsed.slice(0, 16).replace('T', ' ') }) }}
      </div>
    </div>

    <!-- 导入导出 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4">
      <div class="flex gap-2 mb-3">
        <button
          class="flex-1 inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-lg text-sm bg-surface dark:bg-surface-dark hover:bg-surface-hover-light dark:hover:bg-surface-hover-dark text-foreground dark:text-foreground-dark transition-colors"
          @click="handleExport"
        >
          <AppIcon
            name="download"
            :size="14"
          />
          <span>{{ t('settings.importExport.export') }}</span>
        </button>
        <button
          class="flex-1 inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-lg text-sm bg-surface dark:bg-surface-dark hover:bg-surface-hover-light dark:hover:bg-surface-hover-dark text-foreground dark:text-foreground-dark transition-colors"
          @click="handleImport"
        >
          <AppIcon
            name="upload"
            :size="14"
          />
          <span>{{ t('settings.importExport.import') }}</span>
        </button>
      </div>
      <!-- 状态提示 -->
      <div
        v-if="statusMessage"
        class="text-xs text-muted mb-2 text-center"
      >
        {{ statusMessage }}
      </div>
    </div>

    <!-- 关于 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4 text-center flex flex-col items-center">
      <img
        :src="brandMarkImg"
        alt=""
        aria-hidden="true"
        class="w-7 h-7 object-contain mb-1.5"
      >
      <p class="text-xs text-muted">
        {{ t('settings.aboutExt', { version: appVersion }) }}
      </p>
      <p class="text-xs text-muted mt-1">
        {{ t('settings.aboutTagline') }}
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePromptStore } from '@/sidepanel/stores/promptStore'
import { loadLocalAppData, loadAppData, mutateAppData, saveAppData } from '@/lib/storage'
import { applyTheme, type ThemeSetting } from '@/lib/theme'
import { setLocale } from '../i18n'
import { isNmConnected, nmConnect, nmDisconnect, onNmStatusChanged } from '@/lib/nm'
import { mergeLocalOnlyIntoDesktop } from '@/lib/storage'
import { testAiConnection, describeAiError } from '@/lib/ai'
import { DEFAULT_SETTINGS, DEFAULT_OPTIMIZE_TEMPLATE, DEFAULT_WEBDAV_SETTINGS, type WebDavSettings } from '@/types'
import { syncWithWebDav } from '@shared/cryptoSync'
import AppIcon from '@shared/ui/components/AppIcon.vue'
import brandMarkImg from '@shared/ui/assets/brand-mark.png'

onUnmounted(() => {
  window.removeEventListener('pagehide', handlePanelHide)
  document.removeEventListener('visibilitychange', handleVisibilityChange)
  unsubscribeNm()
  if (autoSaveTimer) {
    saveSettings(true)
  }
})

defineEmits<{
  close: []
}>()

const { t } = useI18n()
const promptStore = usePromptStore()
const appVersion = chrome.runtime.getManifest().version

// 使用统计（从当前数据即时计算，不额外落盘）
const stats = computed(() => {
  const prompts = promptStore.prompts
  const totalUses = prompts.reduce((sum, p) => sum + (p.usageCount || 0), 0)
  const top = [...prompts]
    .filter((p) => (p.usageCount || 0) > 0)
    .sort((a, b) => b.usageCount - a.usageCount)
    .slice(0, 5)
    .map((p) => ({ id: p.id, title: p.title, usageCount: p.usageCount }))
  const lastUsed = prompts.reduce<string | null>(
    (latest, p) => (p.lastUsedAt && (!latest || p.lastUsedAt > latest) ? p.lastUsedAt : latest),
    null
  )
  return {
    count: prompts.length,
    spaces: promptStore.spaces.length,
    totalUses,
    favorites: prompts.filter((p) => p.favorite).length,
    top,
    lastUsed
  }
})

const theme = ref('system')
const language = ref('system')
const maxResults = ref(DEFAULT_SETTINGS.maxResults)
const statusMessage = ref<string | null>(null)

// 桌面端同步（Native Messaging）
const nmConnected = ref(isNmConnected())
const copyState = ref(false)
const extensionId = chrome.runtime.id

const unsubscribeNm = onNmStatusChanged((connected) => {
  nmConnected.value = connected
})

const connectDesktop = async () => {
  statusMessage.value = t('nm.extTitle') + '...'
  const ok = await nmConnect()
  if (ok) {
    await mergeLocalOnlyIntoDesktop()
    await promptStore.loadData()
    statusMessage.value = t('nm.extConnected')
  } else {
    statusMessage.value = t('nm.extOffline')
  }
  setTimeout(() => statusMessage.value = null, 3000)
}

const disconnectDesktop = () => {
  nmDisconnect()
  statusMessage.value = t('nm.extOffline')
  setTimeout(() => statusMessage.value = null, 3000)
}

const copyExtensionId = async () => {
  try {
    await navigator.clipboard.writeText(extensionId)
    copyState.value = true
    setTimeout(() => copyState.value = false, 2000)
  } catch {
    // 剪贴板不可用
  }
}

// AI 优化设置（本地编辑，输入防抖自动保存 + 失焦/关闭兜底）
const aiBaseUrl = ref(DEFAULT_SETTINGS.aiBaseUrl)
const aiApiKey = ref('')
const aiModel = ref(DEFAULT_SETTINGS.aiModel)
const optimizeTemplate = ref(DEFAULT_SETTINGS.optimizeTemplate)
const optimizeThinking = ref(false)
const optimizePreview = ref(false)
const aiPrivacyScrub = ref(true)
const isTestingAi = ref(false)
const showApiKey = ref(false)
let autoSaveTimer: ReturnType<typeof setTimeout> | null = null

// E2EE WebDAV 同步配置
const webdavForm = ref<WebDavSettings>({ ...DEFAULT_WEBDAV_SETTINGS })
const showWebdavPass = ref(false)
const showWebdavPhrase = ref(false)
const webdavSyncing = ref(false)
const webdavMessage = ref<string | null>(null)

const clearAutoSaveTimer = () => {
  if (autoSaveTimer) {
    clearTimeout(autoSaveTimer)
    autoSaveTimer = null
  }
}

const handlePanelHide = () => {
  if (autoSaveTimer) {
    saveSettings(false)
  }
}

const handleVisibilityChange = () => {
  if (document.hidden && autoSaveTimer) {
    saveSettings(false)
  }
}

onMounted(async () => {
  window.addEventListener('pagehide', handlePanelHide)
  document.addEventListener('visibilitychange', handleVisibilityChange)
  // 连接尝试放在面板打开时（用户主动操作路径），状态仍由后台连接事件驱动
  const data = await loadLocalAppData()
  theme.value = data.settings?.theme || 'system'
  language.value = data.settings?.language || 'system'
  maxResults.value = data.settings?.maxResults ?? DEFAULT_SETTINGS.maxResults
  aiBaseUrl.value = data.settings?.aiBaseUrl || DEFAULT_SETTINGS.aiBaseUrl
  aiApiKey.value = data.settings?.aiApiKey || ''
  aiModel.value = data.settings?.aiModel || DEFAULT_SETTINGS.aiModel
  optimizeTemplate.value = data.settings?.optimizeTemplate ?? ''
  optimizeThinking.value = data.settings?.optimizeThinking ?? false
  optimizePreview.value = data.settings?.optimizePreview ?? false
  aiPrivacyScrub.value = data.settings?.aiPrivacyScrub ?? true
  webdavForm.value = {
    ...DEFAULT_WEBDAV_SETTINGS,
    ...(data.settings?.webdav || {}),
  }
})

const saveTheme = () => {
  applyTheme(theme.value as ThemeSetting)
  saveSettings()
}

const saveLanguage = () => {
  setLocale(language.value)
  saveSettings()
}

const saveSettings = async (trimInputs = false) => {
  clearAutoSaveTimer()
  const baseUrl = aiBaseUrl.value.trim()
  const apiKey = aiApiKey.value.trim()
  const model = aiModel.value.trim()
  if (trimInputs) {
    aiBaseUrl.value = baseUrl
    aiApiKey.value = apiKey
    aiModel.value = model
  }
  // 原子化读改写：只更新设置字段，空间/提示词保留锁内最新快照，
  // 避免覆盖 background 正在写入的 AI 优化历史
  await mutateAppData((data) => {
    data.settings = {
      ...data.settings,
      theme: theme.value as ThemeSetting,
      language: language.value,
      maxResults: maxResults.value,
      aiBaseUrl: baseUrl,
      aiApiKey: apiKey,
      aiModel: model,
      optimizeTemplate: optimizeTemplate.value,
      optimizeThinking: optimizeThinking.value,
      optimizePreview: optimizePreview.value,
      aiPrivacyScrub: aiPrivacyScrub.value,
      webdav: { ...webdavForm.value },
    }
  })
}

const saveWebdav = async () => {
  await saveSettings(false)
}

const runWebdavSync = async () => {
  if (!webdavForm.value.url.trim() || !webdavForm.value.syncPassphrase.trim()) {
    webdavMessage.value = t('webdav.missingPassphrase')
    return
  }
  webdavSyncing.value = true
  webdavMessage.value = null
  try {
    await saveWebdav()
    const { merged } = await syncWithWebDav(webdavForm.value, {
      version: 1,
      syncedAt: new Date().toISOString(),
      spaces: promptStore.spaces,
      prompts: promptStore.prompts,
      clipboardHistory: promptStore.clipboardHistory,
    })
    webdavForm.value.lastSyncAt = merged.syncedAt
    await promptStore.applyWebDavMerged(merged)
    await saveWebdav()
    webdavMessage.value = t('webdav.syncSuccess', { prompts: merged.prompts.length })
  } catch (err) {
    webdavMessage.value = t('webdav.syncFailed', {
      error: err instanceof Error ? err.message : String(err),
    })
  } finally {
    webdavSyncing.value = false
  }
}

const scheduleSaveSettings = () => {
  clearAutoSaveTimer()
  autoSaveTimer = setTimeout(() => {
    saveSettings(false)
  }, 400)
}

// 恢复默认优化模板：清空 = 使用内置默认（模板正文单源维护在 shared/types.ts）
const resetTemplate = () => {
  optimizeTemplate.value = ''
  saveSettings()
}

// 把内置默认模板填入编辑框，便于在其基础上自定义（输入防抖/失焦后保存）
const fillDefaultTemplate = () => {
  optimizeTemplate.value = DEFAULT_OPTIMIZE_TEMPLATE
  scheduleSaveSettings()
}

// 测试 AI 连接（自动同步当前表单值并测试）
const handleTestAi = async () => {
  isTestingAi.value = true
  statusMessage.value = t('aiSettings.testingConn')
  try {
    await saveSettings(true)
    const reply = await testAiConnection(aiBaseUrl.value.trim(), aiApiKey.value.trim(), aiModel.value.trim(), optimizeThinking.value)
    statusMessage.value = t('aiSettings.testSuccess', { reply: reply.slice(0, 30) })
  } catch (err) {
    statusMessage.value = t('aiSettings.testFailed', { error: describeAiError(err, t) })
  } finally {
    isTestingAi.value = false
  }
  setTimeout(() => statusMessage.value = null, 5000)
}

const handleExport = async () => {
  const data = await loadAppData()
  const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = `promptx-export-${new Date().toISOString().split('T')[0]}.json`
  a.click()
  URL.revokeObjectURL(url)
  statusMessage.value = t('settings.importExport.exported')
  setTimeout(() => statusMessage.value = null, 2000)
}

const handleImport = async () => {
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = '.json'
  input.onchange = async (e) => {
    const file = (e.target as HTMLInputElement).files?.[0]
    if (!file) return

    try {
      const text = await file.text()
      const data = JSON.parse(text)
      await saveAppData(data)
      await promptStore.loadData()
      statusMessage.value = t('settings.importExport.importSuccessExt', { count: data.prompts?.length || 0 })
    } catch (err) {
      statusMessage.value = t('settings.importExport.importFailed', { error: (err as Error).message })
    }
    setTimeout(() => statusMessage.value = null, 3000)
  }
  input.click()
}
</script>

<style scoped>
.settings-panel {
  min-height: 100%;
}
</style>