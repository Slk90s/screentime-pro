<!--
  设计思路：组合统计、趋势、规则和设置视图，集中管理日期范围、设备筛选及各统计组件的数据加载。
  修改历史：
    - 2026-12-04 @v1.2.16: 修复 - 两处口径错配：
      ① 键盘摘要的后台刷新（`keyboard-stats-changed` 事件 + 1s 轮询定时器）此前用
         `range`（图表窗口）取数，而卡片标题由 `detailDays`（详情口径）决定 ——
         「近30天 + 点柱状图某天」时 detailDays=0 / range=30，定时器把**近30天累计值**
         刷进卡片，标题却显示「今日按键」。两处统一改用 `detailDays`。
      ② 柱状图的 `daily`（日期轴）与 `dailyCategories`（柱子的分类分段）此前用不同窗口
         （days=1 / days=0），而后端两者的窗口口径本就不同 → 柱子可能拿不到分类数据
         而变成 0 高度。现在统一用同一个窗口（`range=0` → [今天,今天]）。
    - 2026-11-03 @v1.2.12: 新增 - 补充文件头设计说明与修改历史。
-->
<template>
  <!--
    Dashboard 主视图：组合总览卡片、柱状图、堆叠图、排行榜、趋势、设置

    2026-11-02 @v1.2.12: 修复 - detailDays 独立于图表 range，单日详情不再误标为范围；今天按钮每次只加载一次。

    v1.2.4（2026-10-22）：新增「自动检查更新」的首页提示横条。
      - 位置：统计概览页工具栏之下、所选日期之上（扫一眼能看到，且不遮挡图表）
      - 触发：启动 15s 后静默调用一次 auto_check_update（后端做 24h 节流）
      - 可关闭：关闭时把版本号写入 update_dismissed_version，同版本不再提示
      - 失败静默：断网 / GitHub 被拦 / API 限流一律不打扰用户，只写日志
  -->
  <div class="dashboard">
    <!-- 顶部标签页：统计概览 / 趋势对比 / 设置（分类规则在设置内管理） -->
    <div class="tabs">
      <button :class="{ active: tab === 'stats' }" @click="tab = 'stats'">{{ t("nav.stats") }}</button>
      <button :class="{ active: tab === 'trends' }" @click="tab = 'trends'">{{ t("nav.trends") }}</button>
      <button :class="{ active: tab === 'settings' }" @click="tab = 'settings'">{{ t("nav.settings") }}</button>
    </div>

    <!-- 标签页一：统计概览 -->
    <div v-if="tab === 'stats'">
      <div class="toolbar">
        <!-- 时间范围：今天 / 近 7/14/30 天 -->
        <div class="range">
          <button :class="{ active: range === 0 }" @click="selectToday">{{ t("range.today") }}</button>
          <button :class="{ active: range === 7 }" @click="range = 7">{{ t("range.nDays", { range: 7 }) }}</button>
          <button :class="{ active: range === 14 }" @click="range = 14">{{ t("range.nDays", { range: 14 }) }}</button>
          <button :class="{ active: range === 30 }" @click="range = 30">{{ t("range.nDays", { range: 30 }) }}</button>
        </div>
        <!-- 设备切换（多设备合并） -->
        <DeviceSwitcher v-model="device" :devices="devices" />
        <!--
          历史：原「导出 CSV」按钮已删除。
          设置页「备份与多设备合并」板块有完整「导出备份」功能（JSON 全量 + 路径展示 + 复制），
          与本按钮功能重叠且功能更弱。v0.3.1 起移除。
        -->
      </div>

      <!--
        v1.2.4（2026-10-22）：自动检查更新的提示横条。
        放在工具栏之下、所选日期之上——这是「概览页顶部」，用户扫一眼就能看到，
        又不遮挡任何图表；且它属于一次性通知，不该占据工具栏的常驻位置。
        只在 has_update 为真时出现；关闭后写 dismissed_version，同版本不再提示。
      -->
      <div v-if="updateBanner" class="update-banner" role="status">
        <span class="ub-icon"><AppIcon name="download" :size="15" /></span>
        <div class="ub-text">
          <b>{{ t("dashboard.updateBanner.title", { latest: updateBanner.latest }) }}</b>
          <span>{{ t("dashboard.updateBanner.desc", { current: updateBanner.current }) }}</span>
        </div>
        <button class="ub-action" @click="goDownload">
          {{ t("dashboard.updateBanner.action") }}
        </button>
        <button
          class="ub-close"
          :title="t('dashboard.updateBanner.dismissTitle')"
          :aria-label="t('dashboard.updateBanner.dismiss')"
          @click="dismissBanner"
        >
          <AppIcon name="x" :size="14" />
        </button>
      </div>

      <!-- 所选日期（点击上方柱状图的某一天切换；默认今天） -->
      <div class="seldate">
        <span>{{ t("dashboard.viewDate") }}：<b>{{ selectedDate }}</b></span>
        <button class="pick-btn" @click="showPicker = true" :title="t('dashboard.select')"><AppIcon name="calendar" /> {{ t("dashboard.select") }}</button>
        <button v-if="selectedDate !== todayStr()" class="today" @click="backToToday">{{ t("dashboard.backToToday") }}</button>
        <span class="tip">{{ t("dashboard.clickBarTip") }}</span>
      </div>

      <OverviewCard :overview="overview" :range="detailDays" />
      <KeyboardSummaryCard
        :summary="keyboardSummary"
        :range="detailDays"
        :loading="keyboardLoading"
        @open="openKeyboardHeatmap"
        @configure="tab = 'settings'"
      />

      <div class="row">
        <DailyBarChart :summaries="daily" :by-category="dayCats" :categories="categories" :days="range" @select="onPickDay" />
        <HourlyStackedChart :buckets="hourly" :categories="categories" />
      </div>

      <AppRanking :ranking="ranking" :categories="categories" :range="detailDays" />
    </div>

    <!-- 标签页二：周/月同比分析 -->
    <TrendsView v-else-if="tab === 'trends'" v-model:view="trendsView" :device="device" :devices="devices" @configure="tab = 'settings'" />

    <!-- 标签页三：设置（设备名 / 阈值 / 保留 / 备份合并 / 分类规则） -->
    <SettingsView v-else />

    <!-- 日历选择器（全局浮层） -->
    <DatePicker
      :visible="showPicker"
      :value="selectedDate"
      @select="onPickDate"
      @goto-today="onGotoToday"
      @close="showPicker = false"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from "vue";
import { useI18n } from "vue-i18n";
import OverviewCard from "../components/OverviewCard.vue";
import KeyboardSummaryCard from "../components/KeyboardSummaryCard.vue";
import DailyBarChart from "../components/DailyBarChart.vue";
import HourlyStackedChart from "../components/HourlyStackedChart.vue";
import AppRanking from "../components/AppRanking.vue";
import DeviceSwitcher from "../components/DeviceSwitcher.vue";
import DatePicker from "../components/DatePicker.vue";
import TrendsView from "./Trends.vue";
import SettingsView from "./Settings.vue";
import { tracker } from "../api/tracker";
import { todayStr } from "../utils/format";
import type {
  AppRankingOut,
  AutoUpdateInfo,
  CategoryOut,
  DailySummaryOut,
  DayCategoryOut,
  DeviceInfo,
  HourlyBucketOut,
  KeyboardSummaryOut,
  OverviewOut,
} from "../types";
import { log } from "@/lib/logger";

const { t } = useI18n();

// 当前激活的标签页
const tab = ref<"stats" | "trends" | "settings">("stats");
const trendsView = ref<"usage" | "keyboard">("usage");

// 时间范围（天）
const range = ref(7);
// 详情实际聚合口径：范围图表与单日详情可以并存。
const detailDays = ref(7);
// 当前选中的设备（"" = 合并全部设备）
const device = ref<string>("");
// 已知设备列表（供切换器与趋势页使用）
const devices = ref<DeviceInfo[]>([]);

// 当前查看的日期（默认今天；点击柱状图某天可切换）—— 每次通过 todayStr() 实时获取当前日期
const selectedDate = ref(todayStr());
// 日历选择器显示状态
const showPicker = ref(false);
const overview = ref<OverviewOut>({
  date: selectedDate.value,
  total_seconds: 0,
  app_count: 0,
  most_used_app: null,
  most_used_seconds: 0,
  pickup_count: 0,
});
const daily = ref<DailySummaryOut[]>([]);
const keyboardSummary = ref<KeyboardSummaryOut>({
  status: "disabled",
  total_count: 0,
  daily_average: 0,
  top_key: null,
});
const keyboardLoading = ref(false);
const dayCats = ref<DayCategoryOut[]>([]);
const hourly = ref<HourlyBucketOut[]>([]);
const ranking = ref<AppRankingOut[]>([]);
const categories = ref<CategoryOut[]>([]);

// 每类加载只接受最后一次请求的结果，避免快速切换时旧响应覆盖新选择。
let rangeRequestGeneration = 0;
let detailsRequestGeneration = 0;

// 加载时间范围内的汇总（按天柱状图 + 分类字典），与所选日期无关
// range=0 表示「今天」：窗口 = [今天, 今天]（今天没记录就显示空，不退回昨天）
//
// ⚠️ daily（日期轴）与 dailyCategories（柱子的分类分段）**必须用同一个窗口**：
//    柱高完全来自分类分段，两者口径不一致时柱子会变成 0 高度（柱子消失）。
async function loadRange() {
  const generation = ++rangeRequestGeneration;
  const input = Object.freeze({ days: range.value, dev: device.value });
  const windowDays = input.days === 0 ? 1 : input.days;

  const nextCategories = await tracker.categories();
  if (generation !== rangeRequestGeneration) return;
  categories.value = nextCategories;

  const nextDaily = await tracker.daily(windowDays, input.dev);
  if (generation !== rangeRequestGeneration) return;
  daily.value = nextDaily;

  const nextDayCats = await tracker.dailyCategories(windowDays, input.dev);
  if (generation !== rangeRequestGeneration) return;
  dayCats.value = nextDayCats;
}
// 加载所选「某天 / 某范围」的详情（总览 / 小时分布 / 排行）
// opts.days 缺省时取当前 range：range=0 单日（用 selectedDate），range>0 范围聚合
// opts.date 缺省时取 selectedDate
async function loadDetails(opts?: { days?: number; date?: string }) {
  const generation = ++detailsRequestGeneration;
  const input = Object.freeze({
    days: opts?.days ?? range.value,
    date: opts?.date ?? selectedDate.value,
    dev: device.value,
  });
  detailDays.value = input.days;
  void loadKeyboardSummary(input);

  const nextOverview = await tracker.overview(input.days, input.date, input.dev);
  if (generation !== detailsRequestGeneration) return;
  overview.value = nextOverview;

  const nextHourly = await tracker.hourly(input.date, input.dev);
  if (generation !== detailsRequestGeneration) return;
  hourly.value = nextHourly;

  const nextRanking = await tracker.ranking(input.days, input.date, input.dev);
  if (generation !== detailsRequestGeneration) return;
  ranking.value = nextRanking;
}

async function loadKeyboardSummary(input: { days: number; date: string; dev: string }): Promise<void> {
  const generation = detailsRequestGeneration;
  keyboardLoading.value = true;
  try {
    const nextKeyboard = await tracker.keyboardSummary(input.days, input.date, input.dev);
    if (generation !== detailsRequestGeneration) return;
    keyboardSummary.value = nextKeyboard;
  } catch (error) {
    if (generation === detailsRequestGeneration) {
      log.warn("[Dashboard] 键盘摘要刷新失败，保留上次状态", error);
    }
  } finally {
    if (generation === detailsRequestGeneration) keyboardLoading.value = false;
  }
}

function openKeyboardHeatmap(): void {
  trendsView.value = "keyboard";
  tab.value = "trends";
}
function onKeyboardStatsChanged(): void {
  // ⚠️ 必须用 detailDays（详情口径）而不是 range（图表窗口）：两者在「范围图表 +
  // 单日详情并存」时会分叉 —— 例如 range=30 而用户点了柱状图某天，detailDays=0。
  // 此时若按 range 查，拿到的是近 30 天累计值，卡片却按 detailDays=0 显示「今日按键」，
  // 于是出现「今日按键 = 累计值」的口径错配。
  void loadKeyboardSummary({ days: detailDays.value, date: selectedDate.value, dev: device.value });
}
// 点击柱状图某天 -> 切换查看日期并强制以单日模式刷新当天详情
function onPickDay(d: string) {
  selectedDate.value = d;
  showPicker.value = false;
  loadDetails({ days: 0, date: d });
}
// 从日历选择器选中日期 -> 强制单日模式
function onPickDate(d: string) {
  selectedDate.value = d;
  showPicker.value = false;
  loadDetails({ days: 0, date: d });
}
// v0.7.0：日历点「今天」——同步跳到今天所在月并刷新当天数据，但保持选择器打开
// （让「日历视图跳转到今天」的视觉效果可见；与 Dashboard 顶部「回到今天」按钮互补）
function onGotoToday() {
  selectedDate.value = todayStr();
  loadDetails({ days: 0, date: selectedDate.value });
}
// 回到今天（每次调用实时取系统当前日期，解决跨天后仍显示旧日期的 bug）
function backToToday() {
  selectedDate.value = todayStr();
  showPicker.value = false;
  loadDetails({ days: 0, date: selectedDate.value });
}
// 顶部「今天」按钮：同时切换范围 + 刷新查看日期为当天
// 注意：range 已是 0（单日）时 watch([range, device]) 不会触发，必须显式刷新，
// 否则「切到历史日期后再点今天」页面仍停留在历史那天（与 backToToday 对齐）。
function selectToday() {
  const needsExplicitLoad = range.value === 0;
  range.value = 0;
  selectedDate.value = todayStr();
  if (needsExplicitLoad) loadDetails({ days: 0, date: selectedDate.value });
}

// v0.7.9（2026-09-12）加固：
//   原实现是「赋值 + 空 catch」——① 若后端返回 null/undefined，会被直接赋给 devices，
//   `v-for` 静默渲染 0 个按钮（首页只剩「全部设备」）；② catch 为空，出问题无迹可查。
//   现改为：只在拿到数组时覆盖（失败保留旧值），并留痕便于定位。
async function loadDevices() {
  try {
    const list = await tracker.devices();
    if (Array.isArray(list)) {
      devices.value = list;
    } else {
      log.error("[devices] get_devices 返回非数组：", list);
    }
  } catch (e) {
    log.error("[devices] get_devices 调用失败：", e);
  }
}

// 历史：doExport 已移除，导出功能统一在「设置 → 备份与多设备合并」

// ===== v1.2.4（2026-10-22）：自动检查更新的首页提示 =====
//
// 设计取舍（为什么是「延迟 + 24h 节流 + 失败静默」）：
//   ① 延迟 15s：启动瞬间在做 DB 迁移 / 采样循环 / 建窗，此时叠一个网络请求会拖慢首屏。
//      15s 后界面已稳定，用户完全无感。
//   ② 24h 节流在后端做（不在前端），因为重装/清缓存不会重置它，且手动检查不写入
//      节流时间戳——两者互不干扰。
//   ③ 失败静默：见 `auto_check_update` 的注释。这里连 catch 都只写 debug 日志，
//      绝不进 UI。
const updateBanner = ref<AutoUpdateInfo | null>(null);

/** 定时器句柄：组件卸载时要清掉，否则窗口关闭后仍会触发一次 IPC */
let updateTimer: ReturnType<typeof setTimeout> | null = null;
/** v1.2.10：周期复查定时器句柄（见 onMounted 内说明） */
let updateInterval: ReturnType<typeof setInterval> | null = null;
let keyboardRefreshTimer: ReturnType<typeof setInterval> | null = null;

/**
 * 自动检查的启动延时（毫秒）。等首屏数据和图表都画完再发请求，避免和首屏抢带宽/主线程。
 */
const UPDATE_FIRST_DELAY_MS = 15_000;

/**
 * v1.2.10（2026-10-26）：**周期复查间隔 = 6 小时**，与后端
 * `UPDATE_CHECK_INTERVAL_SECS` 保持一致（后端 6h 节流，前端 6h 触发；
 * 前端比后端慢或等速都能命中，快于后端则会被节流挡掉，只多一次 IPC 开销）。
 *
 * 为什么必须有这个 setInterval（这是「版本 27 没检测到更新」的主因）：
 * 原来只有 `setTimeout(..., 15_000)` 一次。而本应用是**常驻托盘**的
 * （lib.rs 的 on_window_event 里 CloseRequested → prevent_close + hide），
 * 用户点「×」只是隐藏窗口，WebView 不销毁、进程不退、onMounted 不会再跑。
 * 于是「进程启动 + 15 秒」是这个进程**一生**唯一的一次检查时机：
 *   - 实测样本：v1.2.4 从 10-23 07:54Z 连续运行 3 天 22 小时，期间 0 次检查，
 *     v1.2.8 于 10-26 11:54 发布时那个进程完全不知道。
 *   - 用户说的「打开应用后没检测到更新」= 从托盘唤出窗口（不是重启进程），
 *     所以在旧实现下永远不会触发。
 * 加上周期复查后，最坏延迟从「永不」压到 6 小时。
 */
const UPDATE_RECHECK_INTERVAL_MS = 6 * 60 * 60 * 1000;

async function checkUpdateSilently() {
  try {
    const info = await tracker.autoCheckUpdate();
    // has_update 已经包含了「已是最新 / 检查失败 / 该版本已忽略」三种情况，直接判它即可
    if (info?.has_update && info.latest) {
      updateBanner.value = info;
    }
  } catch (e) {
    // 理论上 autoCheckUpdate 不会 reject（后端把所有失败折叠成 has_update:false），
    // 但 IPC 层本身仍可能抛（如命令未注册）。静默处理，不影响首页任何功能。
    log.debug("[update] 自动检查更新静默失败：", e);
  }
}

/** 打开 GitHub Release 页（复用既有的 open_url 命令，协议白名单在 Rust 侧校验） */
async function goDownload() {
  const url = updateBanner.value?.url;
  if (!url) return;
  try {
    await tracker.openUrl(url);
  } catch (e) {
    log.warn("[update] 打开下载页失败：", e);
  }
}

/** 关闭横幅：记住这个版本号，同版本不再提示（更高版本仍会提示） */
async function dismissBanner() {
  const v = updateBanner.value?.latest;
  updateBanner.value = null; // 先隐藏，避免等 IPC 往返造成的点击延迟感
  if (!v) return;
  try {
    await tracker.dismissUpdate(v);
  } catch (e) {
    // 写失败只是「下次还会再提示」，不影响本次关闭的视觉效果，故不打扰用户
    log.warn("[update] 记录关闭的版本失败：", e);
  }
}

onMounted(() => {
  loadDevices();
  loadRange();
  loadDetails();
  // v1.2.10：首次延时 15s（等首屏画完）+ 此后每 6h 复查一次。
  // 见 UPDATE_RECHECK_INTERVAL_MS 的注释：应用常驻托盘，单次 setTimeout
  // 会让「一次检查」变成这个进程唯一的检查时机，新版本永远不会被发现。
  updateTimer = setTimeout(checkUpdateSilently, UPDATE_FIRST_DELAY_MS);
  updateInterval = setInterval(checkUpdateSilently, UPDATE_RECHECK_INTERVAL_MS);
  window.addEventListener("keyboard-stats-changed", onKeyboardStatsChanged);
  keyboardRefreshTimer = setInterval(() => {
    if (
      tab.value === "stats" &&
      keyboardSummary.value.status === "ready" &&
      !keyboardLoading.value &&
      document.visibilityState === "visible"
    ) {
      // 与 onKeyboardStatsChanged 同理：按详情口径（detailDays）取数，
      // 否则「单日详情 + 范围窗口」并存时会把范围累计值显示成「今日按键」。
      void loadKeyboardSummary({
        days: detailDays.value,
        date: selectedDate.value,
        dev: device.value,
      });
    }
  }, 1000);
});
// 卸载时清掉定时器：否则用户 15s 内切走或关窗后，回调仍会打一次 IPC
onBeforeUnmount(() => {
  if (updateTimer) {
    clearTimeout(updateTimer);
    updateTimer = null;
  }
  // v1.2.10：周期定时器同样必须清，否则组件卸载后每 6h 仍会打一次 IPC
  // （Dashboard 目前是主窗口常驻组件，但 keep-alive/条件渲染后就会泄漏）
  if (updateInterval) {
    clearInterval(updateInterval);
    updateInterval = null;
  }
  window.removeEventListener("keyboard-stats-changed", onKeyboardStatsChanged);
  if (keyboardRefreshTimer) {
    clearInterval(keyboardRefreshTimer);
    keyboardRefreshTimer = null;
  }
});
// 切换时间范围或设备时重新拉取概览数据
watch([range, device], () => {
  loadRange();
  loadDetails();
});
// 从设置返回概览时刷新键盘开关状态，避免沿用进入设置前的旧计数。
watch(tab, (next, previous) => {
  if (next === "stats" && previous !== "stats") {
    loadRange();
    loadDetails();
  }
});
</script>

<style scoped>
.dashboard {
  display: flex;
  flex-direction: column;
}
/* 标签页样式 */
.tabs {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}
.tabs button {
  border: 1px solid var(--border);
  background: var(--card);
  color: var(--text-dim);
  padding: 6px 16px;
  border-radius: 8px;
  font-size: 13px;
  cursor: pointer;
}
.tabs button.active {
  background: var(--brand, #ff7e27);
  color: #fff;
  border-color: transparent;
}
.toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
  flex-wrap: wrap;
}
/* ===== v1.2.4（2026-10-22）：自动更新提示横条 =====
   配色刻意用 accent 系：既区别于「错误」（红）与「普通信息」（灰），
   又不至于像警告条那样刺眼——它只是通知，不是需要立即处理的问题。
   ⚠️ 这里刻意**不用 `color-mix()`**：它需要 Chromium 111+，而本项目
   `tauri.conf.json` 声明的 `minimumWebview2Version` 是 **110.0.1587.50**，
   在恰好 110 的机器上整条声明会失效（背景变透明、文字压桌面）。
   `--accent` 是 #ff7e27 系列的橙色，用固定的 rgba 近似即可，效果等价。 */
.update-banner {
  display: flex;
  /* ⚠️ 必须是 flex-start 而不是 center：窄窗口下文字会折成两行，
     若用 center 则图标、按钮都会相对「整块文字」垂直居中，视觉上图标沉到第二行、
     按钮悬在半空（实测 360px 宽时明显错位）。改用 flex-start 让各项都贴顶对齐，
     再把图标自身下移 1px 与首行基线对齐。 */
  align-items: flex-start;
  gap: 10px;
  padding: 9px 12px;
  margin-bottom: 14px;
  border: 1px solid rgba(255, 126, 39, 0.38);
  border-radius: 10px;
  background: rgba(255, 126, 39, 0.1);
  color: var(--text);
  font-size: 13px;
  line-height: 1.45;
}
.ub-icon {
  flex: none;
  /* 与首行文字视觉对齐：行高 1.45×13px≈18.9px，图标 15px，下移 1.5px 居中于首行 */
  margin-top: 1.5px;
  display: inline-flex;
  align-items: center;
  color: var(--accent);
}
.ub-text {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 2px 8px;
}
.ub-text b {
  font-weight: 600;
}
.ub-text span {
  color: var(--muted);
  font-size: 12px;
}
.ub-action {
  flex: none;
  /* 与首行文字对齐（见 .update-banner 的 flex-start 说明）。
     首行基线区高约 18.9px，按钮高 12.5×1.45+10 ≈ 28px，上移 4px 让文字居中于首行 */
  margin-top: -4px;
  border: none;
  background: var(--accent);
  color: #fff;
  padding: 5px 12px;
  border-radius: 7px;
  font-size: 12.5px;
  font-weight: 500;
  /* 按钮文案不折行：中文「查看更新」短，但英文 "View update" 在极窄容器里可能被拆成两行，
     造成按钮高度跳动。主窗口 minWidth=860 时不会触发，这里只是兜底。 */
  white-space: nowrap;
  cursor: pointer;
  transition: background 0.15s ease;
}
.ub-action:hover {
  background: var(--accent-strong);
}
.ub-close {
  flex: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  /* 24px 高 vs 首行 18.9px：上移 2.5px 让叉号与首行文字居中对齐 */
  margin-top: -2.5px;
  padding: 0;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--muted);
  cursor: pointer;
  transition:
    background 0.15s ease,
    color 0.15s ease;
}
.ub-close:hover {
  background: rgba(128, 128, 128, 0.18);
  color: var(--text);
}
/* 时间范围按钮 */
.range {
  display: inline-flex;
  gap: 4px;
  /* v0.7.9（2026-09-12）：改用主题令牌，深色主题下选中项不再白字压白底 */
  background: var(--seg-bg);
  padding: 3px;
  border-radius: 10px;
}
.range button {
  border: none;
  background: transparent;
  padding: 6px 12px;
  border-radius: 8px;
  font-size: 13px;
  color: var(--muted);
  cursor: pointer;
}
.range button.active {
  background: var(--seg-active-bg);
  color: var(--text);
  font-weight: 500;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}
/* 所选日期指示条 */
.seldate {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 14px;
  font-size: 13px;
  color: var(--text-dim);
}
.seldate b {
  color: var(--text);
  font-weight: 600;
}
.seldate .today {
  border: 1px solid var(--brand, #ff7e27);
  color: var(--brand, #ff7e27);
  background: transparent;
  padding: 3px 12px;
  border-radius: 7px;
  font-size: 12px;
  cursor: pointer;
}
.seldate .pick-btn {
  border: 1px solid var(--border, #ddd);
  background: var(--card, #fff);
  color: var(--text-dim, #666);
  padding: 3px 12px;
  border-radius: 7px;
  font-size: 12px;
  cursor: pointer;
}
.seldate .pick-btn:hover {
  border-color: var(--brand, #ff7e27);
  color: var(--brand, #ff7e27);
}
.seldate .tip {
  margin-left: auto;
  color: var(--muted);
  font-size: 12px;
}
</style>
