/**
 * shared/search.ts 单元测试：搜索（模糊/拼音/空间过滤）与高亮转义
 * highlightMatches 的 HTML 转义是 v-html 的 XSS 防线，必须覆盖
 */
import { describe, it, expect } from 'vitest'
import {
  searchPrompts,
  highlightMatches,
  truncate,
  sortPromptsForDisplay,
  searchClipboardEntries,
} from '../search'
import type { ClipboardEntry, Prompt, Space } from '../types'

function makePrompt(overrides: Partial<Prompt>): Prompt {
  return {
    id: 'p1',
    title: '代码解释',
    content: '请解释以下代码',
    tags: [],
    spaceId: 'space_default',
    variables: [],
    usageCount: 0,
    lastUsedAt: null,
    createdAt: '2024-01-01T00:00:00.000Z',
    updatedAt: '2024-01-01T00:00:00.000Z',
    ...overrides,
  }
}

describe('searchPrompts', () => {
  const prompts = [
    makePrompt({ id: 'a', title: '代码解释', content: '请解释以下代码' }),
    makePrompt({ id: 'b', title: '翻译助手', content: '翻译成英文', tags: ['翻译'] }),
    makePrompt({ id: 'c', title: '代码重构', content: '重构', spaceId: 'space_work' }),
  ]

  it('无查询词时返回空间内全部条目（拷贝，不携带 matches）', () => {
    const results = searchPrompts(prompts, '', 'space_default')
    expect(results.map((r) => r.id)).toEqual(['a', 'b'])
    expect(results[0]).not.toBe(prompts[0])
  })

  it('按空间过滤', () => {
    const results = searchPrompts(prompts, '代码', 'space_work')
    expect(results.map((r) => r.id)).toEqual(['c'])
  })

  it('中文模糊搜索命中并返回匹配区间', () => {
    const results = searchPrompts(prompts, '代码', 'space_default')
    expect(results.map((r) => r.id)).toContain('a')
    const hit = results.find((r) => r.id === 'a')
    expect(hit?.matches?.length).toBeGreaterThan(0)
    expect(hit?.matches?.[0].indices.length).toBeGreaterThan(0)
  })

  it('拼音首字母搜索命中（dmjs → 代码解释）', () => {
    const results = searchPrompts(prompts, 'dmjs', 'space_default')
    expect(results.map((r) => r.id)).toContain('a')
  })

  it('全拼搜索命中（fanyi → 翻译助手）', () => {
    const results = searchPrompts(prompts, 'fanyi', 'space_default')
    expect(results.map((r) => r.id)).toContain('b')
  })

  it('拼音搜索也匹配标签', () => {
    const results = searchPrompts(prompts, 'fanyi', 'space_default')
    expect(results.map((r) => r.id)).toContain('b')
  })

  it('无命中返回空数组', () => {
    expect(searchPrompts(prompts, '不存在的关键词xyz', 'space_default')).toEqual([])
  })
})

describe('highlightMatches', () => {
  it('无匹配时返回转义后的纯文本', () => {
    expect(highlightMatches('普通文本')).toBe('普通文本')
  })

  it('转义 HTML 特殊字符（XSS 防线）', () => {
    const output = highlightMatches('<script>alert("x")</script>')
    expect(output).not.toContain('<script>')
    expect(output).toBe('&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;')
  })

  it('在转义后的文本中插入高亮 span', () => {
    const output = highlightMatches('代码解释', [
      { indices: [[0, 1]] },
    ])
    expect(output).toBe('<span class="highlight-match">代码</span>解释')
  })

  it('对含特殊字符的文本正确高亮（索引按原文映射）', () => {
    // 原文 "a<b & c"，匹配 [1,1]（字符 <，转义后仍映射到正确位置）
    const output = highlightMatches('a<b & c', [{ indices: [[1, 1]] }])
    expect(output).toBe('a<span class="highlight-match">&lt;</span>b &amp; c')
  })

  it('合并重叠的匹配区间', () => {
    const output = highlightMatches('abcd', [
      { indices: [[0, 1]] },
      { indices: [[1, 2]] },
    ])
    expect(output).toBe('<span class="highlight-match">abc</span>d')
  })
})

describe('truncate', () => {
  it('短文本原样返回', () => {
    expect(truncate('abc', 10)).toBe('abc')
  })

  it('超长文本截断并追加省略号', () => {
    expect(truncate('abcdef', 3)).toBe('abc...')
  })
})

describe('五维检索与剪贴板历史搜索', () => {
  const spaces: Space[] = [
    {
      id: 'space_default',
      name: '默认',
      icon: '📁',
      color: '#3B82F6',
      order: 0,
      createdAt: '2026-01-01T00:00:00.000Z',
      updatedAt: '2026-01-01T00:00:00.000Z',
    },
    {
      id: 'space_work',
      name: '工作',
      icon: '💼',
      color: '#10B981',
      order: 1,
      createdAt: '2026-01-01T00:00:00.000Z',
      updatedAt: '2026-01-01T00:00:00.000Z',
    },
  ]

  const prompts = [
    makePrompt({
      id: 'p1',
      title: 'TS 报错排查',
      content: '查看 Error TS2345 堆栈',
      tags: ['dev', 'ts'],
      favorite: true,
      spaceId: 'space_work',
    }),
    makePrompt({
      id: 'p2',
      title: '英文润色',
      content: '翻译成 {{lang}}',
      tags: ['writing'],
      pinned: true,
      variables: [{ name: 'lang', type: 'custom' }],
      spaceId: 'space_default',
    }),
  ]

  it('支持 tag:/space:/fav:/pin:/has:var 与 /regex/ 检索', () => {
    expect(searchPrompts(prompts, 'tag:ts', undefined, { spaces }).map((p) => p.id)).toEqual(['p1'])
    expect(searchPrompts(prompts, 'space:工作', 'space_default', { spaces }).map((p) => p.id)).toEqual(['p1'])
    expect(searchPrompts(prompts, 'is:fav').map((p) => p.id)).toEqual(['p1'])
    expect(searchPrompts(prompts, 'pin:true').map((p) => p.id)).toEqual(['p2'])
    expect(searchPrompts(prompts, 'has:var').map((p) => p.id)).toEqual(['p2'])

    const regexHits = searchPrompts(prompts, '/TS\\d+/')
    expect(regexHits.map((p) => p.id)).toEqual(['p1'])
    expect(regexHits[0].matches?.[0].key).toBe('content')
  })

  it('置顶项排在收藏项前面', () => {
    const sorted = sortPromptsForDisplay(prompts)
    expect(sorted.map((p) => p.id)).toEqual(['p2', 'p1'])
  })

  it('剪贴板历史支持 app: 前缀、拼音与正则搜索', () => {
    const clips: ClipboardEntry[] = [
      {
        id: 'c1',
        text: 'docker compose up -d',
        sourceApp: 'WindowsTerminal.exe',
        createdAt: '2026-12-01T10:00:00.000Z',
        updatedAt: '2026-12-01T10:00:00.000Z',
      },
      {
        id: 'c2',
        text: '数据库连接异常错误',
        sourceApp: 'Code.exe',
        pinned: true,
        createdAt: '2026-12-01T09:00:00.000Z',
        updatedAt: '2026-12-01T09:00:00.000Z',
      },
    ]

    expect(searchClipboardEntries(clips, 'app:terminal').map((c) => c.id)).toEqual(['c1'])
    expect(searchClipboardEntries(clips, 'pin:true').map((c) => c.id)).toEqual(['c2'])
    expect(searchClipboardEntries(clips, '/compose\\s+up/').map((c) => c.id)).toEqual(['c1'])
    expect(searchClipboardEntries(clips, 'shujuku').map((c) => c.id)).toEqual(['c2'])
  })
})
