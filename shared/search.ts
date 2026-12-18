import Fuse from 'fuse.js'
import { pinyin } from 'pinyin-pro'
import type { ClipboardEntry, MatchResult, Prompt, SearchResult, Space } from './types'

/**
 * 搜索与高亮（桌面端 + 浏览器扩展端共用）
 * 支持：五维检索（关键词模糊、拼音首字母/全拼、前缀过滤 tag:/space:/fav:/pin:/has:var、/正则/）
 */

export interface SearchOptions {
  /** 空间列表（解析 space:<名称> 前缀过滤时使用） */
  spaces?: Space[]
}

interface ParsedPromptQuery {
  tags: string[]
  spaceTokens: string[]
  requireFav: boolean
  requirePin: boolean
  requireVar: boolean
  regex: RegExp | null
  remainder: string
}

/** 解析前缀过滤器（tag:/space:/fav:true/is:fav/pin:true/is:pin/has:var）与 /regex/ */
export function parseSearchQuery(rawQuery: string): ParsedPromptQuery {
  const tags: string[] = []
  const spaceTokens: string[] = []
  let requireFav = false
  let requirePin = false
  let requireVar = false
  const textParts: string[] = []

  const tokens = rawQuery.trim().split(/\s+/).filter(Boolean)
  for (const token of tokens) {
    const lower = token.toLowerCase()
    if (lower.startsWith('tag:') && token.length > 4) {
      tags.push(token.slice(4).toLowerCase())
    } else if (lower.startsWith('space:') && token.length > 6) {
      spaceTokens.push(token.slice(6).toLowerCase())
    } else if (lower === 'fav:true' || lower === 'fav:1' || lower === 'is:fav') {
      requireFav = true
    } else if (lower === 'pin:true' || lower === 'pin:1' || lower === 'is:pin') {
      requirePin = true
    } else if (lower === 'has:var' || lower === 'is:var' || lower === 'var:true') {
      requireVar = true
    } else {
      textParts.push(token)
    }
  }

  const remainder = textParts.join(' ').trim()
  let regex: RegExp | null = null
  const regexMatch = remainder.match(/^\/(.+)\/([gimsuy]*)$/)
  if (regexMatch) {
    try {
      const flags = regexMatch[2].replace(/[gy]/g, '')
      regex = new RegExp(regexMatch[1], flags || 'i')
    } catch {
      regex = null
    }
  }

  return {
    tags,
    spaceTokens,
    requireFav,
    requirePin,
    requireVar,
    regex,
    remainder,
  }
}

function collectRegexIndices(text: string, regex: RegExp): Array<[number, number]> {
  const globalFlags = regex.flags.includes('g') ? regex.flags : `${regex.flags}g`
  const scanner = new RegExp(regex.source, globalFlags)
  const indices: Array<[number, number]> = []
  let match: RegExpExecArray | null
  let safety = 0
  while ((match = scanner.exec(text)) !== null && safety < 50) {
    safety += 1
    if (match[0].length === 0) {
      scanner.lastIndex += 1
      continue
    }
    indices.push([match.index, match.index + match[0].length - 1])
  }
  return indices
}

/**
 * 获取字符串的拼音首字母
 */
function getPinyinInitials(text: string): string {
  const py = pinyin(text, { pattern: 'first', toneType: 'none' })
  return py.toLowerCase().replace(/\s+/g, '')
}

/**
 * 获取字符串的完整拼音
 */
function getPinyinFull(text: string): string {
  return pinyin(text, { toneType: 'none', type: 'array' })
    .join('')
    .toLowerCase()
}

// Fuse.js 配置
const fuseOptions = {
  keys: [
    { name: 'title', weight: 0.4 },
    { name: 'content', weight: 0.3 },
    { name: 'tags', weight: 0.2 },
  ],
  threshold: 0.3,
  includeMatches: true,
  findAllMatches: true,
}

// Fuse 实例缓存（按过滤集 key 缓存）
const fuseCache = new Map<string, { source: Prompt[]; fuse: Fuse<Prompt> }>()

/**
 * 获取或创建 Fuse 实例（按空间 ID 缓存，按源列表引用失效）
 */
function getFuseInstance(prompts: Prompt[], spaceId?: string): Fuse<Prompt> {
  const cacheKey = spaceId || '__all__'

  const cached = fuseCache.get(cacheKey)
  if (cached && cached.source === prompts) {
    return cached.fuse
  }

  const filtered = spaceId ? prompts.filter((p) => p.spaceId === spaceId) : prompts
  const fuse = new Fuse(filtered, fuseOptions)
  fuseCache.set(cacheKey, { source: prompts, fuse })
  return fuse
}

/** 拼音索引缓存条目（按提示词对象引用失效，对象被替换时自动重建） */
interface PinyinIndex {
  titleInitials: string
  titleFull: string
  contentInitials: string
  titleLower: string
  contentLower: string
  tagFull: string
  tagLower: string
}

const pinyinIndexCache = new WeakMap<Prompt, PinyinIndex>()

/** 取提示词的拼音/小写索引（跨按键复用，拼音转换是搜索路径上最贵的操作） */
function getPinyinIndex(p: Prompt): PinyinIndex {
  let idx = pinyinIndexCache.get(p)
  if (!idx) {
    const tagText = p.tags.join(' ')
    idx = {
      titleInitials: getPinyinInitials(p.title),
      titleFull: getPinyinFull(p.title),
      contentInitials: getPinyinInitials(p.content),
      titleLower: p.title.toLowerCase(),
      contentLower: p.content.toLowerCase(),
      tagFull: getPinyinFull(tagText),
      tagLower: tagText.toLowerCase(),
    }
    pinyinIndexCache.set(p, idx)
  }
  return idx
}

function matchesStructuredFilters(
  prompt: Prompt,
  parsed: ParsedPromptQuery,
  spaces?: Space[],
): boolean {
  if (parsed.requireFav && !prompt.favorite) return false
  if (parsed.requirePin && !prompt.pinned) return false
  if (parsed.requireVar && (!prompt.variables || prompt.variables.length === 0)) return false

  for (const tagQuery of parsed.tags) {
    const hit = prompt.tags.some((t) => t.toLowerCase().includes(tagQuery))
    if (!hit) return false
  }

  if (parsed.spaceTokens.length > 0) {
    const spaceObj = spaces?.find((s) => s.id === prompt.spaceId)
    const spaceNameLower = spaceObj?.name.toLowerCase() ?? ''
    const spaceIdLower = prompt.spaceId.toLowerCase()
    const ok = parsed.spaceTokens.every(
      (token) => spaceIdLower.includes(token) || spaceNameLower.includes(token),
    )
    if (!ok) return false
  }

  return true
}

/**
 * 列表显示统一排序：置顶 > 收藏 > 创建时间倒序
 */
export function sortPromptsForDisplay<T extends Prompt>(prompts: readonly T[]): T[] {
  return [...prompts].sort((a, b) => {
    const pinDiff = (b.pinned ? 1 : 0) - (a.pinned ? 1 : 0)
    if (pinDiff !== 0) return pinDiff
    const favDiff = (b.favorite ? 1 : 0) - (a.favorite ? 1 : 0)
    if (favDiff !== 0) return favDiff
    return b.createdAt.localeCompare(a.createdAt)
  })
}

/**
 * 搜索提示词（支持拼音、模糊搜索、前缀过滤、/正则/）
 */
export function searchPrompts(
  prompts: Prompt[],
  query: string,
  spaceId?: string,
  options?: SearchOptions,
): SearchResult[] {
  const parsed = parseSearchQuery(query)
  const hasStructured =
    parsed.tags.length > 0 ||
    parsed.spaceTokens.length > 0 ||
    parsed.requireFav ||
    parsed.requirePin ||
    parsed.requireVar

  // 指定了显式 space: 前缀时允许跨当前标签匹配；否则按 spaceId 过滤
  const activeSpaceId = parsed.spaceTokens.length > 0 ? undefined : spaceId
  const baseList = activeSpaceId ? prompts.filter((p) => p.spaceId === activeSpaceId) : prompts
  const filtered = hasStructured
    ? baseList.filter((p) => matchesStructuredFilters(p, parsed, options?.spaces))
    : baseList

  // 无文本查询词时返回过滤结果
  if (!parsed.remainder) {
    return filtered.map((p) => ({ ...p }))
  }

  // 正则搜索分支（/pattern/flags）
  if (parsed.regex) {
    const regex = parsed.regex
    const hits: SearchResult[] = []
    for (const p of filtered) {
      const titleIndices = collectRegexIndices(p.title, regex)
      const contentIndices = collectRegexIndices(p.content, regex)
      const tagHit = p.tags.some((t) => regex.test(t))
      if (titleIndices.length > 0 || contentIndices.length > 0 || tagHit) {
        const matches: MatchResult[] = []
        if (titleIndices.length > 0) matches.push({ key: 'title', indices: titleIndices })
        if (contentIndices.length > 0) matches.push({ key: 'content', indices: contentIndices })
        hits.push({ ...p, matches })
      }
    }
    return hits
  }

  const queryLower = parsed.remainder.toLowerCase()

  // 纯字母走拼音/英文混合检索
  const isPinyinQuery = /^[a-zA-Z]+$/.test(queryLower)
  if (isPinyinQuery) {
    return filtered
      .filter((p) => {
        const idx = getPinyinIndex(p)
        return (
          idx.titleInitials.includes(queryLower) ||
          idx.titleFull.includes(queryLower) ||
          idx.contentInitials.includes(queryLower) ||
          idx.titleLower.includes(queryLower) ||
          idx.contentLower.includes(queryLower) ||
          idx.tagFull.includes(queryLower) ||
          idx.tagLower.includes(queryLower)
        )
      })
      .map((p) => ({ ...p }))
  }

  // 当存在前缀过滤时在 filtered 上新建轻量 Fuse；否则复用空间缓存实例
  const fuse = hasStructured
    ? new Fuse(filtered, fuseOptions)
    : getFuseInstance(prompts, activeSpaceId)
  const results = fuse.search(parsed.remainder)

  return results.map((r) => ({
    ...r.item,
    matches: r.matches?.map((m) => ({
      key: m.key || '',
      indices: m.indices as Array<[number, number]>,
    })),
  }))
}

/** 搜索轻量剪贴板历史条目（支持 app:<进程名> / pin:true / /regex/ / 拼音与关键字） */
export function searchClipboardEntries(
  entries: ClipboardEntry[],
  query: string,
): ClipboardEntry[] {
  const tokens = query.trim().split(/\s+/).filter(Boolean)
  let appToken = ''
  let pinOnly = false
  const textTokens: string[] = []

  for (const tok of tokens) {
    const lower = tok.toLowerCase()
    if (lower.startsWith('app:') && tok.length > 4) {
      appToken = lower.slice(4)
    } else if (lower === 'pin:true' || lower === 'is:pin') {
      pinOnly = true
    } else {
      textTokens.push(tok)
    }
  }

  let list = [...entries].sort((a, b) => {
    const pinDiff = (b.pinned ? 1 : 0) - (a.pinned ? 1 : 0)
    if (pinDiff !== 0) return pinDiff
    return b.createdAt.localeCompare(a.createdAt)
  })

  if (pinOnly) {
    list = list.filter((e) => e.pinned)
  }
  if (appToken) {
    list = list.filter((e) => (e.sourceApp ?? '').toLowerCase().includes(appToken))
  }

  const remainder = textTokens.join(' ').trim()
  if (!remainder) return list

  const regexMatch = remainder.match(/^\/(.+)\/([gimsuy]*)$/)
  if (regexMatch) {
    try {
      const re = new RegExp(regexMatch[1], regexMatch[2].replace(/[gy]/g, '') || 'i')
      return list.filter((e) => re.test(e.text) || re.test(e.sourceApp ?? ''))
    } catch {
      // 正则语法不完整时退回子串搜索
    }
  }

  const lower = remainder.toLowerCase()
  const isAsciiLetters = /^[a-z]+$/.test(lower)
  return list.filter((e) => {
    if (e.text.toLowerCase().includes(lower) || (e.sourceApp ?? '').toLowerCase().includes(lower)) {
      return true
    }
    if (isAsciiLetters) {
      const sample = e.text.slice(0, 200)
      return getPinyinInitials(sample).includes(lower) || getPinyinFull(sample).includes(lower)
    }
    return false
  })
}

/**
 * 向后兼容的别名（旧代码可能引用 useSearch）
 */
export const useSearch = searchPrompts

/**
 * HTML 特殊字符转义，防止 XSS
 */
function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

/**
 * 高亮匹配文本
 */
export function highlightMatches(text: string, matches?: { indices: Array<[number, number]> }[]): string {
  if (!matches || matches.length === 0) {
    return escapeHtml(text)
  }

  // 先转义原始文本
  const escaped = escapeHtml(text)
  let result = escaped
  const positions: Array<[number, number]> = []

  matches.forEach((m) => {
    m.indices.forEach(([start, end]) => {
      positions.push([start, end])
    })
  })

  // 按位置排序
  positions.sort((a, b) => a[0] - b[0])

  // 合并重叠区域
  const merged: Array<[number, number]> = []
  for (const [start, end] of positions) {
    if (merged.length === 0 || merged[merged.length - 1][1] < start) {
      merged.push([start, end])
    } else {
      merged[merged.length - 1][1] = Math.max(merged[merged.length - 1][1], end)
    }
  }

  // 构建高亮文本（在转义后的文本上操作）
  let offset = 0
  for (const [start, end] of merged) {
    // 转义后字符数可能变化，需要映射原始索引到转义后索引
    const beforeEscaped = escapeHtml(text.slice(0, start))
    const matchEscaped = escapeHtml(text.slice(start, end + 1))

    const beforeLength = beforeEscaped.length
    const matchLength = matchEscaped.length

    const before = result.slice(0, beforeLength + offset)
    const match = result.slice(beforeLength + offset, beforeLength + offset + matchLength)
    const after = result.slice(beforeLength + offset + matchLength)

    result = `${before}<span class="highlight-match">${match}</span>${after}`
    offset += '<span class="highlight-match">'.length + '</span>'.length
  }

  return result
}

/**
 * 截断文本
 */
export function truncate(text: string, maxLength: number): string {
  if (text.length <= maxLength) {
    return text
  }
  return text.slice(0, maxLength) + '...'
}
