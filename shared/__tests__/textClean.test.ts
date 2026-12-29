/**
 * shared/textClean.ts 单元测试：去除 Markdown 与去除 PDF 硬换行
 */
import { describe, it, expect } from 'vitest'
import { stripMarkdown, removePdfLineBreaks } from '../textClean'

describe('stripMarkdown', () => {
  it('移除标题、粗斜体、删除线、引用、分割线与链接/图片', () => {
    const input = [
      '# 一级标题',
      '## 二级标题',
      '',
      '这是一段 **加粗**、*斜体*、__强调__、_轻斜_、~~删除~~ 的文字。',
      '> 引用内容',
      '---',
      '查看 [官网](https://example.com) 与 ![示例图](https://example.com/a.png)。',
    ].join('\n')

    const out = stripMarkdown(input)
    expect(out).not.toContain('# ')
    expect(out).not.toContain('**')
    expect(out).not.toContain('~~')
    expect(out).not.toContain('---')
    expect(out).not.toContain('https://example.com')
    expect(out).toContain('一级标题')
    expect(out).toContain('加粗')
    expect(out).toContain('斜体')
    expect(out).toContain('强调')
    expect(out).toContain('轻斜')
    expect(out).toContain('删除')
    expect(out).toContain('引用内容')
    expect(out).toContain('查看 官网 与 示例图。')
  })

  it('保留数学乘号与 snake_case 标识符不被误删', () => {
    const input = '计算 a * b * c，变量 user_name 和 first_name_value 保持原样。'
    expect(stripMarkdown(input)).toBe('计算 a * b * c，变量 user_name 和 first_name_value 保持原样。')
  })

  it('移除代码块围栏与行内反引号但保留代码正文', () => {
    const input = '运行 `npm test`：\n```ts\nconst total = a * b\n```'
    const out = stripMarkdown(input)
    expect(out).toBe('运行 npm test：\nconst total = a * b')
  })

  it('清理 Markdown 表格并移除对齐分隔行', () => {
    const input = [
      '| 名称 | 说明 |',
      '| --- | :---: |',
      '| **A** | `ok` |',
      '| B | [详情](https://example.com) |',
    ].join('\n')
    expect(stripMarkdown(input)).toBe('名称\t说明\nA\tok\nB\t详情')
  })

  it('无序列表转为圆点符号并保留缩进与压缩空行', () => {
    const input = '- 第一项\n  * 子项\n\n\n\n+ 最后一项'
    expect(stripMarkdown(input)).toBe('• 第一项\n  • 子项\n\n• 最后一项')
  })
})

describe('removePdfLineBreaks', () => {
  it('合并中文硬换行与英文连字符断词，保留段落分隔', () => {
    const input = '这是一段被强制\n换行的中文。\n\nThis is an exam-\nple line.\n\n- 列表1\n- 列表2'
    expect(removePdfLineBreaks(input)).toBe(
      '这是一段被强制换行的中文。\n\nThis is an example line.\n\n- 列表1\n- 列表2',
    )
  })
})
