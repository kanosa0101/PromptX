/**
 * shared/privacyScrubber.ts 单元测试：敏感信息脱敏与精确还原
 */
import { describe, it, expect } from 'vitest'
import { scrubSensitiveText, restoreSensitiveText } from '../privacyScrubber'

describe('privacyScrubber', () => {
  it('可逆掩码 API Key、JWT、内网 IP、邮箱、手机号和数据库连接串', () => {
    const raw = [
      'key=sk-proj-abc1234567890abcdefg',
      'gh=ghp_1234567890abcdefghij1234',
      'auth=Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.sig123456',
      'db=postgres://admin:secretPass123@10.0.12.8:5432/prod',
      'host=192.168.1.105',
      'mail=dev.team@company.io',
      'tel=13800138000',
    ].join('\n')

    const { scrubbedText, replacements } = scrubSensitiveText(raw)
    expect(replacements.length).toBeGreaterThanOrEqual(6)
    expect(scrubbedText).not.toContain('sk-proj-abc1234567890abcdefg')
    expect(scrubbedText).not.toContain('secretPass123')
    expect(scrubbedText).not.toContain('192.168.1.105')
    expect(scrubbedText).not.toContain('dev.team@company.io')
    expect(scrubbedText).not.toContain('13800138000')
    expect(scrubbedText).not.toContain('eyJhbGciOiJIUzI1NiJ9')

    const restored = restoreSensitiveText(`优化版：\n${scrubbedText}`, replacements)
    expect(restored).toBe(`优化版：\n${raw}`)
  })

  it('重复敏感值复用同一个占位符', () => {
    const raw = 'first sk-abcdef12345678901234 and second sk-abcdef12345678901234'
    const { scrubbedText, replacements } = scrubSensitiveText(raw)
    expect(replacements).toHaveLength(1)
    expect(scrubbedText).toBe('first [PX_KEY_1] and second [PX_KEY_1]')
    expect(restoreSensitiveText(scrubbedText, replacements)).toBe(raw)
  })
})
