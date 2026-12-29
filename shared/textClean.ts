/**
 * 面向普通用户的纯本地确定性文本净化工具（桌面端 + 浏览器扩展端共用）
 * 严格独立于 AI 快捷优化与翻译，零 Token 消耗、毫秒级离线执行。
 */

/**
 * 去除常见 Markdown 语法标记，还原适合粘贴到微信、Word、WPS、飞书、邮件的干净纯文本。
 * 注意保护数学乘号（`a * b`）与常见下划线标识符（`user_name`）。
 */
export function stripMarkdown(input: string): string {
  const normalized = input.replace(/\r\n/g, '\n')
  const lines = normalized.split('\n')
  const outputLines: string[] = []
  let inCodeBlock = false

  for (const rawLine of lines) {
    // 1. 代码块围栏：移除 ```lang / ``` 标记行，保留代码正文
    if (/^\s*```[\w-]*\s*$/.test(rawLine)) {
      inCodeBlock = !inCodeBlock
      continue
    }
    if (inCodeBlock) {
      outputLines.push(rawLine.replace(/[ \t]+$/g, ''))
      continue
    }

    // 2. 水平分割线
    if (/^\s*([-*_])\s*\1\s*\1[\s\-*_]*$/.test(rawLine)) {
      outputLines.push('')
      continue
    }

    // 3. Markdown 表格分隔行（|---|---|）直接跳过
    if (/^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)+\|?\s*$/.test(rawLine)) {
      continue
    }

    let line = rawLine

    // 4. Markdown 表格数据行：去掉外框竖线，单元格以制表符清晰分隔
    if (/^\s*\|.*\|\s*$/.test(line) && line.includes('|')) {
      const inner = line.trim().replace(/^\|/, '').replace(/\|$/, '')
      const cells = inner.split('|').map((cell) => stripInlineMarkdown(cell.trim()))
      outputLines.push(cells.join('\t'))
      continue
    }

    // 5. 标题井号（# ~ ######）
    line = line.replace(/^(\s*)#{1,6}\s+/, '$1')

    // 6. 引用符号（> ）
    line = line.replace(/^(\s*)(?:>\s?)+/, '$1')

    // 7. 无序列表符号（- / * / +）转为清爽的圆点
    line = line.replace(/^(\s*)[-*+]\s+/, '$1• ')

    // 8. 行内 Markdown 标记
    line = stripInlineMarkdown(line)

    outputLines.push(line.replace(/[ \t]+$/g, ''))
  }

  return outputLines.join('\n').replace(/\n{3,}/g, '\n\n').trim()
}

function stripInlineMarkdown(text: string): string {
  return (
    text
      // 图片：![描述](url) -> 描述（无描述则移除）
      .replace(/!\[([^\]]*)\]\([^)]+\)/g, '$1')
      // 链接：[文字](url) -> 文字
      .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
      // 行内代码：`code` -> code
      .replace(/(`{1,3})([^`\n]+)\1/g, '$2')
      // 粗体：**text** / __text__
      .replace(/\*\*([^\n*]+?)\*\*/g, '$1')
      .replace(/(^|[^\w])__([^\n_]+?)__(?=[^\w]|$)/g, '$1$2')
      // 斜体：*text*（不误伤两侧带空格的乘号 a * b）
      .replace(/(^|[^*\w])\*([^\s*](?:[^\n*]*?[^\s*])?)\*(?=[^*\w]|$)/g, '$1$2')
      // 斜体：_text_（不误伤 user_name 等标识符）
      .replace(/(^|[^\w_])_([^\s_](?:[^\n_]*?[^\s_])?)_(?=[^\w_]|$)/g, '$1$2')
      // 删除线：~~text~~
      .replace(/~~([^\n~]+?)~~/g, '$1')
  )
}

/**
 * 去除 PDF / 网页复制产生的硬换行，同时保留空行分段与列表/标题结构。
 * 英文行尾连字符断词合并（exam-\nple -> example），中文硬换行无缝拼接。
 */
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

      const looksStructured = lines.every((l) => /^([-*+•]|\d+[.)]|#{1,6}\s|>)/.test(l))
      if (looksStructured) return lines.join('\n')

      let out = lines[0]
      for (let i = 1; i < lines.length; i++) {
        const prev = out
        const cur = lines[i]
        if (/[A-Za-z]-$/.test(prev) && /^[A-Za-z]/.test(cur)) {
          out = prev.slice(0, -1) + cur
        } else if (/[\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]$/.test(prev) && /^[\u4e00-\u9fff]/.test(cur)) {
          out = prev + cur
        } else {
          out = `${prev} ${cur}`
        }
      }
      return out
    })
    .join('\n\n')
    .trim()
}
