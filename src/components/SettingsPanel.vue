<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { getVersion } from '@tauri-apps/api/app'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { relaunch } from '@tauri-apps/plugin-process'
import { isTauri } from '@/utils/isTauri'
import { useSettingsStore } from '@/stores/settingsStore'
import { useUiStore } from '@/stores/uiStore'
import { usePromptStore } from '@/stores/promptStore'
import { useClipboardStore } from '@/stores/clipboardStore'
import type { AppPasteRule, PopupPlacement, WebDavSettings } from '@/types'
import { DEFAULT_WEBDAV_SETTINGS } from '@/types'
import HotkeyRow from './HotkeyRow.vue'
import AiSettingsSection from './AiSettingsSection.vue'
import AppIcon from '@shared/ui/components/AppIcon.vue'
import brandMarkImg from '@shared/ui/assets/brand-mark.png'

const { t } = useI18n()
const settingsStore = useSettingsStore()
const uiStore = useUiStore()
const promptStore = usePromptStore()
const clipboardStore = useClipboardStore()

const emit = defineEmits<{
  close: []
}>()

// 本地可编辑状态（通过 computed 从 store 读取，保存时写回 store）
const theme = computed({
  get: () => settingsStore.theme,
  set: (v: 'light' | 'dark' | 'system') => { settingsStore.setTheme(v) }
})
const language = computed({
  get: () => settingsStore.language,
  set: (v: string) => { settingsStore.updateSettings({ language: v }) }
})
const hotkey = computed(() => settingsStore.globalHotkey)
const windowOpacity = computed({
  get: () => settingsStore.windowOpacity,
  set: (v: number) => { settingsStore.setWindowOpacity(v) }
})
const autoHide = computed({
  get: () => settingsStore.autoHide,
  set: (v: boolean) => { settingsStore.setAutoHide(v) }
})
const launchAtLogin = computed({
  get: () => settingsStore.launchAtLogin,
  set: (v: boolean) => { settingsStore.setLaunchAtLogin(v) }
})
const searchDebounce = computed(() => settingsStore.searchDebounce)
const maxResults = computed(() => settingsStore.maxResults)

// 数值输入在 change 时提交（避免每键一次全量保存），并把越界值钳回范围内
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))
const commitNumber = (e: Event, lo: number, hi: number, fallback: number): number => {
  const input = e.target as HTMLInputElement
  const v = clamp(Number(input.value) || fallback, lo, hi)
  input.value = String(v)
  return v
}
const onDebounceChange = (e: Event) => {
  settingsStore.updateSettings({ searchDebounce: commitNumber(e, 100, 1000, 300) })
}
const onMaxResultsChange = (e: Event) => {
  settingsStore.updateSettings({ maxResults: commitNumber(e, 3, 20, 6) })
}

// 状态提示（本面板与 AI 设置区块共用）
const importStatus = ref<string | null>(null)

// 快捷键捕获状态（记录正在捕获哪个快捷键；按键监听挂在本面板）
type HotkeyField =
  | 'globalHotkey'
  | 'optimizeHotkey'
  | 'clipboardOptimizeHotkey'
  | 'toolboxHotkey'
  | 'ocrHotkey'
  | 'pasteQueueHotkey'
const capturingField = ref<HotkeyField | null>(null)

const popupPlacement = computed({
  get: () => (settingsStore.popupPlacement || 'remember') as PopupPlacement,
  set: (v: PopupPlacement) => {
    settingsStore.updateSettings({ popupPlacement: v })
  },
})
const capsuleEnabled = computed({
  get: () => !!settingsStore.capsuleEnabled,
  set: (v: boolean) => {
    settingsStore.updateSettings({ capsuleEnabled: v })
  },
})
const clipboardMonitorEnabled = computed({
  get: () => settingsStore.clipboardMonitorEnabled !== false,
  set: (v: boolean) => {
    settingsStore.updateSettings({ clipboardMonitorEnabled: v })
  },
})
const toolboxHotkey = computed(() => settingsStore.toolboxHotkey || 'Ctrl+Shift+X')
const ocrHotkey = computed(() => settingsStore.ocrHotkey || 'Ctrl+Shift+Q')
const pasteQueueHotkey = computed(() => settingsStore.pasteQueueHotkey || 'Ctrl+Shift+G')

// 分应用粘贴规则编辑
const newRulePattern = ref('')
const newRuleShortcut = ref<AppPasteRule['shortcutMode']>('auto')
const newRuleFormat = ref<AppPasteRule['formatMode']>('follow')
const newRuleDelay = ref(500)
const appPasteRules = computed(() => settingsStore.appPasteRules || [])

const addPasteRule = () => {
  const pattern = newRulePattern.value.trim()
  if (!pattern) return
  const next: AppPasteRule[] = [
    ...appPasteRules.value,
    {
      id: `rule_${Date.now()}`,
      appPattern: pattern,
      shortcutMode: newRuleShortcut.value,
      formatMode: newRuleFormat.value,
      delayMs: newRuleDelay.value,
    },
  ]
  settingsStore.updateSettings({ appPasteRules: next })
  newRulePattern.value = ''
}

const removePasteRule = (id: string) => {
  const next = appPasteRules.value.filter((r) => r.id !== id)
  settingsStore.updateSettings({ appPasteRules: next })
}

// WebDAV E2EE 同步配置
const webdavForm = ref<WebDavSettings>({
  ...DEFAULT_WEBDAV_SETTINGS,
  ...(settingsStore.webdav || {}),
})
const showWebdavPass = ref(false)
const showWebdavPhrase = ref(false)
const webdavSyncing = ref(false)
const webdavMessage = ref<string | null>(null)

const saveWebdav = async () => {
  await settingsStore.updateSettings({
    webdav: { ...webdavForm.value },
  })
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
    if (isTauri()) {
      const res = await invoke<{ prompts_count: number; syncedAt: string }>('sync_webdav')
      webdavForm.value.lastSyncAt = res.syncedAt
      await Promise.all([promptStore.loadPrompts(), clipboardStore.loadHistory()])
      webdavMessage.value = t('webdav.syncSuccess', { prompts: res.prompts_count })
    }
  } catch (err) {
    webdavMessage.value = t('webdav.syncFailed', {
      error: err instanceof Error ? err.message : String(err),
    })
  } finally {
    webdavSyncing.value = false
  }
}

// 透明度防抖
let opacityTimer: ReturnType<typeof setTimeout> | null = null
const updateOpacity = () => {
  // 实时预览（通过 CSS）
  document.documentElement.style.setProperty('--window-opacity', String(windowOpacity.value))
  if (opacityTimer) clearTimeout(opacityTimer)
  opacityTimer = setTimeout(() => {
    settingsStore.setWindowOpacity(windowOpacity.value)
  }, 300)
}

// 快捷键按键监听
const handleHotkeyCapture = async (e: KeyboardEvent) => {
  const field = capturingField.value
  if (!field) return

  e.preventDefault()
  e.stopPropagation()

  // 获取按键
  const key = e.key.toUpperCase()
  const modifiers: string[] = []

  if (e.altKey) modifiers.push('Alt')
  if (e.ctrlKey) modifiers.push('Ctrl')
  if (e.shiftKey) modifiers.push('Shift')
  if (e.metaKey) modifiers.push('Cmd')

  // 至少需要一个修饰键 + 一个普通键
  if (modifiers.length > 0 && key.length === 1) {
    const fullHotkey = [...modifiers, key].join('+')

    try {
      if (field === 'globalHotkey') {
        // 立即注册新快捷键
        if (isTauri()) {
          await invoke('register_hotkey', { hotkey: fullHotkey })
        }
        await settingsStore.changeHotkey(fullHotkey)
      } else {
        await settingsStore.updateSettings({ [field]: fullHotkey })
      }
      importStatus.value = t('settings.hotkey.updated', { hotkey: fullHotkey })
      await refreshHotkeyStatus()
    } catch (error) {
      importStatus.value = t('settings.hotkey.registerFailed', { error: error instanceof Error ? error.message : String(error) })
    }

    capturingField.value = null
  }
}

// 开始捕获快捷键
const startHotkeyCapture = (field: HotkeyField) => {
  capturingField.value = field
  importStatus.value = t('settings.hotkey.capturePrompt')
}

// 取消捕获
const cancelHotkeyCapture = () => {
  capturingField.value = null
  importStatus.value = null
}

// 保存快捷键后刷新注册状态，冲突立即提示
const refreshHotkeyStatus = async () => {
  try {
    const status = await invoke<{ name: string; hotkey: string; ok: boolean }[]>('get_hotkey_status')
    const failed = status.filter((s) => !s.ok)
    importStatus.value = failed.length
      ? failed.map((s) => t('settings.hotkey.registerFailedStatus', { name: s.name, hotkey: s.hotkey })).join('；')
      : t('settings.hotkey.allNormal')
  } catch {
    // 查询失败忽略
  }
}

// 关闭
const handleClose = () => {
  if (capturingField.value) {
    cancelHotkeyCapture()
  }
  emit('close')
}

// 显示帮助
const showHelp = () => {
  emit('close')
  uiStore.openHelp()
}

// 打开模板库
const openTemplateMarket = () => {
  emit('close')
  uiStore.openTemplateMarket()
}

// 导出数据
const handleExport = async () => {
  try {
    const data = await promptStore.exportData()
    // 创建 JSON 文件并下载
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `promptx-export-${new Date().toISOString().split('T')[0]}.json`
    a.click()
    URL.revokeObjectURL(url)
    importStatus.value = t('settings.importExport.exported')
  } catch (error) {
    importStatus.value = t('settings.importExport.exportFailed', { error: (error as Error).message })
  }
}

// 导入数据
const handleImport = () => {
  // 创建文件选择器（onchange 回调在本函数返回后才执行，需自带错误处理）
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = '.json'
  input.onchange = async (e) => {
    const file = (e.target as HTMLInputElement).files?.[0]
    if (!file) return

    try {
      const text = await file.text()
      const data = JSON.parse(text)

      const result = await promptStore.importData(data, true)
      importStatus.value = t('settings.importExport.importSuccess', { prompts: result.importedPrompts, spaces: result.importedSpaces })
    } catch (error) {
      importStatus.value = t('settings.importExport.importFailed', { error: error instanceof Error ? error.message : String(error) })
    }
  }
  input.click()
}

// 主题选项（computed 保证切换语言后标签即时更新）
const themeOptions = computed(() => [
  { value: 'light', label: t('theme.light') },
  { value: 'dark', label: t('theme.dark') },
  { value: 'system', label: t('theme.system') },
])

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
    null,
  )
  return {
    count: prompts.length,
    spaces: promptStore.spaces.length,
    totalUses,
    favorites: prompts.filter((p) => p.favorite).length,
    top,
    lastUsed,
  }
})

onMounted(() => {
  window.addEventListener('keydown', handleHotkeyCapture)
  loadAppVersionAndNm()
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleHotkeyCapture)
})

// ===== 浏览器扩展同步（Native Messaging） =====
const nmEnabled = ref(false)
const nmRegistered = ref(false)
const nmExtensionId = ref('')
const nmIdInput = ref('')
const nmBusy = ref(false)

const loadNmStatus = async () => {
  try {
    const status = await invoke<{ enabled: boolean; extensionId: string; registered: boolean }>('get_nm_status')
    nmEnabled.value = status.enabled
    nmRegistered.value = status.registered
    nmExtensionId.value = status.extensionId
    nmIdInput.value = status.extensionId
  } catch {
    // 查询失败不打扰
  }
}

const toggleNmSync = async () => {
  nmBusy.value = true
  try {
    const status = await invoke<{ enabled: boolean; extensionId: string; registered: boolean }>(
      'set_nm_sync',
      { enabled: !nmEnabled.value, extensionId: nmIdInput.value },
    )
    nmEnabled.value = status.enabled
    nmRegistered.value = status.registered
    nmExtensionId.value = status.extensionId
    importStatus.value = status.enabled
      ? t('nm.registered')
      : t('common.save')
  } catch (error) {
    importStatus.value = t('nm.applyFailed', { error: error instanceof Error ? error.message : String(error) })
  } finally {
    nmBusy.value = false
  }
}

const loadAppVersionAndNm = async () => {
  await loadAppVersion()
  await loadNmStatus()
}

// ===== 软件更新 =====
const appVersion = ref('')
const updaterState = ref<'idle' | 'checking' | 'available' | 'downloading' | 'uptodate' | 'error'>('idle')
const updaterMessage = ref('')
let pendingUpdate: Update | null = null

const loadAppVersion = async () => {
  try {
    appVersion.value = await getVersion()
  } catch {
    appVersion.value = ''
  }
}

const checkForUpdate = async () => {
  updaterState.value = 'checking'
  updaterMessage.value = ''
  try {
    const update = await check()
    if (update) {
      pendingUpdate = update
      updaterState.value = 'available'
      updaterMessage.value = t('settings.updater.found', { version: update.version, current: appVersion.value })
    } else {
      pendingUpdate = null
      updaterState.value = 'uptodate'
      updaterMessage.value = t('settings.updater.upToDate')
    }
  } catch (error) {
    pendingUpdate = null
    updaterState.value = 'error'
    updaterMessage.value = t('settings.updater.checkFailed', { error: error instanceof Error ? error.message : String(error) })
  }
}

const downloadAndInstall = async () => {
  if (!pendingUpdate) return
  updaterState.value = 'downloading'
  updaterMessage.value = t('settings.updater.downloading')
  try {
    await pendingUpdate.downloadAndInstall()
    await relaunch()
  } catch (error) {
    updaterState.value = 'error'
    updaterMessage.value = t('settings.updater.updateFailed', { error: error instanceof Error ? error.message : String(error) })
  }
}
</script>

<template>
  <div class="settings-panel px-4 pb-4 pt-2 bg-white dark:bg-background-dark">
    <div class="flex items-center justify-between mb-3 pb-2 border-b border-black/5 dark:border-white/5">
      <div
        data-tauri-drag-region
        class="flex items-center gap-2 min-w-0"
      >
        <img
          :src="brandMarkImg"
          alt=""
          aria-hidden="true"
          class="w-5 h-5 object-contain shrink-0"
        >
        <h3 class="text-base font-medium text-foreground dark:text-foreground-dark">
          {{ t('settings.title') }}
        </h3>
      </div>
      <button
        class="p-1.5 rounded-lg hover:bg-surface dark:hover:bg-surface-dark text-muted hover:text-foreground dark:hover:text-foreground-dark transition-colors flex items-center justify-center"
        :aria-label="t('common.close')"
        @click="handleClose"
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
      >
        <option
          v-for="opt in themeOptions"
          :key="opt.value"
          :value="opt.value"
        >
          {{ opt.label }}
        </option>
      </select>
    </div>

    <!-- 语言 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('common.language') }}</span>
      <select
        v-model="language"
        class="px-3 py-1.5 rounded border border-surface dark:border-surface-dark text-sm bg-transparent text-foreground dark:text-foreground-dark"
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

    <!-- 搜索防抖 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('settings.searchDebounce') }}</span>
      <input
        :value="searchDebounce"
        type="number"
        min="100"
        max="1000"
        step="50"
        class="px-3 py-1.5 rounded border border-surface dark:border-surface-dark text-sm bg-transparent w-20 text-foreground dark:text-foreground-dark"
        @change="onDebounceChange"
      >
    </div>

    <!-- 最大结果数 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('settings.maxResults') }}</span>
      <input
        :value="maxResults"
        type="number"
        min="3"
        max="20"
        step="1"
        class="px-3 py-1.5 rounded border border-surface dark:border-surface-dark text-sm bg-transparent w-20 text-foreground dark:text-foreground-dark"
        @change="onMaxResultsChange"
      >
    </div>

    <!-- 快捷键设置 -->
    <HotkeyRow
      :label="t('settings.globalHotkey')"
      :hotkey="hotkey"
      :capturing="capturingField === 'globalHotkey'"
      @start="startHotkeyCapture('globalHotkey')"
      @cancel="cancelHotkeyCapture"
    />

    <!-- 窗口透明度 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('settings.windowOpacity') }}</span>
      <input
        v-model.number="windowOpacity"
        type="range"
        min="0.5"
        max="1"
        step="0.05"
        class="w-24"
        @input="updateOpacity"
      >
      <span class="text-xs text-muted w-12">{{ Math.round(windowOpacity * 100) }}%</span>
    </div>

    <!-- 失去焦点自动隐藏 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('settings.autoHide') }}</span>
      <input
        v-model="autoHide"
        type="checkbox"
        class="w-4 h-4"
      >
    </div>

    <!-- 开机自启动 -->
    <div class="setting-item flex items-center justify-between py-2">
      <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('settings.launchAtLogin') }}</span>
      <input
        v-model="launchAtLogin"
        type="checkbox"
        class="w-4 h-4"
      >
    </div>

    <!-- 窗口定位、贴边胶囊与快捷工具热键 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4 space-y-1.5">
      <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark mb-1">
        <AppIcon
          name="sliders"
          :size="14"
          class="text-primary"
        />
        <span>{{ t('windowSettings.sectionTitle') }}</span>
      </h4>

      <div class="setting-item flex items-center justify-between py-1.5">
        <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('windowSettings.placementLabel') }}</span>
        <select
          v-model="popupPlacement"
          class="px-2.5 py-1 rounded border border-black/10 dark:border-white/10 text-xs bg-transparent text-foreground dark:text-foreground-dark"
        >
          <option
            v-for="mode in (['remember', 'center', 'edge', 'cursor', 'caret'] as const)"
            :key="mode"
            :value="mode"
            class="bg-white dark:bg-background-dark"
          >
            {{ t(`windowSettings.placements.${mode}`) }}
          </option>
        </select>
      </div>

      <div
        class="setting-item flex items-center justify-between py-1.5"
        :title="t('windowSettings.capsuleHint')"
      >
        <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('windowSettings.capsuleLabel') }}</span>
        <input
          v-model="capsuleEnabled"
          type="checkbox"
          class="w-4 h-4"
        >
      </div>

      <div class="setting-item flex items-center justify-between py-1.5">
        <span class="setting-label text-sm text-foreground dark:text-foreground-dark">{{ t('tabs.clipboard') }}</span>
        <input
          v-model="clipboardMonitorEnabled"
          type="checkbox"
          class="w-4 h-4"
        >
      </div>

      <HotkeyRow
        :label="t('windowSettings.toolboxHotkey')"
        :hotkey="toolboxHotkey"
        :capturing="capturingField === 'toolboxHotkey'"
        @start="startHotkeyCapture('toolboxHotkey')"
        @cancel="cancelHotkeyCapture"
      />
      <HotkeyRow
        :label="t('windowSettings.ocrHotkey')"
        :hotkey="ocrHotkey"
        :capturing="capturingField === 'ocrHotkey'"
        @start="startHotkeyCapture('ocrHotkey')"
        @cancel="cancelHotkeyCapture"
      />
      <HotkeyRow
        :label="t('windowSettings.pasteQueueHotkey')"
        :hotkey="pasteQueueHotkey"
        :capturing="capturingField === 'pasteQueueHotkey'"
        @start="startHotkeyCapture('pasteQueueHotkey')"
        @cancel="cancelHotkeyCapture"
      />
    </div>

    <!-- 分应用粘贴适配规则 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4">
      <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark mb-1">
        <AppIcon
          name="wrench"
          :size="14"
          class="text-primary"
        />
        <span>{{ t('appRules.sectionTitle') }}</span>
      </h4>
      <p class="text-xs text-muted mb-2">
        {{ t('appRules.hint') }}
      </p>
      <div class="flex flex-wrap gap-1.5 mb-2">
        <input
          v-model="newRulePattern"
          type="text"
          :placeholder="t('appRules.patternPlaceholder')"
          class="flex-1 min-w-[140px] px-2 py-1 rounded border border-black/10 dark:border-white/10 text-xs bg-transparent"
        >
        <select
          v-model="newRuleShortcut"
          class="px-2 py-1 rounded border border-black/10 dark:border-white/10 text-xs bg-transparent"
        >
          <option
            value="auto"
            class="bg-white dark:bg-background-dark"
          >
            {{ t('appRules.shortcutModes.auto') }}
          </option>
          <option
            value="ctrl_v"
            class="bg-white dark:bg-background-dark"
          >
            {{ t('appRules.shortcutModes.ctrl_v') }}
          </option>
          <option
            value="ctrl_shift_v"
            class="bg-white dark:bg-background-dark"
          >
            {{ t('appRules.shortcutModes.ctrl_shift_v') }}
          </option>
        </select>
        <select
          v-model="newRuleFormat"
          class="px-2 py-1 rounded border border-black/10 dark:border-white/10 text-xs bg-transparent"
        >
          <option
            value="follow"
            class="bg-white dark:bg-background-dark"
          >
            {{ t('appRules.formatModes.follow') }}
          </option>
          <option
            value="plain"
            class="bg-white dark:bg-background-dark"
          >
            {{ t('appRules.formatModes.plain') }}
          </option>
        </select>
        <select
          v-model.number="newRuleDelay"
          class="px-2 py-1 rounded border border-black/10 dark:border-white/10 text-xs bg-transparent"
        >
          <option
            v-for="ms in [300, 500, 800, 1200]"
            :key="ms"
            :value="ms"
            class="bg-white dark:bg-background-dark"
          >
            {{ ms }}ms
          </option>
        </select>
        <button
          class="px-2.5 py-1 rounded text-xs bg-primary text-white hover:bg-primary-hover"
          @click="addPasteRule"
        >
          {{ t('appRules.addRule') }}
        </button>
      </div>
      <div
        v-if="appPasteRules.length > 0"
        class="space-y-1"
      >
        <div
          v-for="rule in appPasteRules"
          :key="rule.id"
          class="flex items-center justify-between gap-2 px-2 py-1 rounded bg-surface/60 dark:bg-surface-dark/50 text-xs"
        >
          <div class="flex items-center gap-2 min-w-0 truncate">
            <span class="font-mono font-medium">{{ rule.appPattern }}</span>
            <span class="text-muted">{{ t(`appRules.shortcutModes.${rule.shortcutMode}`) }}</span>
            <span class="text-muted">{{ t('appRules.delayMs', { ms: rule.delayMs }) }}</span>
          </div>
          <button
            class="text-error hover:underline shrink-0"
            @click="removePasteRule(rule.id)"
          >
            {{ t('appRules.deleteRule') }}
          </button>
        </div>
      </div>
    </div>

    <!-- AI 优化设置 -->
    <AiSettingsSection
      :capturing-field="capturingField"
      @capture="startHotkeyCapture"
      @cancel="cancelHotkeyCapture"
      @status="(message) => (importStatus = message)"
    />

    <!-- E2EE WebDAV 同步 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4 space-y-2">
      <div class="flex items-center justify-between">
        <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark">
          <AppIcon
            name="cloud"
            :size="14"
            class="text-primary"
          />
          <span>{{ t('webdav.sectionTitle') }}</span>
        </h4>
        <button
          class="px-3 py-1 rounded-md text-xs bg-primary text-white hover:bg-primary-hover disabled:opacity-50"
          :disabled="webdavSyncing"
          @click="runWebdavSync"
        >
          {{ webdavSyncing ? t('webdav.syncing') : t('webdav.syncNow') }}
        </button>
      </div>
      <p class="text-xs text-muted">
        {{ t('webdav.hint') }}
      </p>
      <div class="grid grid-cols-2 gap-2">
        <input
          v-model="webdavForm.url"
          type="text"
          :placeholder="t('webdav.urlPlaceholder')"
          class="col-span-2 px-2 py-1 rounded border border-black/10 dark:border-white/10 text-xs bg-transparent"
          @blur="saveWebdav"
        >
        <input
          v-model="webdavForm.username"
          type="text"
          :placeholder="t('webdav.usernameLabel')"
          class="px-2 py-1 rounded border border-black/10 dark:border-white/10 text-xs bg-transparent"
          @blur="saveWebdav"
        >
        <div class="flex items-center px-2 py-1 rounded border border-black/10 dark:border-white/10 gap-1">
          <input
            v-model="webdavForm.password"
            :type="showWebdavPass ? 'text' : 'password'"
            :placeholder="t('webdav.passwordLabel')"
            class="min-w-0 flex-1 text-xs bg-transparent outline-none"
            @blur="saveWebdav"
          >
          <button
            class="text-muted hover:text-foreground"
            @click="showWebdavPass = !showWebdavPass"
          >
            <AppIcon
              :name="showWebdavPass ? 'eye-off' : 'eye'"
              :size="12"
            />
          </button>
        </div>
        <div class="col-span-2 flex items-center px-2 py-1 rounded border border-black/10 dark:border-white/10 gap-1">
          <input
            v-model="webdavForm.syncPassphrase"
            :type="showWebdavPhrase ? 'text' : 'password'"
            :placeholder="t('webdav.passphraseLabel')"
            class="min-w-0 flex-1 text-xs bg-transparent outline-none"
            @blur="saveWebdav"
          >
          <button
            class="text-muted hover:text-foreground"
            @click="showWebdavPhrase = !showWebdavPhrase"
          >
            <AppIcon
              :name="showWebdavPhrase ? 'eye-off' : 'eye'"
              :size="12"
            />
          </button>
        </div>
      </div>
      <div class="flex items-center justify-between text-[11px] text-muted">
        <span>{{ webdavForm.lastSyncAt ? t('webdav.lastSynced', { time: webdavForm.lastSyncAt.slice(0, 16).replace('T', ' ') }) : t('webdav.neverSynced') }}</span>
        <span
          v-if="webdavMessage"
          class="text-primary truncate max-w-[60%]"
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

    <!-- 软件更新 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4">
      <div class="flex items-center justify-between">
        <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark">
          <AppIcon
            name="refresh"
            :size="14"
            class="text-primary"
          />
          <span>{{ t('settings.updater.title') }}</span>
        </h4>
        <span
          v-if="appVersion"
          class="text-xs text-muted"
        >{{ t('settings.updater.currentVersion', { version: appVersion }) }}</span>
      </div>
      <div class="flex items-center justify-between gap-2 mt-2">
        <span
          v-if="updaterMessage"
          class="text-xs text-muted truncate"
        >{{ updaterMessage }}</span>
        <span
          v-else
          class="text-xs text-muted"
        >{{ t('settings.updater.checkHint') }}</span>
        <button
          v-if="updaterState === 'available'"
          class="shrink-0 px-3 py-1.5 rounded text-xs bg-primary text-white hover:bg-primary-hover"
          @click="downloadAndInstall"
        >
          {{ t('settings.updater.downloadAndInstall') }}
        </button>
        <button
          v-else-if="updaterState === 'downloading'"
          class="shrink-0 px-3 py-1.5 rounded text-xs bg-primary text-white opacity-60 cursor-not-allowed"
          disabled
        >
          {{ t('settings.updater.installing') }}
        </button>
        <button
          v-else
          class="shrink-0 px-3 py-1.5 rounded text-xs bg-surface dark:bg-surface-dark hover:bg-surface-hover-light dark:hover:bg-surface-hover-dark text-foreground dark:text-foreground-dark disabled:opacity-50"
          :disabled="updaterState === 'checking'"
          @click="checkForUpdate"
        >
          {{ updaterState === 'checking' ? t('settings.updater.checking') : t('settings.updater.check') }}
        </button>
      </div>
    </div>

    <!-- 浏览器扩展同步 -->
    <div class="border-t border-black/5 dark:border-white/5 pt-4 mt-4">
      <h4 class="flex items-center gap-1.5 text-sm font-medium text-foreground dark:text-foreground-dark mb-1">
        <AppIcon
          name="link"
          :size="14"
          class="text-primary"
        />
        <span>{{ t('nm.title') }}</span>
      </h4>
      <p class="text-xs text-muted mb-2">
        {{ t('nm.hint') }}
      </p>
      <div class="flex items-center gap-2 mb-2">
        <input
          v-model="nmIdInput"
          type="text"
          :disabled="nmEnabled"
          :placeholder="t('nm.extensionIdPlaceholder')"
          class="flex-1 px-2 py-1 rounded border border-surface dark:border-surface-dark text-xs bg-transparent text-foreground dark:text-foreground-dark font-mono disabled:opacity-60"
        >
        <button
          class="shrink-0 px-3 py-1.5 rounded text-xs bg-primary text-white hover:bg-primary-hover disabled:opacity-50"
          :disabled="nmBusy || (!nmEnabled && nmIdInput.trim().length !== 32)"
          @click="toggleNmSync"
        >
          {{ nmEnabled ? t('common.cancel') : t('nm.enable') }}
        </button>
      </div>
      <div class="text-xs text-muted">
        {{ nmRegistered ? t('nm.registered') : t('nm.notRegistered') }}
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
        v-if="importStatus"
        class="text-xs text-muted mb-2 text-center"
      >
        {{ importStatus }}
      </div>
      <div class="flex gap-2">
        <button
          class="flex-1 inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-lg text-sm bg-surface dark:bg-surface-dark hover:bg-surface-hover-light dark:hover:bg-surface-hover-dark text-foreground dark:text-foreground-dark transition-colors"
          @click="openTemplateMarket"
        >
          <AppIcon
            name="book-open"
            :size="14"
          />
          <span>{{ t('market.title') }}</span>
        </button>
        <button
          class="flex-1 inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-lg text-sm bg-primary text-white hover:bg-primary-hover transition-colors"
          @click="showHelp"
        >
          <AppIcon
            name="help"
            :size="14"
          />
          <span>{{ t('common.help') }}</span>
        </button>
      </div>
    </div>
  </div>
</template>
