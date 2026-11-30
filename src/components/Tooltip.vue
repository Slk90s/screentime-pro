<!--
  通用说明提示：设置页浮层与浮窗流内展开，支持 hover、focus、点击和 Escape。
  修改历史：2026-11-30 @v1.2.14 新增；修复 focus/click 冲突与浮窗裁切。
-->
<template>
  <span class="tooltip-host" :class="{ inline }" @mouseenter="hovered = true" @mouseleave="hovered = false">
    <button
      type="button"
      class="tooltip-trigger"
      :aria-label="label || t('common.moreInfo')"
      :aria-expanded="open"
      :aria-describedby="open ? tooltipId : undefined"
      @click.stop="onToggleClick"
      @focus="focused = true"
      @blur="focused = false; pinned = false"
      @keydown.esc.stop="hovered = false; focused = false; pinned = false"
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
import { computed, ref } from "vue";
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
const hovered = ref(false);
const focused = ref(false);
const pinned = ref(false);
const open = computed(() => hovered.value || focused.value || pinned.value);
const tooltipId = `tooltip-${Math.random().toString(36).slice(2)}`;
function onToggleClick(): void {
  if (pinned.value) {
    pinned.value = false;
    focused.value = false;
  } else {
    pinned.value = true;
  }
}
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
