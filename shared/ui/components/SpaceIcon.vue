<script setup lang="ts">
/**
 * 空间图标映射组件（双端共用）
 * 数据层（data.json / chrome.storage）继续保持历史 emoji 标识兼容，
 * 渲染层统一映射为 crisp 矢量图标，确保视觉风格一致。
 */
import { computed } from 'vue'
import AppIcon, { type AppIconName } from './AppIcon.vue'

const props = withDefaults(
  defineProps<{
    icon?: string
    size?: number
  }>(),
  {
    icon: '📁',
    size: 14,
  },
)

const SPACE_ICON_MAP: Record<string, AppIconName> = {
  '📁': 'folder',
  '💼': 'briefcase',
  '🏠': 'home',
  '🎨': 'palette',
  '📚': 'book-open',
  '💡': 'lightbulb',
  '🔧': 'wrench',
  '⭐': 'star',
  '🎯': 'target',
  '📝': 'file-text',
  '🚀': 'rocket',
  '✨': 'sparkles',
  folder: 'folder',
  briefcase: 'briefcase',
  home: 'home',
  palette: 'palette',
  'book-open': 'book-open',
  lightbulb: 'lightbulb',
  wrench: 'wrench',
  star: 'star',
  target: 'target',
  'file-text': 'file-text',
  rocket: 'rocket',
  sparkles: 'sparkles',
}

const resolvedIcon = computed<AppIconName>(() => SPACE_ICON_MAP[props.icon] || 'folder')
</script>

<template>
  <AppIcon
    :name="resolvedIcon"
    :size="size"
  />
</template>
