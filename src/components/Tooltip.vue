<!--
  通用说明提示：设置页浮层与浮窗流内展开，支持 hover、focus、点击和 Escape。
  修改历史：2026-11-30 @v1.2.14 新增；修复 focus/click 冲突与浮窗裁切。
            2026-12-24 @v1.2.17 修复 macOS 点击钉住后不关闭：WebKit 点击按钮不聚焦、
            点击非可聚焦元素也不触发 blur，改为文档级 pointerdown + 窗口 blur 收尾。
-->
<template>
  <span
    ref="host"
    class="tooltip-host"
    :class="{ inline }"
    @mouseenter="hovered = true"
    @mouseleave="hovered = false"
  >
    <button
      ref="trigger"
      type="button"
      class="tooltip-trigger"
      :aria-label="label || t('common.moreInfo')"
      :aria-expanded="open"
      :aria-describedby="open ? tooltipId : undefined"
      @click.stop="onToggleClick"
      @focus="focused = true"
      @blur="focused = false; pinned = false"
      @keydown.esc.stop="close"
    >
      <AppIcon name="info" :size="13" />
      <span v-if="triggerText" class="trigger-text">{{ triggerText }}</span>
    </button>
    <span
      v-if="open"
      :id="tooltipId"
      role="tooltip"
      class="tooltip-content"
      :class="[`tooltip-${placement}`, { 'tooltip-inline-content': inline }]"
    >{{ content }}</span>
  </span>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import AppIcon from "./AppIcon.vue";

withDefaults(defineProps<{
  content: string;
  label?: string;
  placement?: "start" | "end";
  inline?: boolean;
  triggerText?: string;
}>(), { placement: "start", inline: false });
const { t } = useI18n();
const host = ref<HTMLElement | null>(null);
const trigger = ref<HTMLButtonElement | null>(null);
const hovered = ref(false);
const focused = ref(false);
const pinned = ref(false);
const open = computed(() => hovered.value || focused.value || pinned.value);
const tooltipId = `tooltip-${Math.random().toString(36).slice(2)}`;

function close(): void {
  hovered.value = false;
  focused.value = false;
  pinned.value = false;
}

function onToggleClick(e: Event): void {
  if (pinned.value) {
    pinned.value = false;
    focused.value = false;
    trigger.value?.blur();
    return;
  }
  // macOS WebKit 点击 <button> 不会自动聚焦，显式聚焦后 Esc / 失焦才能收尾
  (e.currentTarget as HTMLButtonElement | null)?.focus();
  pinned.value = true;
}

// WebKit 下点击非可聚焦元素不会让已聚焦元素 blur，单靠 @blur 关不掉钉住的提示：
// 在捕获阶段监听文档按下，落在提示之外即关闭（不受子元素 stopPropagation 影响）
function onDocumentPointerDown(e: PointerEvent): void {
  if (open.value && !host.value?.contains(e.target as Node)) close();
}
function onWindowBlur(): void {
  close();
}

onMounted(() => {
  document.addEventListener("pointerdown", onDocumentPointerDown, true);
  window.addEventListener("blur", onWindowBlur);
});
onBeforeUnmount(() => {
  document.removeEventListener("pointerdown", onDocumentPointerDown, true);
  window.removeEventListener("blur", onWindowBlur);
});
</script>

<style scoped>
.tooltip-host {
  position: relative;
  display: inline-flex;
  align-items: center;
  flex: none;
}
.tooltip-trigger {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  padding: 0;
  border: none;
  border-radius: 50%;
  background: transparent;
  color: var(--muted);
  cursor: help;
}
.tooltip-trigger:hover,
.tooltip-trigger:focus-visible {
  color: var(--brand);
  background: rgba(255, 126, 39, 0.10);
  outline: none;
}
.tooltip-content {
  position: absolute;
  bottom: calc(100% + 7px);
  z-index: 4000;
  width: max-content;
  max-width: min(320px, 78vw);
  padding: 9px 11px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--card);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.16);
  color: var(--text);
  font-size: 11px;
  font-weight: 400;
  line-height: 1.55;
  white-space: normal;
  overflow-wrap: anywhere;
  cursor: default;
}
.tooltip-start { left: 0; }
.tooltip-end { right: 0; }
.trigger-text { margin-left: 3px; }
.tooltip-host.inline {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  position: static;
  width: 100%;
}
.tooltip-host.inline .tooltip-trigger {
  width: auto;
  padding: 0 4px;
  gap: 3px;
}
.tooltip-content.tooltip-inline-content {
  position: static;
  flex: 1 0 100%;
  max-width: 100%;
  margin-top: 6px;
  box-shadow: none;
}
</style>
