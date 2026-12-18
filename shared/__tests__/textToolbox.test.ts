/**
 * shared/textToolbox.ts 单元测试：14 种纯本地确定性文本工具转换
 */
import { describe, it, expect } from 'vitest'
import {
  applyTextTransform,
  removePdfLineBreaks,
  cleanTrackingUrls,
  stripMarkdown,
  TEXT_TRANSFORM_ACTIONS,
} from '../textToolbox'

describe('textToolbox', () => {
  it('注册了 14 种本地文本转换工具', () => {
    expect(TEXT_TRANSFORM_ACTIONS).toHaveLength(14)
  })

  it('去除 PDF 换行：修复英文连字符断行与中文软换行，保留空行分段', () => {
    const input = '这是一段被\nPDF 截断的\n中文句子。\n\nThis is a hyphen-\nated line\nwrap.'
    const out = removePdfLineBreaks(input)
    expect(out).toContain('这是一段被 PDF 截断的中文句子。')
    expect(out).toContain('This is a hyphenated line wrap.')
  })

  it('中文纯字间换行无缝合并', () => {
    expect(removePdfLineBreaks('第一行\n第二行')).toBe('第一行第二行')
  })

  it('去除 Markdown 标记', () => {
    const out = stripMarkdown('## 标题\n\n使用 **加粗** 与 `code` 以及 [链接](https://a.com)')
    expect(out).toBe('标题\n\n使用 加粗 与 code 以及 链接')
  })

  it('清理 URL 跟踪参数并保留有效参数', () => {
    const out = cleanTrackingUrls(
      '查看 https://example.com/post?id=42&utm_source=x&fbclid=abc123&spm=9.1！',
    )
    expect(out).toBe('查看 https://example.com/post?id=42！')
  })

  it('JSON 格式化与压缩及报错处理', () => {
    const formatted = applyTextTransform('{"a":1,"b":[2,3]}', 'format_json')
    expect(formatted.error).toBeUndefined()
    expect(formatted.text).toBe('{\n  "a": 1,\n  "b": [\n    2,\n    3\n  ]\n}')

    const minified = applyTextTransform(formatted.text, 'minify_json')
    expect(minified.text).toBe('{"a":1,"b":[2,3]}')

    const invalid = applyTextTransform('{bad json', 'format_json')
    expect(invalid.error).toBeTruthy()
    expect(invalid.changed).toBe(false)
  })

  it('命名风格转换：snake / camel / pascal / kebab', () => {
    expect(applyTextTransform('userProfileId', 'snake_case').text).toBe('user_profile_id')
    expect(applyTextTransform('user_profile_id', 'camel_case').text).toBe('userProfileId')
    expect(applyTextTransform('user-profile-id', 'pascal_case').text).toBe('UserProfileId')
    expect(applyTextTransform('UserProfileId', 'kebab_case').text).toBe('user-profile-id')
  })

  it('按行去重与排序', () => {
    expect(applyTextTransform('b\na\nb\nc', 'dedupe_lines').text).toBe('b\na\nc')
    expect(applyTextTransform('c\na\nb', 'sort_lines').text).toBe('a\nb\nc')
  })
})
