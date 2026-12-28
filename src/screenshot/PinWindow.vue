<!--
  PinWindow.vue
  贴图钉住窗口（label='pin-*'，v1.3.0 · P7-M5 / P7-A2，口径①：钉住桌面）。

  设计思路：
  - 每张贴图一个动态 webview 窗口（Rust `create_pin_window` 创建），复用同一份 index.html，
    App.vue 按 label 前缀分流到本组件；画面本体是截图编辑器合成好的 PNG data URL。
  - 载荷获取：onMounted 先 listen('pin-ready') 再主动 `takePinReady(label)` 兜底（窗口首次加载慢时
    事件可能已发完丢失，与截图遮罩窗 take_capture_ready 同款防丢模式）；载荷一次性，重复取为 null 时忽略。
  - 拖拽：指针按下后移动超过 4px 才调原生 `startDragging()`（按下时不拦截），这样双击关闭仍然可靠。
  - 关闭：Esc / 双击 / 悬停右上角关闭按钮 → Rust `close_pin_window`（仅接受 pin- 前缀 label），
    命令失败时用 `getCurrentWindow().close()` 兜底。
  - 样式：窗口 transparent + 根节点透明背景；圆角与轻阴影由 CSS 绘制（中性外观，无彩色强调边框）。

  修改历史：
    - 2026-12-28 @v1.3.0: 新增 - P7-A2 贴图钉住窗口：载入载荷、原生拖拽、Esc / 双击 / 关闭按钮关闭。
-->
<template>
  <div class="pin-root">
    <template v-if="src">
      <img
        class="pin-img"
        :src="src"
        alt=""
        draggable="false"
        @pointerdown="onPointerDown"
        @pointermove="onPointerMove"
        @pointerup="onPointerUp"
        @pointercancel="onPointerUp"
        @dblclick="onDoubleClick"
      />
      <button class="pin-close" :title="t('pin.close')" @pointerdown.stop @click.stop="closeSelf">
        <svg viewBox="0 0 20 20" width="14" height="14"><path d="M6 6l8 8M14 6l-8 8" /></svg>
      </button>
    </template>
    <div v-else class="pin-loading"></div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { screenshot } from "../api/screenshot";
import { isTauri } from "../api/tracker";

const { t } = useI18n();
// 窗口 label 即贴图 id（pin-N）；浏览器预览兜底为空串
const pinId = isTauri ? getCurrentWindow().label : "";
const src = ref("");

let unlisten: UnlistenFn | null = null;
let closing = false;
// 拖拽手势：按下记录起点，移动超过阈值再启动原生拖拽（避免按下即拖拽吞掉双击）
let down: { x: number; y: number; id: number } | null = null;
let dragging = false;

/** 取本次贴图载荷（一次性；已拿到图时忽略重复触发） */
async function takeReady(): Promise<void> {
  if (src.value) return;
  try {
    const payload = await screenshot.takePinReady(pinId);
    if (payload?.data_url) src.value = payload.data_url;
  } catch (err) {
    console.warn("[pin] 取贴图载荷失败", err);
  }
}

function onPointerDown(e: PointerEvent): void {
  if (e.button !== 0) return;
  dragging = false;
  down = { x: e.clientX, y: e.clientY, id: e.pointerId };
  (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
}

function onPointerMove(e: PointerEvent): void {
  if (!down || dragging || e.pointerId !== down.id) return;
  if (Math.hypot(e.clientX - down.x, e.clientY - down.y) < 4) return;
  // 超过阈值：交给系统原生拖拽（与悬浮条一致）；返回不代表松手，这里只发起
  dragging = true;
  down = null;
  void getCurrentWindow()
    .startDragging()
    .catch((err) => console.warn("[pin] startDragging 失败", err));
}

function onPointerUp(): void {
  if (dragging) {
    // 原生拖拽期间可能吞掉 pointerup：延迟复位，避免下一次点击被误判为继续拖拽
    window.setTimeout(() => (dragging = false), 200);
  }
  down = null;
}

function onDoubleClick(): void {
  void closeSelf();
}

/** 关闭当前贴图：优先 Rust 命令（同时清 PinState），失败再用窗口 close 兜底 */
async function closeSelf(): Promise<void> {
  if (closing) return;
  closing = true;
  try {
    await screenshot.closePin(pinId);
  } catch (err) {
    console.warn("[pin] 关闭贴图命令失败，尝试直接关闭窗口", err);
    try {
      await getCurrentWindow().close();
    } catch {
      /* 已销毁 / 权限不足：忽略 */
    }
  }
}

function onKey(e: KeyboardEvent): void {
  if (e.key === "Escape") {
    e.preventDefault();
    void closeSelf();
  }
}

onMounted(async () => {
  // 透明化：全局 style.css 的 body 背景会把贴图窗变成不透明卡片，破坏圆角与阴影
  for (const el of [document.documentElement, document.body, document.getElementById("app")]) {
    if (el) {
      el.style.background = "transparent";
      el.style.overflow = "hidden";
      el.style.margin = "0";
      el.style.padding = "0";
    }
  }
  window.addEventListener("keydown", onKey);
  if (!isTauri) return;
  try {
    // 先注册监听再主动 take：事件早到 / 丢失都不会丢图
    unlisten = await listen<{ pin_id?: string }>("pin-ready", (ev) => {
      if (!ev.payload?.pin_id || ev.payload.pin_id === pinId) void takeReady();
    });
  } catch (err) {
    console.warn("[pin] 监听 pin-ready 失败，改为直接拉取", err);
  }
  await takeReady();
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKey);
  if (unlisten) {
    unlisten();
    unlisten = null;
  }
});
</script>

<style scoped>
/* 窗口本体透明；圆角 + 轻阴影由内容层绘制（无彩色强调边框） */
.pin-root {
  position: relative;
  width: 100vw;
  height: 100vh;
  background: transparent;
}
.pin-img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: fill;
  border-radius: 8px;
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.28);
  user-select: none;
  -webkit-user-select: none;
  cursor: grab;
  outline: 1px solid rgba(0, 0, 0, 0.12);
  outline-offset: -1px;
}
.pin-img:active {
  cursor: grabbing;
}
.pin-close {
  position: absolute;
  top: 4px;
  right: 4px;
  width: 22px;
  height: 22px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0;
  border: none;
  border-radius: 50%;
  background: rgba(17, 24, 39, 0.62);
  color: #fff;
  cursor: pointer;
  opacity: 0;
  transition: opacity 0.12s ease;
  line-height: 1;
}
.pin-root:hover .pin-close,
.pin-close:focus-visible {
  opacity: 1;
}
.pin-close:hover {
  background: rgba(17, 24, 39, 0.82);
}
.pin-close svg {
  fill: none;
  stroke: currentColor;
  stroke-width: 2.2;
  stroke-linecap: round;
}
.pin-loading {
  width: 100%;
  height: 100%;
}
</style>
