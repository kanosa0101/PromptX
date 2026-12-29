import Fuse from 'fuse.js'
import { pinyin } from 'pinyin-pro'
import type { ClipboardEntry, Prompt, SearchResult, Space } from './types'

/**
 * 搜索与高亮（桌面端 + 浏览器扩展端共用）
 * 面向普通用户精简：保留最直觉的关键词模糊搜索、拼音全拼/首字母匹配与空间过滤，
 * 移除复杂极客检索语法（tag:/space:/pin:/has:var/app://regex/）。
 */

export interface SearchOptions {
  /** 保留可选参数位以兼容调用方签名 */
  spaces?: Space[]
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
 * 搜索提示词（支持关键词模糊搜索、拼音首字母/全拼、空间过滤）
 */
export function searchPrompts(
  prompts: Prompt[],
  query: string,
  spaceId?: string,
  _options?: SearchOptions,
): SearchResult[] {
  const baseList = spaceId ? prompts.filter((p) => p.spaceId === spaceId) : prompts
  const trimmed = query.trim()

  if (!trimmed) {
    return baseList.map((p) => ({ ...p }))
  }

  const queryLower = trimmed.toLowerCase()
  const isPinyinQuery = /^[a-zA-Z]+$/.test(queryLower)
  if (isPinyinQuery) {
    return baseList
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

  const fuse = getFuseInstance(prompts, spaceId)
  const results = fuse.search(trimmed)

  return results.map((r) => ({
    ...r.item,
    matches: r.matches?.map((m) => ({
      key: m.key || '',
      indices: m.indices as Array<[number, number]>,
    })),
  }))
}

/** 搜索轻量剪贴板历史条目（关键词 + 拼音首字母/全拼，置顶优先） */
export function searchClipboardEntries(
  entries: ClipboardEntry[],
  query: string,
): ClipboardEntry[] {
  const list = [...entries].sort((a, b) => {
    const pinDiff = (b.pinned ? 1 : 0) - (a.pinned ? 1 : 0)
    if (pinDiff !== 0) return pinDiff
    return b.createdAt.localeCompare(a.createdAt)
  })

  const trimmed = query.trim()
  if (!trimmed) return list

  const lower = trimmed.toLowerCase()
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

export const useSearch = searchPrompts

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

/**
 * 高亮匹配文本（先转义 HTML，防 XSS）
 */
export function highlightMatches(text: string, matches?: { indices: Array<[number, number]> }[]): string {
  if (!matches || matches.length === 0) {
    return escapeHtml(text)
  }

  const escaped = escapeHtml(text)
  let result = escaped
  const positions: Array<[number, number]> = []

  matches.forEach((m) => {
    m.indices.forEach(([start, end]) => {
      positions.push([start, end])
    })
  })

  positions.sort((a, b) => a[0] - b[0])

  const merged: Array<[number, number]> = []
  for (const [start, end] of positions) {
    if (merged.length === 0 || merged[merged.length - 1][1] < start) {
      merged.push([start, end])
    } else {
      merged[merged.length - 1][1] = Math.max(merged[merged.length - 1][1], end)
    }
  }

  let offset = 0
  for (const [start, end] of merged) {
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

export function truncate(text: string, maxLength: number): string {
  if (text.length <= maxLength) {
    return text
  }
  return text.slice(0, maxLength) + '...'
}
