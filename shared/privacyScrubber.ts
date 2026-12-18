/**
 * AI 请求前可逆敏感信息脱敏（桌面端 + 浏览器扩展端共用）
 * 发送到云端模型前自动掩码 API Key / JWT / 数据库带密连接串 / 邮箱 / 私有 IP / 手机号，
 * 模型返回后再按映射表精确还原，避免把真实凭据外泄给第三方接口。
 */

export interface ScrubReplacement {
  placeholder: string
  original: string
}

export interface ScrubResult {
  scrubbedText: string
  replacements: ScrubReplacement[]
}

interface ScrubRule {
  tag: string
  pattern: RegExp
}

const SCRUB_RULES: readonly ScrubRule[] = [
  // Bearer + token（含 JWT 或长密钥）
  {
    tag: 'BEARER',
    pattern: /Bearer\s+[A-Za-z0-9._~+/-]{16,}=*/g,
  },
  // OpenAI / DeepSeek / Anthropic / Stripe 等 sk-* 密钥
  {
    tag: 'KEY',
    pattern: /\bsk-(?:ant-|proj-|live-|test-)?[A-Za-z0-9_-]{16,}\b/g,
  },
  // GitHub Token / Google API Key / AWS Access Key
  {
    tag: 'TOKEN',
    pattern: /\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|AIza[0-9A-Za-z_-]{35}|AKIA[0-9A-Z]{16})\b/g,
  },
  // 独立 JWT（三段式 Base64Url，eyJ 开头）
  {
    tag: 'JWT',
    pattern: /\beyJ[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{6,}\b/g,
  },
  // 带账密的数据库连接串（postgres://user:pass@host 等）
  {
    tag: 'URI',
    pattern: /\b(?:postgres|postgresql|mysql|mongodb|redis|amqp)(?:\+[a-z0-9]+)?:\/*[^\s:@/]+:[^\s@/]+@[^\s"'`<>]+/gi,
  },
  // 邮箱地址
  {
    tag: 'EMAIL',
    pattern: /\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b/g,
  },
  // 内网私有 IPv4（RFC 1918）
  {
    tag: 'IP',
    pattern: /\b(?:10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b/g,
  },
  // 11 位中国大陆手机号
  {
    tag: 'PHONE',
    pattern: /(?<!\d)1[3-9]\d{9}(?!\d)/g,
  },
]

/** 对输入做可逆脱敏，返回替换后的安全文本与还原字典 */
export function scrubSensitiveText(input: string): ScrubResult {
  if (!input) {
    return { scrubbedText: input, replacements: [] }
  }

  let output = input
  const replacements: ScrubReplacement[] = []
  // 若原文同一敏感串多次出现，复用同一个占位符，既缩减 token 又便于模型保持一致
  const seenOriginalToPlaceholder = new Map<string, string>()
  let counter = 0

  for (const rule of SCRUB_RULES) {
    output = output.replace(rule.pattern, (matched) => {
      // 跳过已经变成占位符的片段
      if (matched.startsWith('[PX_') && matched.endsWith(']')) {
        return matched
      }
      const existing = seenOriginalToPlaceholder.get(matched)
      if (existing) {
        return existing
      }
      counter += 1
      const placeholder = `[PX_${rule.tag}_${counter}]`
      seenOriginalToPlaceholder.set(matched, placeholder)
      replacements.push({ placeholder, original: matched })
      return placeholder
    })
  }

  return {
    scrubbedText: output,
    replacements,
  }
}

/** 将模型输出中的脱敏占位符精确还原为原文 */
export function restoreSensitiveText(text: string, replacements: readonly ScrubReplacement[]): string {
  if (!text || replacements.length === 0) {
    return text
  }
  let output = text
  for (const { placeholder, original } of replacements) {
    output = output.split(placeholder).join(original)
  }
  return output
}
