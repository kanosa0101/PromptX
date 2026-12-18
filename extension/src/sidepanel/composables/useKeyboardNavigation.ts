/**
 * 键盘导航 Composable（与 promptStore 状态同步）
 */

import { onMounted, onUnmounted } from 'vue'
import { usePromptStore } from '../stores/promptStore'
import { useUiStore } from '../stores/uiStore'

export function useKeyboardNavigation() {
  const promptStore = usePromptStore()
  const uiStore = useUiStore()

  const handleKeyDown = (e: KeyboardEvent) => {
    // 帮助/模板库面板打开时：Esc 关闭，其余按键不处理
    if (uiStore.showHelp) {
      if (e.key === 'Escape') {
        e.preventDefault()
        uiStore.closeHelp()
      }
      return
    }

    if (uiStore.showTemplateMarket) {
      if (e.key === 'Escape') {
        e.preventDefault()
        uiStore.closeTemplateMarket()
      }
      return
    }

    // 如果在弹窗状态，不处理导航键
    if (
      uiStore.showEditor ||
      uiStore.showVariableForm ||
      uiStore.showSpaceEditor ||
      uiStore.showSettings ||
      uiStore.showHelp ||
      uiStore.showTemplateMarket ||
      uiStore.showConfirmDialog
    ) {
      return
    }

    // Ctrl+\ 切换详情预览区
    if (e.ctrlKey && (e.key === '\\' || e.code === 'Backslash')) {
      e.preventDefault()
      uiStore.setActiveTab('prompts')
      uiStore.togglePreviewPane()
      return
    }

    // Ctrl+N 新建提示词（与空状态提示文案一致）
    if (e.ctrlKey && (e.key === 'n' || e.key === 'N')) {
      e.preventDefault()
      uiStore.openEditor()
      return
    }

    // 仅在提示词列表页启用上下移动/回车输出/置顶快捷键，避免抢占工具箱 textarea 编辑键位
    if (uiStore.activeTab !== 'prompts') {
      return
    }

    // Ctrl+P 置顶/取消置顶当前提示词
    if (e.ctrlKey && !e.shiftKey && !e.altKey && (e.key === 'p' || e.key === 'P')) {
      e.preventDefault()
      const selected = promptStore.selectedPrompt
      if (selected) {
        promptStore.togglePinPrompt(selected)
      }
      return
    }

    switch (e.key) {
      case 'ArrowDown':
        e.preventDefault()
        promptStore.setSelectedIndex(promptStore.selectedIndex + 1)
        break
      case 'ArrowUp':
        e.preventDefault()
        promptStore.setSelectedIndex(promptStore.selectedIndex - 1)
        break
      case 'Enter': {
        e.preventDefault()
        const selected = promptStore.selectedPrompt
        if (selected) {
          promptStore.selectAndOutput(selected, e.ctrlKey ? { copyOnly: true } : undefined)
        }
        break
      }
      case 'Tab':
        e.preventDefault()
        if (e.shiftKey) {
          promptStore.prevSpace()
        } else {
          promptStore.nextSpace()
        }
        break
      case 'Escape':
        e.preventDefault()
        // Side Panel 不能关闭，重置搜索
        promptStore.setSearchQuery('')
        break
    }
  }

  onMounted(() => {
    window.addEventListener('keydown', handleKeyDown)
  })

  onUnmounted(() => {
    window.removeEventListener('keydown', handleKeyDown)
  })

  return {
    handleKeyDown
  }
}
