<script setup lang="ts">
/**
 * 统一矢量图标组件（桌面端 + 浏览器扩展端共用）
 * 离线内联 SVG（1.75px 描边），替代与现代界面风格不协调的系统原生 Emoji。
 */
export type AppIconName =
  | 'search'
  | 'settings'
  | 'help'
  | 'close'
  | 'plus'
  | 'edit'
  | 'trash'
  | 'check'
  | 'check-circle'
  | 'alert-triangle'
  | 'sparkles'
  | 'lightbulb'
  | 'eye'
  | 'eye-off'
  | 'star'
  | 'refresh'
  | 'bar-chart'
  | 'book-open'
  | 'link'
  | 'clipboard'
  | 'chevron-up'
  | 'chevron-down'
  | 'folder'
  | 'briefcase'
  | 'home'
  | 'palette'
  | 'wrench'
  | 'target'
  | 'file-text'
  | 'rocket'
  | 'download'
  | 'upload'
  | 'columns'
  | 'pin'
  | 'shield'
  | 'cloud'
  | 'scan-text'
  | 'layers'
  | 'copy'
  | 'list-checks'
  | 'scissors'
  | 'sliders'
  | 'arrow-right'
  | 'languages'
  | 'camera'
  | 'eraser'

withDefaults(
  defineProps<{
    name: AppIconName
    size?: number
    filled?: boolean
  }>(),
  {
    size: 16,
    filled: false,
  },
)
</script>

<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.8"
    stroke-linecap="round"
    stroke-linejoin="round"
    class="inline-block shrink-0"
    aria-hidden="true"
  >
    <template v-if="name === 'search'">
      <circle
        cx="11"
        cy="11"
        r="7.5"
      />
      <path d="m20 20-3.8-3.8" />
    </template>
    <template v-else-if="name === 'settings'">
      <circle
        cx="12"
        cy="12"
        r="3"
      />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </template>
    <template v-else-if="name === 'help'">
      <circle
        cx="12"
        cy="12"
        r="9.5"
      />
      <path d="M9.3 9.2a2.8 2.8 0 0 1 5.4.9c0 1.9-2.7 2.4-2.7 4" />
      <path d="M12 17.4h.01" />
    </template>
    <template v-else-if="name === 'close'">
      <path d="M18 6 6 18" />
      <path d="m6 6 12 12" />
    </template>
    <template v-else-if="name === 'plus'">
      <path d="M12 5v14" />
      <path d="M5 12h14" />
    </template>
    <template v-else-if="name === 'edit'">
      <path d="M12 20h9" />
      <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z" />
    </template>
    <template v-else-if="name === 'trash'">
      <path d="M3 6h18" />
      <path d="M8 6V4h8v2" />
      <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
      <path d="M10 11v6" />
      <path d="M14 11v6" />
    </template>
    <template v-else-if="name === 'check'">
      <path d="M20 6 9 17l-5-5" />
    </template>
    <template v-else-if="name === 'check-circle'">
      <circle
        cx="12"
        cy="12"
        r="9.5"
      />
      <path d="m8.5 12.2 2.5 2.5 4.8-5" />
    </template>
    <template v-else-if="name === 'alert-triangle'">
      <path d="m10.29 3.86-8 14A2 2 0 0 0 4 20.8h16a2 2 0 0 0 1.71-2.94l-8-14a2 2 0 0 0-3.42 0Z" />
      <path d="M12 9.5v4.2" />
      <path d="M12 17h.01" />
    </template>
    <template v-else-if="name === 'sparkles'">
      <path d="M9.9 15.1 8.5 20l-1.4-4.9L2.2 13.7l4.9-1.4L8.5 7.4l1.4 4.9 4.9 1.4-4.9 1.4Z" />
      <path d="M18.2 7.2 17.5 10l-.7-2.8L14 6.5l2.8-.7.7-2.8.7 2.8 2.8.7-2.8.7Z" />
      <path d="M18.5 18.5 18 20.5l-.5-2-2-.5 2-.5.5-2 .5 2 2 .5-2 .5Z" />
    </template>
    <template v-else-if="name === 'lightbulb'">
      <path d="M9 18h6" />
      <path d="M10 21.5h4" />
      <path d="M15 14.5c.8-.9 1.5-2.2 1.5-4a4.5 4.5 0 1 0-9 0c0 1.8.7 3.1 1.5 4 .5.5.8 1.2.9 2h4.2c.1-.8.4-1.5.9-2Z" />
    </template>
    <template v-else-if="name === 'eye'">
      <path d="M2.2 12s3.5-6.5 9.8-6.5 9.8 6.5 9.8 6.5-3.5 6.5-9.8 6.5S2.2 12 2.2 12Z" />
      <circle
        cx="12"
        cy="12"
        r="2.8"
      />
    </template>
    <template v-else-if="name === 'eye-off'">
      <path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c6.3 0 9.8 8 9.8 8a18.5 18.5 0 0 1-2.16 3.19" />
      <path d="M14.12 14.12a3 3 0 1 1-4.24-4.24" />
      <path d="M6.61 6.61A13.5 13.5 0 0 0 2.2 12s3.5 6.5 9.8 6.5a9.74 9.74 0 0 0 5.39-1.61" />
      <path d="m2 2 20 20" />
    </template>
    <template v-else-if="name === 'star'">
      <polygon
        points="12 2.6 14.9 8.5 21.4 9.4 16.7 14 17.8 20.5 12 17.4 6.2 20.5 7.3 14 2.6 9.4 9.1 8.5 12 2.6"
        :fill="filled ? 'currentColor' : 'none'"
      />
    </template>
    <template v-else-if="name === 'refresh'">
      <path d="M21 12a9 9 0 0 0-15.5-6.3L3 8" />
      <path d="M3 3v5h5" />
      <path d="M3 12a9 9 0 0 0 15.5 6.3L21 16" />
      <path d="M16 16h5v5" />
    </template>
    <template v-else-if="name === 'bar-chart'">
      <path d="M3 3v18h18" />
      <path d="M8 17v-5" />
      <path d="M13 17V8" />
      <path d="M18 17v-8" />
    </template>
    <template v-else-if="name === 'book-open'">
      <path d="M2 4.5A2.5 2.5 0 0 1 4.5 2H11v18H4.5A2.5 2.5 0 0 0 2 22V4.5Z" />
      <path d="M22 4.5A2.5 2.5 0 0 0 19.5 2H13v18h6.5A2.5 2.5 0 0 1 22 22V4.5Z" />
    </template>
    <template v-else-if="name === 'link'">
      <path d="M10 13a5 5 0 0 0 7.54.54l2.5-2.5a5 5 0 0 0-7.07-7.07l-1.43 1.42" />
      <path d="M14 11a5 5 0 0 0-7.54-.54l-2.5 2.5a5 5 0 0 0 7.07 7.07l1.42-1.42" />
    </template>
    <template v-else-if="name === 'clipboard'">
      <rect
        x="8"
        y="2.5"
        width="8"
        height="3.5"
        rx="1"
      />
      <path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2" />
    </template>
    <template v-else-if="name === 'chevron-up'">
      <path d="m18 15-6-6-6 6" />
    </template>
    <template v-else-if="name === 'chevron-down'">
      <path d="m6 9 6 6 6-6" />
    </template>
    <template v-else-if="name === 'folder'">
      <path d="M3 6a2 2 0 0 1 2-2h4.2l2 2.4H19a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6Z" />
    </template>
    <template v-else-if="name === 'briefcase'">
      <rect
        x="2.5"
        y="7"
        width="19"
        height="13"
        rx="2"
      />
      <path d="M8.5 7V5a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v2" />
      <path d="M2.5 12.5h19" />
    </template>
    <template v-else-if="name === 'home'">
      <path d="M3 10.5 12 3l9 7.5" />
      <path d="M5 9.5V20a1 1 0 0 0 1 1h4v-6h4v6h4a1 1 0 0 0 1-1V9.5" />
    </template>
    <template v-else-if="name === 'palette'">
      <path d="M12 3a9 9 0 0 0 0 18c1.2 0 2-.8 2-2 0-.6-.2-1.1-.5-1.5-.3-.4-.4-.9 0-1.3.3-.4.9-.5 1.5-.5h1.5A4.5 4.5 0 0 0 21 11.2C21 6.7 17 3 12 3Z" />
      <circle
        cx="7.5"
        cy="10.5"
        r="1"
        fill="currentColor"
        stroke="none"
      />
      <circle
        cx="11"
        cy="7.5"
        r="1"
        fill="currentColor"
        stroke="none"
      />
      <circle
        cx="15.5"
        cy="9"
        r="1"
        fill="currentColor"
        stroke="none"
      />
    </template>
    <template v-else-if="name === 'wrench'">
      <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76Z" />
    </template>
    <template v-else-if="name === 'target'">
      <circle
        cx="12"
        cy="12"
        r="9"
      />
      <circle
        cx="12"
        cy="12"
        r="5"
      />
      <circle
        cx="12"
        cy="12"
        r="1.5"
        fill="currentColor"
        stroke="none"
      />
    </template>
    <template v-else-if="name === 'file-text'">
      <path d="M14 2.5H6.5A2 2 0 0 0 4.5 4.5v15a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2V8Z" />
      <path d="M14 2.5V8h5.5" />
      <path d="M8.5 13h7" />
      <path d="M8.5 17h4.5" />
    </template>
    <template v-else-if="name === 'rocket'">
      <path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09Z" />
      <path d="m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2Z" />
      <path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 0 5 0" />
      <path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5" />
    </template>
    <template v-else-if="name === 'download'">
      <path d="M12 3v12" />
      <path d="m7 11 5 5 5-5" />
      <path d="M5 20h14" />
    </template>
    <template v-else-if="name === 'upload'">
      <path d="M12 16V4" />
      <path d="m7 9 5-5 5 5" />
      <path d="M5 20h14" />
    </template>
    <template v-else-if="name === 'columns'">
      <rect
        x="3"
        y="4"
        width="18"
        height="16"
        rx="2"
      />
      <path d="M12 4v16" />
    </template>
    <template v-else-if="name === 'pin'">
      <path d="M12 17v5" />
      <path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1Z" />
    </template>
    <template v-else-if="name === 'shield'">
      <path d="M12 2.5 4.5 5.8v5.5c0 4.9 3.2 9.4 7.5 10.7 4.3-1.3 7.5-5.8 7.5-10.7V5.8L12 2.5Z" />
      <path d="m9 12 2 2 4-4" />
    </template>
    <template v-else-if="name === 'cloud'">
      <path d="M17.5 19H7a4.5 4.5 0 0 1-.4-9A6 6 0 0 1 18.2 8.7 4.5 4.5 0 0 1 17.5 19Z" />
    </template>
    <template v-else-if="name === 'scan-text'">
      <path d="M3 7V5a2 2 0 0 1 2-2h2" />
      <path d="M17 3h2a2 2 0 0 1 2 2v2" />
      <path d="M21 17v2a2 2 0 0 1-2 2h-2" />
      <path d="M7 21H5a2 2 0 0 1-2-2v-2" />
      <path d="M7 8h10" />
      <path d="M7 12h10" />
      <path d="M7 16h6" />
    </template>
    <template v-else-if="name === 'layers'">
      <path d="m12 3 9 4.5-9 4.5-9-4.5Z" />
      <path d="m3 12 9 4.5 9-4.5" />
      <path d="m3 16.5 9 4.5 9-4.5" />
    </template>
    <template v-else-if="name === 'copy'">
      <rect
        x="9"
        y="9"
        width="12"
        height="12"
        rx="2"
      />
      <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
    </template>
    <template v-else-if="name === 'list-checks'">
      <path d="m3 6 2 2 4-4" />
      <path d="M11 6h10" />
      <path d="m3 13 2 2 4-4" />
      <path d="M11 13h10" />
      <path d="M11 19h10" />
      <circle
        cx="5"
        cy="19"
        r="1.5"
      />
    </template>
    <template v-else-if="name === 'scissors'">
      <circle
        cx="6"
        cy="6"
        r="2.5"
      />
      <circle
        cx="6"
        cy="18"
        r="2.5"
      />
      <path d="M8.1 8.1 19 19" />
      <path d="m8.1 15.9 3.4-3.4" />
      <path d="m14.8 9.2 4.2-4.2" />
    </template>
    <template v-else-if="name === 'sliders'">
      <path d="M4 21v-7" />
      <path d="M4 10V3" />
      <path d="M12 21v-9" />
      <path d="M12 8V3" />
      <path d="M20 21v-5" />
      <path d="M20 12V3" />
      <path d="M2 14h4" />
      <path d="M10 8h4" />
      <path d="M18 16h4" />
    </template>
    <template v-else-if="name === 'arrow-right'">
      <path d="M5 12h14" />
      <path d="m13 6 6 6-6 6" />
    </template>
    <template v-else-if="name === 'languages'">
      <path d="m5 8 6 6" />
      <path d="m4 14 6-6 2-3" />
      <path d="M2 5h12" />
      <path d="M7 2h1" />
      <path d="m22 22-5-10-5 10" />
      <path d="M14 18h6" />
    </template>
    <template v-else-if="name === 'camera'">
      <path d="M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3Z" />
      <circle
        cx="12"
        cy="13"
        r="3.2"
      />
    </template>
    <template v-else-if="name === 'eraser'">
      <path d="m7 21-4.3-4.3a2 2 0 0 1 0-2.8L14 2.6a2 2 0 0 1 2.8 0l4.6 4.6a2 2 0 0 1 0 2.8L10.1 21" />
      <path d="M22 21H7" />
      <path d="m5 11 9 9" />
    </template>
  </svg>
</template>
