/**
 * promptStore 的 Tauri invoke 路径测试（mock @tauri-apps/api/core）
 * 覆盖：加载/CRUD/输出/导入导出与后端命令的契约
 */
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}))

import { invoke } from '@tauri-apps/api/core'
import { usePromptStore } from '../promptStore'
import { useUiStore } from '../uiStore'
import type { AppData, ImportResult, Prompt, Space } from '@/types'

// vi.mocked 对泛型 invoke 的可选参数推断不完整，这里显式声明签名
type InvokeFn = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>
type InvokeMock = ReturnType<typeof vi.fn<InvokeFn>> & { mock: { calls: Array<[string, Record<string, unknown>?]> } }
const mockedInvoke = invoke as unknown as InvokeMock

const SPACE: Space = {
  id: 'space_default',
  name: '默认',
  icon: '📁',
  color: '#3B82F6',
  order: 0,
  createdAt: '2024-01-01T00:00:00.000Z',
  updatedAt: '2024-01-01T00:00:00.000Z',
}

const PROMPT: Prompt = {
  id: 'p1',
  title: '解释代码',
  content: '请解释：{{clipboard}}',
  tags: [],
  spaceId: 'space_default',
  variables: [],
  usageCount: 0,
  lastUsedAt: null,
  createdAt: '2024-06-01T00:00:00.000Z',
  updatedAt: '2024-06-01T00:00:00.000Z',
}

const APP_DATA: AppData = {
  version: '1.0.0',
  settings: {} as AppData['settings'],
  spaces: [SPACE],
  prompts: [PROMPT],
}

function getStore() {
  setActivePinia(createPinia())
  return { store: usePromptStore(), ui: useUiStore() }
}

beforeEach(() => {
  mockedInvoke.mockReset()
})

describe('loadPrompts', () => {
  it('成功时填充 spaces/prompts 并调用 get_app_data', async () => {
    const { store } = getStore()
    mockedInvoke.mockResolvedValue(APP_DATA)

    await store.loadPrompts()

    expect(mockedInvoke).toHaveBeenCalledWith('get_app_data')
    expect(store.spaces).toEqual([SPACE])
    expect(store.prompts).toEqual([PROMPT])
    expect(store.isLoading).toBe(false)
  })

  it('失败时保持空列表并发出系统通知（绝不注入演示数据冒充用户数据）', async () => {
    const { store, ui } = getStore()
    mockedInvoke.mockRejectedValue(new Error('disk error'))

    await store.loadPrompts()

    expect(store.spaces).toEqual([])
    expect(store.prompts).toEqual([])
    expect(store.isLoading).toBe(false)
    // 通知文案经 i18n 翻译，断言不依赖运行环境语言
    expect(['数据加载失败', 'Failed to load data'].some((m) => ui.systemNotice?.includes(m))).toBe(true)
    expect(ui.systemNotice).toContain('disk error')
  })
})

describe('createPrompt / updatePrompt / deletePrompt', () => {
  it('createPrompt 传 PromptInput 并把返回值放入列表', async () => {
    const { store } = getStore()
    const created = { ...PROMPT, id: 'p2', title: '新建' }
    mockedInvoke.mockResolvedValue(created)

    const result = await store.createPrompt({
      title: '新建',
      content: '内容',
      tags: ['a'],
      spaceId: 'space_default',
    })

    expect(mockedInvoke).toHaveBeenCalledWith('create_prompt', {
      prompt: { title: '新建', content: '内容', tags: ['a'], spaceId: 'space_default' },
    })
    expect(result).toEqual(created)
    expect(store.prompts).toContainEqual(created)
  })

  it('updatePrompt 用返回值替换本地条目', async () => {
    const { store } = getStore()
    store.prompts = [PROMPT]
    const updated = { ...PROMPT, title: '新标题' }
    mockedInvoke.mockResolvedValue(updated)

    await store.updatePrompt('p1', { title: '新标题' })

    expect(mockedInvoke).toHaveBeenCalledWith('update_prompt', {
      id: 'p1',
      updates: { title: '新标题' },
    })
    expect(store.prompts[0].title).toBe('新标题')
  })

  it('deletePrompt 调用后端并从列表移除', async () => {
    const { store } = getStore()
    store.prompts = [PROMPT, { ...PROMPT, id: 'p9' }]
    mockedInvoke.mockResolvedValue(undefined)

    await store.deletePrompt('p1')

    expect(mockedInvoke).toHaveBeenCalledWith('delete_prompt', { id: 'p1' })
    expect(store.prompts.map((p) => p.id)).toEqual(['p9'])
  })
})

describe('输出链路', () => {
  it('outputPrompt 用唤醒剪贴板替换变量后调用 paste_and_restore', async () => {
    const { store } = getStore()
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'get_wakeup_clipboard') return '选中的代码'
      return undefined
    })

    await store.outputPrompt(PROMPT)

    expect(mockedInvoke).toHaveBeenCalledWith('paste_and_restore', {
      text: '请解释：选中的代码',
    })
    expect(mockedInvoke).toHaveBeenCalledWith('update_prompt_usage', { id: 'p1' })
  })

  it('get_wakeup_clipboard 失败时按空串处理仍继续输出', async () => {
    const { store } = getStore()
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'get_wakeup_clipboard') throw new Error('boom')
      return undefined
    })

    await store.outputPrompt(PROMPT)

    expect(mockedInvoke).toHaveBeenCalledWith('paste_and_restore', {
      text: '请解释：',
    })
  })

  it('含自定义变量时 selectAndOutput 打开变量表单而不直接输出', async () => {
    const { store, ui } = getStore()
    const withCustom = { ...PROMPT, content: '翻译为{{目标语言}}：{{clipboard}}' }

    await store.selectAndOutput(withCustom)

    expect(ui.showVariableForm).toBe(true)
    expect(ui.currentPrompt?.id).toBe('p1')
    expect(
      mockedInvoke.mock.calls.filter(([cmd]) => cmd === 'paste_and_restore')
    ).toHaveLength(0)
  })

  it('outputWithVariables 合并自定义值并关闭表单', async () => {
    const { store, ui } = getStore()
    ui.openVariableForm({ ...PROMPT, content: '翻译为{{目标语言}}' })
    mockedInvoke.mockResolvedValue(undefined)

    await store.outputWithVariables({ 目标语言: '英语' })

    expect(mockedInvoke).toHaveBeenCalledWith('paste_and_restore', {
      text: '翻译为英语',
    })
    expect(ui.showVariableForm).toBe(false)
  })

  it('plainOnly 与 copyOnly 输出分别调用纯文本粘贴与仅复制命令', async () => {
    const { store } = getStore()
    mockedInvoke.mockResolvedValue(undefined)

    await store.outputPrompt({ ...PROMPT, content: '纯文本输出' }, {}, { plainOnly: true })
    expect(mockedInvoke).toHaveBeenCalledWith('paste_and_restore', {
      text: '纯文本输出',
      plainOnly: true,
    })

    await store.outputPrompt({ ...PROMPT, content: '仅复制内容' }, {}, { copyOnly: true })
    expect(mockedInvoke).toHaveBeenCalledWith('copy_text_only', {
      text: '仅复制内容',
      hideAfter: true,
    })
  })
})

describe('导入导出', () => {
  it('exportData 返回 get_app_data 结果', async () => {
    const { store } = getStore()
    mockedInvoke.mockResolvedValue(APP_DATA)

    const data = await store.exportData()

    expect(data).toEqual(APP_DATA)
  })

  it('importData 传导入数据与 merge 标志，完成后重载列表', async () => {
    const { store } = getStore()
    const result: ImportResult = {
      importedPrompts: 2,
      importedSpaces: 1,
      skipped: 0,
      conflicts: [],
    }
    const commands: string[] = []
    mockedInvoke.mockImplementation(async (cmd: string) => {
      commands.push(cmd)
      if (cmd === 'import_data') return result
      if (cmd === 'get_app_data') return APP_DATA
      return undefined
    })

    const imported = await store.importData(APP_DATA, true)

    expect(imported).toEqual(result)
    expect(mockedInvoke).toHaveBeenCalledWith('import_data', {
      importData: APP_DATA,
      merge: true,
    })
    expect(commands).toEqual(['import_data', 'get_app_data'])
    expect(store.prompts).toEqual([PROMPT])
  })
})

describe('reorderSpaces', () => {
  it('按给定 ID 顺序调用 reorder_spaces（spaceIds 参数名契约）并用返回值更新 spaces', async () => {
    const { store } = getStore()
    const reordered: Space[] = [
      { ...SPACE, id: 'space_work', name: '工作', order: 0 },
      { ...SPACE, order: 1 },
    ]
    mockedInvoke.mockResolvedValue(reordered)

    await store.reorderSpaces(['space_work', 'space_default'])

    expect(mockedInvoke).toHaveBeenCalledWith('reorder_spaces', {
      spaceIds: ['space_work', 'space_default'],
    })
    expect(store.spaces).toEqual(reordered)
  })
})

describe('loadPrompts 空间排序', () => {
  it('加载后 spaces 按 order 字段排序（与拖拽排序持久化的顺序一致）', async () => {
    const { store } = getStore()
    const s2 = { ...SPACE, id: 'a', order: 2 }
    const s0 = { ...SPACE, id: 'b', order: 0 }
    const s1 = { ...SPACE, id: 'c', order: 1 }
    mockedInvoke.mockResolvedValue({ ...APP_DATA, spaces: [s2, s0, s1] })

    await store.loadPrompts()

    expect(store.spaces.map((s) => s.id)).toEqual(['b', 'c', 'a'])
  })
})
