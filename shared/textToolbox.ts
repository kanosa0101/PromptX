/**
 * 本地确定性文本工具箱（桌面端 + 浏览器扩展端共用）
 * 定位边界：纯本地毫秒级文本清洗、格式化、URL 净化与命名风格转换，
 * 严格独立于「AI 快捷优化」，不消耗额度、不经过任何外部模型。
 */

import type { TextTransformKind } from './types'

export type TextTransformCategory = 'clean' | 'format' | 'case'

export interface TextTransformMeta {
  id: TextTransformKind
  category: TextTransformCategory
  labelKey: string
}

export interface TextTransformResult {
  text: string
  changed: boolean
  error?: string
}

/** 14 种本地文本转换清单（按分类分组展示） */
export const TEXT_TRANSFORM_ACTIONS: readonly TextTransformMeta[] = [
  { id: 'clean_pdf_breaks', category: 'clean', labelKey: 'toolbox.actions.cleanPdfBreaks' },
  { id: 'collapse_blank_lines', category: 'clean', labelKey: 'toolbox.actions.collapseBlankLines' },
  { id: 'strip_markdown', category: 'clean', labelKey: 'toolbox.actions.stripMarkdown' },
  { id: 'clean_url', category: 'clean', labelKey: 'toolbox.actions.cleanUrl' },
  { id: 'dedupe_lines', category: 'clean', labelKey: 'toolbox.actions.dedupeLines' },
  { id: 'sort_lines', category: 'clean', labelKey: 'toolbox.actions.sortLines' },
  { id: 'format_json', category: 'format', labelKey: 'toolbox.actions.formatJson' },
  { id: 'minify_json', category: 'format', labelKey: 'toolbox.actions.minifyJson' },
  { id: 'snake_case', category: 'case', labelKey: 'toolbox.actions.snakeCase' },
  { id: 'camel_case', category: 'case', labelKey: 'toolbox.actions.camelCase' },
  { id: 'pascal_case', category: 'case', labelKey: 'toolbox.actions.pascalCase' },
  { id: 'kebab_case', category: 'case', labelKey: 'toolbox.actions.kebabCase' },
  { id: 'upper_case', category: 'case', labelKey: 'toolbox.actions.upperCase' },
  { id: 'lower_case', category: 'case', labelKey: 'toolbox.actions.lowerCase' },
]

/** 需要被视为 URL 追踪参数的前缀或全名 */
const TRACKING_PARAM_NAMES = new Set([
  'fbclid',
  'gclid',
  'dclid',
  'msclkid',
  'yclid',
  'twclid',
  'igshid',
  'mc_cid',
  'mc_eid',
  'spm',
  'scm',
  'from',
  'isappinstalled',
  'ref_src',
  'ref_url',
  'vd_source',
  'si',
  'share_token',
])

const TRACKING_PARAM_PREFIXES = ['utm_', 'spm_', 'hmb_', 'pk_']

function isTrackingParam(key: string): boolean {
  const lower = key.toLowerCase()
  if (TRACKING_PARAM_NAMES.has(lower)) return true
  return TRACKING_PARAM_PREFIXES.some((prefix) => lower.startsWith(prefix))
}

/** 去除 PDF/网页复制产生的硬换行，同时保留空行分段与 Markdown 列表结构 */
export function removePdfLineBreaks(input: string): string {
  const normalized = input.replace(/\r\n/g, '\n')
  const paragraphs = normalized.split(/\n{2,}/)
  return paragraphs
    .map((para) => {
      const lines = para
        .split('\n')
        .map((line) => line.trim())
        .filter((line) => line.length > 0)
      if (lines.length <= 1) return lines.join('')

      // 若是列表项或标题，不强行合并成一行
      const looksStructured = lines.every((l) => /^([-*+•]|\d+[.)]|#{1,6}\s|>)/.test(l))
      if (looksStructured) return lines.join('\n')

      let out = lines[0]
      for (let i = 1; i < lines.length; i++) {
        const prev = out
        const cur = lines[i]
        // 英文连字符断词合并：exam- + ple -> example
        if (/[A-Za-z]-$/.test(prev) && /^[A-Za-z]/.test(cur)) {
          out = prev.slice(0, -1) + cur
        } else if (/[\u4e00-\u9fff]$/.test(prev) && /^[\u4e00-\u9fff]/.test(cur)) {
          // 中日韩字符间软换行直接无缝拼接
          out = prev + cur
        } else {
          out = prev + ' ' + cur
        }
      }
      return out
    })
    .join('\n\n')
    .trim()
}

/** 压缩多余空行与行尾空格 */
export function collapseBlankLines(input: string): string {
  return input
    .replace(/\r\n/g, '\n')
    .split('\n')
    .map((line) => line.replace(/[ \t]+$/g, ''))
    .join('\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim()
}

/** 剥离常见 Markdown 标记，还原干净纯文本 */
export function stripMarkdown(input: string): string {
  return input
    .replace(/\r\n/g, '\n')
    .replace(/^```[\w-]*\n?/gm, '')
    .replace(/```$/gm, '')
    .replace(/^#{1,6}\s+/gm, '')
    .replace(/^>\s?/gm, '')
    .replace(/!\[([^\]]*)\]\([^)]+\)/g, '$1')
    .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
    .replace(/(`{1,3})([^`\n]+)\1/g, '$2')
    .replace(/(\*\*|__)(.*?)\1/g, '$2')
    .replace(/(\*|_)(.*?)\1/g, '$2')
    .replace(/~~(.*?)~~/g, '$1')
    .replace(/^[-*_]{3,}$/gm, '')
    .replace(/\n{3,}/g, '\n\n')
    .trim()
}

/** 清理文本中所有 HTTP/HTTPS 链接的常见跟踪参数 */
export function cleanTrackingUrls(input: string): string {
  return input.replace(/https?:\/\/[^\s<>"'`)\]\u3002\uff0c\uff01\uff1f\uff1b\uff1a\u3001\u300b\u300d\u3011]+/g, (rawUrl) => {
    const trailingMatch = rawUrl.match(/[.,;:!?]+$/)
    const suffix = trailingMatch ? trailingMatch[0] : ''
    const core = suffix ? rawUrl.slice(0, -suffix.length) : rawUrl
    try {
      const parsed = new URL(core)
      const toDelete: string[] = []
      parsed.searchParams.forEach((_, key) => {
        if (isTrackingParam(key)) {
          toDelete.push(key)
        }
      })
      for (const k of toDelete) {
        parsed.searchParams.delete(k)
      }
      return parsed.toString() + suffix
    } catch {
      return rawUrl
    }
  })
}

/** 将输入拆分为标识符分词（支持 camelCase、PascalCase、snake_case、kebab-case 与空格分隔） */
function splitWords(input: string): string[] {
  return input
    .trim()
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2')
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .split(/[^A-Za-z0-9]+/)
    .filter((w) => w.length > 0)
    .map((w) => w.toLowerCase())
}

function transformIdentifiersByLine(input: string, fn: (words: string[]) => string): string {
  return input
    .replace(/\r\n/g, '\n')
    .split('\n')
    .map((line) => {
      const words = splitWords(line)
      return words.length > 0 ? fn(words) : ''
    })
    .join('\n')
}

export function applyTextTransform(input: string, kind: TextTransformKind): TextTransformResult {
  if (!input.trim()) {
    return { text: input, changed: false }
  }

  let output = input
  switch (kind) {
    case 'clean_pdf_breaks':
      output = removePdfLineBreaks(input)
      break
    case 'collapse_blank_lines':
      output = collapseBlankLines(input)
      break
    case 'strip_markdown':
      output = stripMarkdown(input)
      break
    case 'clean_url':
      output = cleanTrackingUrls(input)
      break
    case 'dedupe_lines': {
      const seen = new Set<string>()
      const lines = input.replace(/\r\n/g, '\n').split('\n')
      output = lines
        .filter((line) => {
          if (seen.has(line)) return false
          seen.add(line)
          return true
        })
        .join('\n')
      break
    }
    case 'sort_lines':
      output = input
        .replace(/\r\n/g, '\n')
        .split('\n')
        .filter((l) => l.trim().length > 0)
        .sort((a, b) => a.localeCompare(b))
        .join('\n')
      break
    case 'format_json':
      try {
        output = JSON.stringify(JSON.parse(input), null, 2)
      } catch (err) {
        return {
          text: input,
          changed: false,
          error: err instanceof Error ? err.message : 'Invalid JSON',
        }
      }
      break
    case 'minify_json':
      try {
        output = JSON.stringify(JSON.parse(input))
      } catch (err) {
        return {
          text: input,
          changed: false,
          error: err instanceof Error ? err.message : 'Invalid JSON',
        }
      }
      break
    case 'snake_case':
      output = transformIdentifiersByLine(input, (w) => w.join('_'))
      break
    case 'kebab_case':
      output = transformIdentifiersByLine(input, (w) => w.join('-'))
      break
    case 'camel_case':
      output = transformIdentifiersByLine(
        input,
        (w) => w[0] + w.slice(1).map((p) => p[0].toUpperCase() + p.slice(1)).join(''),
      )
      break
    case 'pascal_case':
      output = transformIdentifiersByLine(
        input,
        (w) => w.map((p) => p[0].toUpperCase() + p.slice(1)).join(''),
      )
      break
    case 'upper_case':
      output = input.toUpperCase()
      break
    case 'lower_case':
      output = input.toLowerCase()
      break
  }

  return {
    text: output,
    changed: output !== input,
  }
}
