/**
 * PromptX 桌面端类型定义（共享类型见 shared/types.ts）
 */
import type {
  AiSettings,
  PopupPlacement,
  ScreenshotAction,
  TranslateTargetLang,
} from '@shared/types'
import { DEFAULT_AI_SETTINGS } from '@shared/types'

export * from '@shared/types'

export interface Position {
  x: number
  y: number
}

// 设置模型（桌面端：窗口行为 + 翻译/截图/去 Markdown + AI 公共子集）
export interface Settings extends AiSettings {
  globalHotkey: string
  theme: 'light' | 'dark' | 'system'
  language: string
  windowOpacity: number
  windowPosition: Position | null
  autoHide: boolean
  searchDebounce: number
  maxResults: number
  launchAtLogin: boolean
  optimizeHotkey: string
  optimizePreview: boolean
  clipboardOptimizeHotkey: string
  // 划词翻译快捷键
  translateHotkey?: string
  // 一键去除剪贴板 Markdown 快捷键
  markdownCleanHotkey?: string
  // 拉框截图 OCR / 翻译快捷键
  ocrHotkey?: string
  // 截图默认动作（translate / ocr）
  screenshotDefaultAction?: ScreenshotAction
  // 窗口唤起定位策略（remember / center / cursor）
  popupPlacement?: PopupPlacement
  // 轻量文本剪贴板监听开关
  clipboardMonitorEnabled?: boolean
  // 快捷翻译默认目标语言
  translateTargetLang?: TranslateTargetLang
}

export type AppData = import('@shared/types').AppData<Settings>

export interface HotkeyStatus {
  name: string
  hotkey: string
  ok: boolean
}

export type { ImportResult } from '@shared/types'
export type { PromptInput } from '@shared/types'

export const DEFAULT_SETTINGS: Settings = {
  globalHotkey: 'Alt+Space',
  theme: 'system',
  language: 'zh-CN',
  windowOpacity: 0.95,
  windowPosition: null,
  autoHide: true,
  searchDebounce: 300,
  maxResults: 6,
  launchAtLogin: false,
  ...DEFAULT_AI_SETTINGS,
  optimizeHotkey: 'Ctrl+Alt+O',
  clipboardOptimizeHotkey: 'Ctrl+Shift+B',
  optimizePreview: false,
  translateHotkey: 'Ctrl+Alt+T',
  markdownCleanHotkey: 'Ctrl+Shift+M',
  ocrHotkey: 'Ctrl+Shift+Q',
  screenshotDefaultAction: 'translate',
  popupPlacement: 'remember',
  clipboardMonitorEnabled: true,
}
