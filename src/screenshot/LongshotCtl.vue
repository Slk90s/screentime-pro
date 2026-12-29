<!--
  src/screenshot/LongshotCtl.vue — 滚动截长图控制浮窗（v1.3.4）

  独立无边框置顶小窗（label = longshot-ctl，Rust `build_ctl_window` 创建），
  长截图进行期间固定在屏幕右下角：
    - 显示实时进度（帧数 / 拼接高度，`longshot-progress` 事件）；
    - 「完成」→ longshot_finish（采样线程收尾出图，结果回遮罩窗走既有提交管线）；
    - 「取消」→ longshot_exit（放弃拼接，回到截图编辑状态）。

  修改历史：
    - 2026-12-29 @v1.3.4: 新增 - 长截图控制浮窗（进度 + 完成/取消；先 listen 再 take 防首帧事件丢失）。
-->
<template>
  <div class="lsctl">
    <div class="lsctl-icon">
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M18 7h1a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1h-1" />
        <path d="M2 7h1a1 1 0 0 0 1-1V5a1 1 0 0 1 1-1h4" />
        <path d="M2 14h1a1 1 0 0 0 1-1v-1" />
        <path d="M8 2v2a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1V2a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1Z" />
        <path d="M6 21h12a1 1 0 0 0 1-1v-5a1 1 0 0 0-1-1H6a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z" />
      </svg>
    </div>
    <div class="lsctl-body">
      <div class="lsctl-title">{{ t("shot.longshotTitle") }}</div>
      <div class="lsctl-progress">
        <template v-if="height > 0">{{ t("shot.longshotProgress", { n: frames, h: height }) }}</template>
        <template v-else>{{ t("shot.longshotWaiting") }}</template>
      </div>
    </div>
    <div class="lsctl-actions">
      <button class="lsctl-btn primary" :title="t('shot.longshotFinish')" @click="finish">
        <svg viewBox="0 0 20 20" width="14" height="14"><path d="M5 10.5l3.5 3.5L15 6.5" /></svg>
      </button>
      <button class="lsctl-btn" :title="t('shot.cancel')" @click="exit">
        <svg viewBox="0 0 20 20" width="14" height="14"><path d="M6 6l8 8M14 6l-8 8" /></svg>
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { screenshot } from "../api/screenshot";

const { t } = useI18n();
const frames = ref(0);
const height = ref(0);

interface ProgressPayload {
  seq: number;
  frames: number;
  height: number;
}

let unlisteners: UnlistenFn[] = [];

function onProgress(p: ProgressPayload): void {
  frames.value = p.frames ?? 0;
  height.value = p.height ?? 0;
}

async function finish(): Promise<void> {
  try {
    await screenshot.finishLongshot();
  } catch (err) {
    console.warn("[longshot] 结束失败", err);
  }
}

async function exit(): Promise<void> {
  try {
    await screenshot.exitLongshot();
  } catch (err) {
    console.warn("[longshot] 取消失败", err);
  }
}

function onKeydown(e: KeyboardEvent): void {
  if (e.key === "Escape") void exit();
}

onMounted(async () => {
  // 先 listen 再拉取（与 take_capture_ready 同款防丢模式）；进度事件由 Rust 定期推
  try {
    unlisteners.push(await listen<ProgressPayload>("longshot-progress", (e) => onProgress(e.payload)));
  } catch (err) {
    console.warn("[longshot] 注册进度监听失败", err);
  }
  window.addEventListener("keydown", onKeydown);
});

onBeforeUnmount(() => {
  unlisteners.forEach((fn) => fn());
  unlisteners = [];
  window.removeEventListener("keydown", onKeydown);
});
</script>

<style scoped>
.lsctl {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 64px;
  padding: 0 12px;
  background: var(--card, #fff);
  border-radius: 12px;
  box-shadow: 0 6px 24px rgba(0, 0, 0, 0.18);
  user-select: none;
}
.lsctl-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 34px;
  height: 34px;
  border-radius: 9px;
  background: rgba(0, 120, 255, 0.12);
  color: #0078ff;
  flex-shrink: 0;
}
.lsctl-body {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.lsctl-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--text, #222);
}
.lsctl-progress {
  font-size: 11px;
  color: var(--text-secondary, #888);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.lsctl-actions {
  display: flex;
  gap: 6px;
  flex-shrink: 0;
}
.lsctl-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 8px;
  border: 1px solid var(--border, #e3e3e3);
  background: transparent;
  color: var(--text, #555);
  cursor: pointer;
}
.lsctl-btn:hover { background: rgba(0, 0, 0, 0.06); }
.lsctl-btn.primary {
  background: #0078ff;
  border-color: #0078ff;
  color: #fff;
}
.lsctl-btn.primary:hover { background: #0068e0; }
</style>
