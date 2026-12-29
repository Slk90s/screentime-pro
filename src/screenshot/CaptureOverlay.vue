<!--
  CaptureOverlay.vue
  截图遮罩窗（label='capture'，v0.8.0）：冻结帧 + 框选 + 标注编辑器 + QQ 式工具栏。

  设计思路：
  - **冻结帧**：Rust 抓屏后把整屏 PNG 交给本窗（`screenshot_frame`），窗口铺一张静止的桌面图。
    屏幕上是「被冻住的桌面」而不是「透出实时桌面的透明窗」——这是能做标注与圆角实时预览的前提。
    ⚠️ v0.8.0 初版是纯透明遮罩（没有图像），所以画笔/OCR 只能是灰掉的占位按钮，
    「想加文字只能关掉重截」就是这么来的。
  - **合成在本地 canvas**：裁剪 → 标注 → 圆角，画好后整体交给 Rust 落剪贴板/磁盘。
  - **两层画布**：`base`（离屏背景）供马赛克取样；`anno`（可见）按顺序重放标注。
  - **QQ 式工具栏**：尺寸胶囊只显示选区尺寸；圆角收进工具栏浮层。
  - **剪贴板优先**：✓ / Enter 的默认动作是把 PNG 写进系统剪贴板，落盘是可选项。
  - **坐标换算**：前端拿到的是 CSS 像素，canvas 用物理像素（= CSS × k，k = 物理宽 / 窗口 CSS 宽），
    高 DPI（125%/Retina）下标注与文字不会偏移或发虚。

  修改历史：
    - 2026-12-28 @v1.3.0: 新增 - P7-A2 贴图钉住（口径①）：工具栏「钉在桌面」按钮 → `createPin(合成图, 选区逻辑坐标)`；
      不写历史 / 不写剪贴板，成功后复用 `screenshot_cancel` 收尾本会话（清帧 + 收遮罩 + 恢复自家窗）。
    - 2026-12-28 @v1.3.0: 调整 - 工具栏图标辨识度（用户反馈）：撤销按钮改 lucide「undo-2」标准回转箭头、
      序号按钮改 lucide「list-ordered」编号列表造型（123+三横线，国际通用），替换原自绘图形。
    - 2026-12-25 @v1.3.0: 新增 - P7-A1 标注增强：椭圆（复用矩形的拖拽创建 / 8 手柄缩放 / 移动 / 撤销语义）+
      序号（单击落点按当前序号数 +1，整枚拖动，徽标半径随位数自适应，数字按底色亮度自动取黑/白）；
      工具栏新增「椭圆」「序号」两枚按钮，样式条对序号工具复用字号档位；纯前端 0 IPC。
    - 2026-11-02 @v1.2.12: 修复 - 提交失败保留现场；图片 decode 与 OCR 增加会话/选区守卫，旧结果不得覆盖新状态。
    - 2026-09-16 @v0.8.0: 初始创建 - 透明遮罩 / 框选 / 尺寸 / 圆角 / 阴影 / 工具栏
    - 2026-09-16 @v0.8.0: 重写 - 改冻结帧编辑器；标注（矩形/箭头/画笔/马赛克/模糊/文字）+ 撤销；
      圆角与阴影移入工具栏浮层；选区支持 8 手柄缩放与整体拖动
    - 2026-09-17 @v0.8.1: 新增 - 工具栏「取字」（本地离线 OCR）+ 结果面板（识别中/文本/复制/语言标签）；
      删除与「马赛克」重复的「模糊（打码）」按钮；焦点在文本框时全局按键不接管、Esc 逐级退出
    - 2026-09-17 @v0.8.1: 性能 - 重绘改为 **rAF 按帧合并**（原 `deep` 监听逐 pointermove 全幅重绘，
      高刷屏下每帧上千次 2M 像素合成 → 掉帧）；`paintOps` 去掉「每条马赛克新建一张 canvas」的临时分配；
      无标注时跳过全幅 `clip()`；顺带修正「取字」图标里 A 字不居中（字形与外框非同心中轴）
    - 2026-09-17 @v0.9.0: 新增 - 取字结果面板显示**本次生效的引擎徽标**（标准引擎显示系统语言标签，
      增强引擎显示「本地增强引擎 · N 行」）。引擎由设置页决定，遮罩窗只负责如实展示，
      失败时清空徽标只留错误原因（避免"引擎写着增强、其实报错了"的误导）
    - 2026-09-29 @v0.9.8: 新增 - **文字标注敲定后可再选中拖动**。原实现 Enter/blur 即固化进 ops，
      此后无任何交互路径能再碰到它（用户反馈 v0.9.7）。现「文字」工具下点击已敲定的文字
      → 命中检测（逐条 measureText 包围盒，倒序取最上层）→ 整条 op 摘出跟随指针
      → 松手/Enter 落回。文字工具原本「点空白=新建」的语义保留：未命中才走新建。
      命中框同时给出手型光标反馈（hitText 时 cursor: grab）。
    - 2026-10-17 @v1.1.1: 废弃 - **移除滑动截长图模式**（工具栏按钮 + 长图面板 +
      7 个状态 ref + 4 个步骤函数 + 样式）。原因：遮罩窗是 `always_on_top` 全屏置顶窗，
      它本身就是用户要滚动的那块屏幕的遮挡物 —— 长图模式只把挖洞阴影改透明，窗口本体
      依然存在且吃掉所有滚轮事件（项目从未对遮罩窗调 `set_ignore_cursor_events`），
      用户**根本无法滚动**。这不是拼接算法能解决的问题。
      ⚠️ `.mini--ghost` 样式**保留**（OCR 面板「关闭」按钮在用）。
      ⚠️ 普通截图链路（框选/标注/取字/圆角/马赛克/OCR/剪贴板/落盘）行为完全不变。
-->
<template>
  <div
    class="cap-root"
    :class="{ 'cap-root--draw': tool !== 'none', 'cap-root--grab-text': textHover || textDragIndex >= 0 }"
    @pointerdown="onDown"
    @pointermove="onMove"
    @pointerup="onUp"
    @pointercancel="onUp"
  >
    <!-- 冻结的桌面（与真实桌面逐像素一致，但静止） -->
    <img v-if="imgUrl" class="shot" :src="imgUrl" alt="" draggable="false" />

    <!-- 压暗：在选区处挖一个洞（box-shadow 外扩把四周压暗，圆角同步） -->
    <div v-if="box" class="hole" :style="holeStyle"></div>
    <div v-else class="dim-all"></div>

    <!-- 标注层（只画在选区内，带圆角裁切） -->
    <canvas
      ref="annoEl"
      class="anno"
      :width="meta ? meta.physical_width : 1"
      :height="meta ? meta.physical_height : 1"
    ></canvas>

    <!-- 选区边框 + 手柄（仅在「选择」状态出现，标注时锁边避免误拖） -->
    <div v-if="box" class="sel" :style="selStyle"></div>
    <template v-if="box && tool === 'none'">
      <span
        v-for="h in HANDLES"
        :key="h"
        :class="['handle', `handle--${h}`]"
        :style="handlePos(h)"
        @pointerdown.stop="onHandleDown($event, h)"
      ></span>
    </template>

    <!-- 尺寸胶囊 -->
    <div v-if="box" class="pills" :style="pillStyle">
      <span class="pill pill--size">{{ Math.round(box.w) }} × {{ Math.round(box.h) }} px</span>
      <span v-if="radius > 0" class="pill pill--tag">
        {{ t("shot.radius") }} {{ radius }}
      </span>
    </div>

    <!-- 样式条：仅在绘制类工具激活时出现（打码显示强度，其余显示颜色 / 粗细） -->
    <div v-if="box && isDrawTool" class="style-bar" :style="styleBarStyle" @pointerdown.stop>
      <template v-if="tool !== 'mosaic'">
        <button
          v-for="c in COLORS"
          :key="c"
          class="swatch"
          :class="{ on: color === c }"
          :style="{ background: c }"
          @click="color = c"
        ></button>
        <span class="tb-sep"></span>
        <!-- v1.3.0（P7-A1）：序号工具复用文字字号档位（作为徽标字号 size） -->
        <template v-if="tool === 'text' || tool === 'number'">
          <button
            v-for="s in TEXT_SIZES"
            :key="s"
            class="wbtn"
            :class="{ on: textSize === s }"
            @click="textSize = s"
          >{{ s }}</button>
        </template>
        <template v-else>
          <button
            v-for="w in WIDTHS"
            :key="w"
            class="wbtn"
            :class="{ on: strokeWidth === w }"
            @click="strokeWidth = w"
          >
            <span class="wdot" :style="{ width: `${w + 2}px`, height: `${w + 2}px` }"></span>
          </button>
        </template>
      </template>
      <template v-else>
        <span class="sb-label">{{ t("shot.strength") }}</span>
        <button
          v-for="s in STRENGTHS"
          :key="s.block"
          class="sbtn"
          :class="{ on: mosaicBlock === s.block }"
          @click="mosaicBlock = s.block"
        >
          {{ t(s.label) }}
        </button>
      </template>
    </div>

    <!-- QQ 式工具栏（长截图进行中隐藏：遮罩已穿透，交互都移到控制浮窗） -->
    <div v-if="box && !longshotActive" class="bar" :style="barStyle" @pointerdown.stop>
      <button class="tb" :class="{ on: tool === 'rect' }" :title="t('shot.toolRect')" @click="pick('rect')">
        <svg viewBox="0 0 20 20" width="18" height="18"><rect x="3.5" y="4.5" width="13" height="11" rx="1.5" /></svg>
      </button>
      <!-- v1.3.0（P7-A1）：椭圆标注 -->
      <button class="tb" :class="{ on: tool === 'ellipse' }" :title="t('shot.toolEllipse')" @click="pick('ellipse')">
        <svg viewBox="0 0 20 20" width="18" height="18"><ellipse cx="10" cy="10" rx="7.2" ry="5.2" /></svg>
      </button>
      <button class="tb" :class="{ on: tool === 'arrow' }" :title="t('shot.toolArrow')" @click="pick('arrow')">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M4 16L16 4M16 4h-6M16 4v6" /></svg>
      </button>
      <button class="tb" :class="{ on: tool === 'pen' }" :title="t('shot.toolPen')" @click="pick('pen')">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M4 16l1-4 8-8 3 3-8 8-4 1z" /></svg>
      </button>
      <button class="tb" :class="{ on: tool === 'mosaic' }" :title="t('shot.toolMosaic')" @click="pick('mosaic')">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M3 3h5v5H3zM12 3h5v5h-5zM3 12h5v5H3zM12 12h5v5h-5z" /></svg>
      </button>
      <button class="tb" :class="{ on: tool === 'text' }" :title="t('shot.toolText')" @click="pick('text')">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M4 5h12M10 5v11" /></svg>
      </button>
      <!-- v1.3.0（2026-12-28）：序号按钮换 lucide「list-ordered」通用编号列表造型——
           原自绘「圈内一竖一撇」用户反馈辨识度差；123+三横线是国际通用的序号符号 -->
      <button class="tb" :class="{ on: tool === 'number' }" :title="t('shot.toolNumber')" @click="pick('number')">
        <svg viewBox="0 0 24 24" width="18" height="18">
          <path d="M10 6h11M10 12h11M10 18h11" />
          <path d="M4 6h1v4M4 10h2M6 18H4c0-1 2-2 2-3s-1-1.5-2-1" />
        </svg>
      </button>
      <!-- v1.0.0 的「滑动截长图」按钮已随长图模式整体移除（v1.1.1，2026-10-17） -->
      <button
        class="tb"
        :class="{ on: activePanel === 'ocr', busy: ocrBusy }"
        :title="t('shot.ocr')"
        :disabled="selTooSmall"
        @click="runOcr"
      >
        <svg viewBox="0 0 20 20" width="18" height="18">
          <path d="M3 7V3h4M17 7V3h-4M3 13v4h4M17 13v4h-4" />
          <path d="M10 7L7.6 13M10 7l2.4 6M8.7 11.2h2.6" />
        </svg>
      </button>

      <span class="tb-sep"></span>
      <!-- v1.3.0（2026-12-28）：撤销按钮换 lucide「undo-2」标准回转箭头——用户反馈原自绘箭头辨识度差 -->
      <button class="tb" :disabled="ops.length === 0" :title="t('shot.undo')" @click="undo">
        <svg viewBox="0 0 24 24" width="18" height="18">
          <path d="M9 14 4 9l5-5" />
          <path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5 5.5 5.5 0 0 1-5.5 5.5H11" />
        </svg>
      </button>

      <span class="tb-sep"></span>
      <button class="tb" :title="t('shot.radius')" :class="{ on: activePanel === 'radius' }" @click="togglePanel('radius')">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M4 16V9a5 5 0 0 1 5-5h7" /></svg>
      </button>

      <span class="tb-sep"></span>
      <button class="tb" :title="t('shot.fullscreen')" @click="selectAll">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M4 8V4h4M16 12v4h-4M4 12v4h4M16 8V4h-4" /></svg>
      </button>
      <button class="tb" :title="t('shot.save')" :disabled="selTooSmall || committing" @click="commit(false, true)">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M10 3v9m0 0l-3.5-3.5M10 12l3.5-3.5M4 16h12" /></svg>
      </button>
      <button class="tb" :title="t('shot.copy')" :disabled="selTooSmall || committing" @click="commit(true, false)">
        <svg viewBox="0 0 20 20" width="18" height="18"><rect x="7.5" y="7.5" width="9" height="9" rx="1.5" /><path d="M12.5 4.5h-8v9" /></svg>
      </button>
      <!-- v1.3.0（P7-A2）：钉在桌面（不写历史 / 不写剪贴板，只留一张置顶贴图） -->
      <button
        class="tb"
        :title="t('shot.pinToScreen')"
        :disabled="selTooSmall || committing || pinning"
        @click="pinToScreen"
      >
        <svg viewBox="0 0 20 20" width="18" height="18">
          <path d="M12.5 4l4 4-2.4.7-2.5 2.5.7 3-1 1-2.6-2.6-4.2 4.2" />
          <path d="M9.9 11.6L7.2 8.9l1-1 3-.7" />
        </svg>
      </button>
      <!-- v1.3.4：滚动截长图（lucide「gallery-vertical-end」——堆叠长图语义，
           与撤销按钮同用 24 viewBox；进入后遮罩穿透 + 控制浮窗接管交互） -->
      <button
        class="tb"
        :title="t('shot.longshotBtn')"
        :disabled="selTooSmall || committing || pinning"
        @click="startLongshot"
      >
        <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M18 7h1a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1h-1" />
          <path d="M2 7h1a1 1 0 0 0 1-1V5a1 1 0 0 1 1-1h4" />
          <path d="M2 14h1a1 1 0 0 0 1-1v-1" />
          <path d="M8 2v2a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1V2a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1Z" />
          <path d="M6 21h12a1 1 0 0 0 1-1v-5a1 1 0 0 0-1-1H6a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z" />
        </svg>
      </button>
      <button class="tb tb--cancel" :title="t('shot.cancel')" @click="cancel">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M6 6l8 8M14 6l-8 8" /></svg>
      </button>
      <button class="tb tb--ok" :title="t('shot.confirm')" :disabled="selTooSmall || committing" @click="commit(true, autoSave)">
        <svg viewBox="0 0 20 20" width="18" height="18"><path d="M5 10.5l3.5 3.5L15 6.5" /></svg>
      </button>
    </div>

    <div v-if="commitError" class="commit-error" role="alert" @pointerdown.stop>{{ commitError }}</div>

    <!-- v1.3.4：长截图进行中横幅（穿透模式下遮罩窗只剩这块纯展示，交互在控制浮窗） -->
    <div v-if="longshotActive" class="ls-banner" role="status">
      <span class="ls-banner-title">{{ t("shot.longshotTitle") }}</span>
      <span class="ls-banner-progress">
        <template v-if="longshotHeight > 0">
          {{ t("shot.longshotProgress", { n: longshotFrames, h: longshotHeight }) }}
        </template>
        <template v-else>{{ t("shot.longshotWaiting") }}</template>
      </span>
    </div>

    <!-- 圆角浮层（v1.2.2：投影开关已移除，只留圆角滑杆） -->
    <div v-if="box && activePanel === 'radius'" class="panel" :style="panelStyle" @pointerdown.stop>
      <div class="panel-row">
        <span class="pill-label">{{ t("shot.radius") }}</span>
        <input v-model.number="radius" class="radius" type="range" min="0" max="40" step="2" />
        <span class="pill-num">{{ radius }}</span>
      </div>
    </div>

    <!-- 取字结果（本地离线 OCR，不联网、不上传） -->
    <div
      v-if="box && activePanel === 'ocr'"
      class="panel panel--ocr"
      :style="ocrPanelStyle"
      @pointerdown.stop
    >
      <div class="ocr-head">
        <span class="pill-label">{{ t("shot.ocr") }}</span>
        <span
          v-if="ocrBadge"
          class="ocr-lang"
          :class="{ 'ocr-lang--enh': ocrEngine === 'enhanced' }"
        >{{ ocrBadge }}</span>
        <span v-if="ocrStale" class="ocr-lang ocr-lang--warn">{{ t("shot.ocrStale") }}</span>
      </div>
      <p v-if="ocrBusy" class="ocr-hint">{{ t("shot.ocrBusy") }}</p>
      <p v-else-if="ocrErr" class="ocr-hint ocr-hint--err">{{ ocrErr }}</p>
      <textarea
        v-else
        class="ocr-text"
        readonly
        spellcheck="false"
        :value="ocrText"
      ></textarea>
      <div class="ocr-actions">
        <button class="mini" :disabled="ocrBusy || !ocrText || ocrStale" @click="copyOcr">
          {{ ocrCopied ? t("shot.ocrCopied") : t("shot.ocrCopy") }}
        </button>
        <button class="mini mini--ghost" @click="activePanel = null">{{ t("shot.close") }}</button>
      </div>
    </div>

    <!-- 文字输入（就地编辑，Enter 提交 / Esc 取消） -->
    <input
      v-if="textEdit"
      ref="textEl"
      v-model="textValue"
      class="text-edit"
      :style="textStyle"
      :placeholder="t('shot.textPlaceholder')"
      @pointerdown.stop
      @keydown.stop="onTextKey"
      @blur="commitText"
    />

    <!-- 提示条（未框选时） -->
    <div v-if="!box" class="hint">{{ t("shot.hint") }}</div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { listen } from "@tauri-apps/api/event";
import { screenshot } from "../api/screenshot";
import type { CaptureReadyPayload, OcrEngineKind } from "../types";
import { log } from "@/lib/logger";

const { t } = useI18n();

interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

/**
 * 标注操作（坐标一律是「窗口内 CSS 像素」，导出时再按 k 放大）。
 * v1.3.0（P7-A1）：`rect` 联合 `ellipse`（同构：拖拽创建 / 移动 / 撤销复用）；
 * 新增 `number`（x/y 为徽标圆心，`n` 为编号，`size` 为数字字号）。
 */
type Op =
  | { k: "rect" | "ellipse"; x: number; y: number; w: number; h: number; color: string; width: number }
  | { k: "arrow"; x1: number; y1: number; x2: number; y2: number; color: string; width: number }
  | { k: "pen"; pts: number[][]; color: string; width: number }
  | { k: "mosaic"; x: number; y: number; w: number; h: number; block: number }
  | { k: "text"; x: number; y: number; text: string; size: number; color: string }
  | { k: "number"; x: number; y: number; n: number; color: string; size: number };

type Tool = "none" | "rect" | "ellipse" | "arrow" | "pen" | "mosaic" | "text" | "number";
type Handle = "nw" | "n" | "ne" | "e" | "se" | "s" | "sw" | "w";

type Drag =
  | { kind: "new"; sx: number; sy: number }
  | { kind: "move"; sx: number; sy: number; from: Box }
  | { kind: "resize"; handle: Handle; sx: number; sy: number; from: Box }
  | { kind: "draw"; sx: number; sy: number; op: Op }
  | { kind: "text-move"; index: number; sx: number; sy: number; from: Op }
  | { kind: "number-move"; index: number; sx: number; sy: number; from: Op }
  | null;

const HANDLES: Handle[] = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];
const COLORS = ["#ef4444", "#f59e0b", "#22c55e", "#2f6bff", "#111827", "#ffffff"];
const WIDTHS = [2, 4, 7];
const TEXT_SIZES = [16, 20, 28];
const STRENGTHS = [
  { block: 8, label: "shot.strengthWeak" },
  { block: 14, label: "shot.strengthMedium" },
  { block: 24, label: "shot.strengthStrong" },
] as const;
/** 判定为「拖拽框选」的最小位移（小于此值视为单击 → 全屏） */
const DRAG_MIN = 4;
/** 标注数量上限（防止误操作堆出上千条） */
const MAX_OPS = 300;

const meta = ref<CaptureReadyPayload | null>(null);
const imgUrl = ref("");
const box = ref<Box | null>(null);
const ops = ref<Op[]>([]);
const draft = ref<Op | null>(null);
const tool = ref<Tool>("none");
const color = ref(COLORS[0]);
const strokeWidth = ref(4);
const mosaicBlock = ref(14);
const radius = ref(8);
// v1.2.2：`shadow` 状态已移除（截图投影功能整体下线，导出恒为无投影）
const autoSave = ref(false);
const activePanel = ref<"radius" | "ocr" | null>(null);
const textEdit = ref<{ x: number; y: number } | null>(null);
const textValue = ref("");
/** 取字（本地离线 OCR）：忙碌态 / 结果 / 错误 / 生效语言 / 引擎 / 行数 / 已复制提示 / 选区变更后结果过期 */
const ocrBusy = ref(false);
const ocrText = ref("");
const ocrErr = ref("");
const ocrLang = ref("");
/** 本次真正生效的引擎（v0.9.0）。空串 = 还没取过字 */
const ocrEngine = ref<OcrEngineKind | "">("");
/** 增强引擎识别出的行数（标准引擎只有整段文本，恒 0） */
const ocrLines = ref(0);
const ocrCopied = ref(false);
const ocrStale = ref(false);
let ocrRequestSeq = 0;

/**
 * 面板头部的引擎徽标：
 * - 标准引擎 → 显示系统给的语言标签（zh-Hans-CN 这类）
 * - 增强引擎 → 显示「本地增强引擎 · N 行」（语言标签 `ch` 对用户没意义，行数才有）
 */
const ocrBadge = computed(() => {
  if (ocrEngine.value === "enhanced") {
    return ocrLines.value > 0
      ? `${t("shot.ocrEngineEnhanced")} · ${t("shot.ocrLines", { n: ocrLines.value })}`
      : t("shot.ocrEngineEnhanced");
  }
  return ocrLang.value;
});
const textSize = ref(20);
/** 拖动中的文字标注索引（-1 = 无）；光标与重绘排除用 */
const textDragIndex = ref(-1);
/** 「文字」工具下指针是否悬在已敲定文字上（命中框反馈：grab 光标） */
const textHover = ref(false);
const vw = ref(window.innerWidth);
const vh = ref(window.innerHeight);

/**
 * 选区坐标系的宽高（CSS 像素），**以 payload 的逻辑尺寸为准**。
 *
 * v1.2.11（P0）：`vw/vh` 来自 `window.innerWidth`，窗口刚 `set_size` 完时
 * WebView 可能尚未重排，读到的还是创建时的 800×600。而 Rust 已经把
 * 「这轮截图的真实逻辑尺寸」算好了放在 payload 里（`width` / `height`，
 * 由 `physical_width / scale_factor` 派生），与重排时机无关。
 *
 * 所有**选区绘制 / 边界 clamp / 全选**都必须走这两个值，否则
 * 「全选只有半屏」「拖到右下角就拖不动」会重现。
 * `vw/vh` 仅保留给 `sync()` 与极端兜底（payload 缺失时）。
 */
const cw = computed(() => {
  const m = meta.value;
  if (m && m.width > 0) return m.width;
  return vw.value;
});
const ch = computed(() => {
  const m = meta.value;
  if (m && m.height > 0) return m.height;
  return vh.value;
});

const annoEl = ref<HTMLCanvasElement | null>(null);
const textEl = ref<HTMLInputElement | null>(null);
/** 离屏背景层：只画一次整屏图，供马赛克 / 模糊取样（保证重绘结果稳定） */
let base: HTMLCanvasElement | null = null;

let drag: Drag = null;
let unlisten: (() => void) | null = null;
// v1.3.4：长截图事件监听的解除句柄（onBeforeUnmount 统一清理）
let unlistenLongshotProgress: (() => void) | null = null;
let unlistenLongshotDone: (() => void) | null = null;
let unlistenLongshotExited: (() => void) | null = null;
let unlistenLongshotMode: (() => void) | null = null;

/**
 * 最近一轮**已开启**的截图序号（v1.2.11 整改 0.2；取代原先的 `sessionStarted` 布尔值）。
 *
 * 为什么布尔值不够：`capture-ready` 事件与「主动拉取」是两条独立入口，首轮
 * 事件常因 WebView 尚未注册监听而丢失，需要拉取补上 —— 这层去重布尔值做得到。
 * 但**遮罩窗开着时再按一次快捷键同样是受支持的路径**（后端会先藏旧遮罩、
 * 重抓一帧、把 `state.frame` 换成新图，见 Rust 侧 `SELF_OVERLAY_LABELS` 注释）。
 * 此时布尔值仍为 `true` → 新一轮载荷被当成重复投递吞掉 → 界面继续显示**旧冻结帧**，
 * 而取字 / 导出裁的是 Rust 手里那张**新图**：用户框的是上一秒的画面，出来的
 * 是这一秒的内容。序号能区分这两件事：相等/更小 = 重复投递，更大 = 新的一轮。
 *
 * 初值 0：真实轮次从 1 起，永远不会撞上。
 */
let lastSessionSeq = 0;

/**
 * 会话代际。每次 `startSession` / `endSession` 递增，用于让**上一轮未完成的
 * 异步链**（`getConfig` / `frame` 等 await）在回来时发现「我已经过期」而提前返回。
 *
 * 不加这个会出现：用户按 Esc 取消（`endSession`）后，上一轮的 `screenshot.frame()`
 * 才返回，把整屏图写进已重置的界面 —— 表现为「取消后画面闪一下」。
 */
let sessionGeneration = 0;

/**
 * 本轮结束：递增代际，让上一轮在途的异步链作废。
 *
 * ⚠️ 这里**不回退** `lastSessionSeq`：序号是后端全局递增的，回退反而会让
 * 一份已经消费过的载荷被重复消费（事件与拉取双入口）。下一轮的序号必然大于它。
 */
function endSession() {
  sessionGeneration++;
}

const clamp = (v: number, min: number, max: number) => Math.min(Math.max(v, min), max);

/**
 * CSS 像素 → canvas 物理像素的比例。
 *
 * v1.2.11（P0）：**优先用 payload 的 `scale_factor`，不再反推**。
 *
 * 旧实现是 `physical_width / vw`，而 `vw` 来自 `window.innerWidth`。
 * 窗口刚被 `set_size` 调整过时，WebView 可能还没重排，`vw` 仍是旧值
 * → `k` 偏大或偏小 → 选区裁剪与标注坐标整体缩放错误（真机「首次半屏」）。
 *
 * `scale_factor` 是 Rust 侧抓屏时确定的**权威值**（SCK 的 point_pixel_scale /
 * xcap 的 scale_factor），与窗口何时重排无关，因此永远自洽。
 * 只有在 payload 缺失（极端兜底）时才退回按窗口宽度反推。
 */
const k = computed(() => {
  const m = meta.value;
  if (!m) return 1;
  if (m.scale_factor && m.scale_factor > 0) return m.scale_factor;
  if (vw.value <= 0) return 1;
  return m.physical_width / vw.value;
});

const isDrawTool = computed(() => tool.value !== "none");

/**
 * 选区是否小到没有意义（物理像素不足 1px）。
 * v0.9.2：框选过程中 `box` 会短暂为 0×0，此时工具栏已渲染（v-if="box"），
 * 取字 / 导出都无意义 → 用这个标记禁用对应按钮，并在 runOcr 里再兜一层。
 */
const selTooSmall = computed(() => {
  const b = box.value;
  if (!b) return true;
  const s = k.value;
  return Math.round(b.w * s) < 1 || Math.round(b.h * s) < 1;
});

const selStyle = computed(() => {
  const b = box.value!;
  return { left: `${b.x}px`, top: `${b.y}px`, width: `${b.w}px`, height: `${b.h}px`, borderRadius: `${radius.value}px` };
});

/** 压暗层：一个与选区同形（含圆角）的洞，外扩大 shadow 把四周压暗 */
const holeStyle = computed(() => {
  const b = box.value!;
  return {
    left: `${b.x}px`,
    top: `${b.y}px`,
    width: `${b.w}px`,
    height: `${b.h}px`,
    borderRadius: `${radius.value}px`,
  };
});

function handlePos(h: Handle) {
  const b = box.value!;
  const cx = b.x + b.w / 2;
  const cy = b.y + b.h / 2;
  const map: Record<Handle, [number, number]> = {
    nw: [b.x, b.y],
    n: [cx, b.y],
    ne: [b.x + b.w, b.y],
    e: [b.x + b.w, cy],
    se: [b.x + b.w, b.y + b.h],
    s: [cx, b.y + b.h],
    sw: [b.x, b.y + b.h],
    w: [b.x, cy],
  };
  const [x, y] = map[h];
  return { left: `${x}px`, top: `${y}px` };
}

// 工具条/胶囊尽量贴在选区外侧；贴不下就翻到另一侧
// ⚠️ v1.2.11：边界一律用 cw/ch（payload 权威尺寸），不用 vw/vh —— 后者可能滞后。
const pillStyle = computed(() => {
  const b = box.value!;
  const top = b.y >= 40 ? b.y - 36 : Math.min(b.y + b.h + 10, ch.value - 36);
  return { left: `${clamp(b.x, 8, Math.max(8, cw.value - 260))}px`, top: `${top}px` };
});

const barTop = computed(() => {
  const b = box.value!;
  const below = b.y + b.h + 12;
  return below + 46 <= ch.value ? below : Math.max(8, b.y - 58);
});

const barStyle = computed(() => {
  const b = box.value!;
  const center = clamp(b.x + b.w / 2, 240, Math.max(240, cw.value - 240));
  return { left: `${center}px`, top: `${barTop.value}px`, transform: "translateX(-50%)" };
});

const styleBarStyle = computed(() => {
  const b = box.value!;
  const center = clamp(b.x + b.w / 2, 200, Math.max(200, cw.value - 200));
  const up = barTop.value >= 44;
  return {
    left: `${center}px`,
    top: `${up ? barTop.value - 42 : barTop.value + 46}px`,
    transform: "translateX(-50%)",
  };
});

const panelStyle = computed(() => {
  const b = box.value!;
  const center = clamp(b.x + b.w / 2, 140, Math.max(140, cw.value - 140));
  const up = barTop.value >= 44;
  return {
    left: `${center}px`,
    top: `${up ? barTop.value - 104 : barTop.value + 46}px`,
    transform: "translateX(-50%)",
  };
});

/** 取字面板比圆角面板高得多，单独算落点：优先放工具栏下方，放不下才翻到上方 */
const ocrPanelStyle = computed(() => {
  const b = box.value!;
  const center = clamp(b.x + b.w / 2, 190, Math.max(190, cw.value - 190));
  const panelH = 214;
  const below = barTop.value + 46;
  const top = below + panelH <= ch.value ? below : Math.max(8, barTop.value - panelH - 6);
  return { left: `${center}px`, top: `${top}px`, transform: "translateX(-50%)" };
});

const textStyle = computed(() => {
  if (!textEdit.value) return {};
  return {
    left: `${textEdit.value.x}px`,
    top: `${textEdit.value.y}px`,
    color: color.value,
    fontSize: `${textSize.value}px`,
  };
});

// ===== canvas 绘制 =====

function roundRectPath(g: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  const rr = Math.max(0, Math.min(r, w / 2, h / 2));
  g.beginPath();
  g.moveTo(x + rr, y);
  g.lineTo(x + w - rr, y);
  g.arcTo(x + w, y, x + w, y + rr, rr);
  g.lineTo(x + w, y + h - rr);
  g.arcTo(x + w, y + h, x + w - rr, y + h, rr);
  g.lineTo(x + rr, y + h);
  g.arcTo(x, y + h, x, y + h - rr, rr);
  g.lineTo(x, y + rr);
  g.arcTo(x, y, x + rr, y, rr);
  g.closePath();
}

/**
 * 把一组标注画到 ctx 上。
 * @param s    CSS 像素 → 目标画布像素的比例
 * @param offX/offY  目标画布坐标偏移（预览为 0；导出时把选区左上角搬到留白之后）
 */
/** 文字 / 序号共用的字体栈（与文字标注同栈，保证测量与绘制一致） */
const SHOT_FONT_STACK = '-apple-system, "Segoe UI", "Microsoft YaHei", sans-serif';

/**
 * v1.3.0（P7-A1）：序号徽标半径（CSS 像素）。绘制与命中检测共用同一函数。
 * 单数字取 `size * 0.75`；两位数及以上按实测文本宽度加宽，避免 10、100 溢出圆外。
 * ⚠️ 会改写 `g.font`（按 `op.size` 原始尺度测量），调用方随后需自行重设缩放后的字体。
 */
function numberRadius(g: CanvasRenderingContext2D, op: Extract<Op, { k: "number" }>): number {
  g.font = `700 ${op.size}px ${SHOT_FONT_STACK}`;
  const tw = g.measureText(String(op.n)).width;
  return Math.max(op.size * 0.75, tw / 2 + op.size * 0.28);
}

/**
 * v1.3.0（P7-A1）：序号数字颜色 —— 按徽标底色的 WCAG 相对亮度在深 / 浅之间二选一，
 * 保证现有 6 个取色上都可读（阈值 0.22 时 #2f6bff 仍取白字、#f59e0b / #22c55e 取深字）。
 */
function numberTextColor(bg: string): string {
  const m = /^#?([0-9a-f]{6})$/i.exec(bg.trim());
  if (!m) return "#ffffff";
  const n = parseInt(m[1], 16);
  const linear = (v: number) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  const lum =
    0.2126 * linear((n >> 16) & 255) +
    0.7152 * linear((n >> 8) & 255) +
    0.0722 * linear(n & 255);
  return lum > 0.22 ? "#111827" : "#ffffff";
}

function paintOps(g: CanvasRenderingContext2D, s: number, offX: number, offY: number, list: Op[]) {
  g.lineJoin = "round";
  g.lineCap = "round";
  for (const op of list) {
    switch (op.k) {
      case "rect":
      case "ellipse": {
        g.strokeStyle = op.color;
        g.lineWidth = op.width * s;
        if (op.k === "rect") {
          g.strokeRect(op.x * s + offX, op.y * s + offY, op.w * s, op.h * s);
        } else {
          // v1.3.0（P7-A1）：椭圆以内接矩形 (x,y,w,h) 描述，与矩形共用拖拽 / 移动 / 撤销
          const rx = (op.w * s) / 2;
          const ry = (op.h * s) / 2;
          if (rx <= 0 || ry <= 0) break;
          g.beginPath();
          g.ellipse(op.x * s + offX + rx, op.y * s + offY + ry, rx, ry, 0, 0, Math.PI * 2);
          g.stroke();
        }
        break;
      }
      case "arrow": {
        const x1 = op.x1 * s + offX;
        const y1 = op.y1 * s + offY;
        const x2 = op.x2 * s + offX;
        const y2 = op.y2 * s + offY;
        const lw = Math.max(1, op.width * s);
        g.strokeStyle = op.color;
        g.lineWidth = lw;
        g.beginPath();
        g.moveTo(x1, y1);
        g.lineTo(x2, y2);
        g.stroke();
        const ang = Math.atan2(y2 - y1, x2 - x1);
        const head = Math.max(lw * 4, 10 * s);
        g.fillStyle = op.color;
        g.beginPath();
        g.moveTo(x2, y2);
        g.lineTo(x2 - head * Math.cos(ang - Math.PI / 7), y2 - head * Math.sin(ang - Math.PI / 7));
        g.lineTo(x2 - head * Math.cos(ang + Math.PI / 7), y2 - head * Math.sin(ang + Math.PI / 7));
        g.closePath();
        g.fill();
        break;
      }
      case "pen": {
        if (op.pts.length < 2) break;
        g.strokeStyle = op.color;
        g.lineWidth = Math.max(1, op.width * s);
        g.beginPath();
        g.moveTo(op.pts[0][0] * s + offX, op.pts[0][1] * s + offY);
        for (let i = 1; i < op.pts.length; i++) {
          g.lineTo(op.pts[i][0] * s + offX, op.pts[i][1] * s + offY);
        }
        g.stroke();
        break;
      }
      case "mosaic": {
        if (!base) break;
        const dx = op.x * s + offX;
        const dy = op.y * s + offY;
        const dw = Math.max(1, op.w * s);
        const dh = Math.max(1, op.h * s);
        const block = Math.max(1, Math.round(op.block * s));
        const bw = Math.max(1, Math.round(dw / block));
        const bh = Math.max(1, Math.round(dh / block));
        // 全局复用一张 scratch 画布；尺寸变化时重新分配并清空
        if (!scratch) scratch = document.createElement("canvas");
        if (scratch.width !== bw || scratch.height !== bh) {
          scratch.width = bw;
          scratch.height = bh;
        } else {
          scratch.getContext("2d")?.clearRect(0, 0, bw, bh);
        }
        const tg = scratch.getContext("2d");
        if (!tg) break;
        // 最近邻缩放 → 硬边马赛克块（开插值就变成「模糊」，那是另一种效果）
        tg.imageSmoothingEnabled = false;
        // 从「纯背景层」取样（不含先前标注），保证每次重绘结果一致
        tg.drawImage(base, op.x * s, op.y * s, dw, dh, 0, 0, bw, bh);
        g.imageSmoothingEnabled = false;
        g.drawImage(scratch, 0, 0, bw, bh, dx, dy, dw, dh);
        g.imageSmoothingEnabled = true;
        break;
      }
      case "text": {
        g.font = `600 ${op.size * s}px -apple-system, "Segoe UI", "Microsoft YaHei", sans-serif`;
        g.fillStyle = op.color;
        g.textBaseline = "top";
        g.fillText(op.text, op.x * s + offX, op.y * s + offY);
        break;
      }
      case "number": {
        // v1.3.0（P7-A1）：序号徽标 —— 实心圆 + 居中数字，随 s 等比缩放（预览 / 导出同源）
        g.save();
        const cx = op.x * s + offX;
        const cy = op.y * s + offY;
        const r = Math.max(1, numberRadius(g, op) * s);
        g.fillStyle = op.color;
        g.beginPath();
        g.arc(cx, cy, r, 0, Math.PI * 2);
        g.fill();
        g.fillStyle = numberTextColor(op.color);
        g.font = `700 ${Math.max(1, op.size * s)}px ${SHOT_FONT_STACK}`;
        g.textAlign = "center";
        g.textBaseline = "middle";
        // middle 基线把数字排在圆心略偏下，上提 0.05em 做视觉居中
        g.fillText(String(op.n), cx, cy - op.size * s * 0.05);
        g.restore();
        break;
      }
    }
  }
}

/**
 * 马赛克取样用的临时画布。**全局复用一张**——原实现每次 `paintOps` 都
 * `document.createElement("canvas")`，拖动时每帧新建+丢弃一张带 GPU 后端的画布，
 * 是明显的 GC / 显存抖动源。
 */
let scratch: HTMLCanvasElement | null = null;

function redraw() {
  const c = annoEl.value;
  if (!c) return;
  const g = c.getContext("2d");
  if (!g) return;
  const b = box.value;
  const list = draft.value ? [...ops.value, draft.value] : ops.value;
  g.setTransform(1, 0, 0, 1, 0, 0);
  g.clearRect(0, 0, c.width, c.height);
  // 没框选、或一条标注都还没画时直接收工：
  // 省掉一次全幅 `roundRectPath + clip()` 的路径栅格化（1920×1080 ≈ 2M 像素）
  if (!b || list.length === 0) return;
  const s = k.value;
  g.save();
  roundRectPath(g, b.x * s, b.y * s, b.w * s, b.h * s, radius.value * s);
  g.clip();
  paintOps(g, s, 0, 0, list);
  g.restore();
}

/**
 * 重绘调度器：**按帧合并**。
 *
 * 拖动时 `pointermove` 在高刷屏 / 高回报率鼠标 / 手写笔下能到 500–1000 Hz，
 * 而每次 `box` / `draft` 变化都会触发重绘 —— 一次全幅 `clearRect`(2M px) + `clip()` + 重放全部标注。
 * 逐事件重绘等于每秒做上千次全屏合成，必然掉帧。
 * 这里只「标脏」，真正的重绘交给 `requestAnimationFrame`，一帧最多一次。
 */
let redrawRaf = 0;

function scheduleRedraw() {
  if (redrawRaf) return; // 本帧已排队
  redrawRaf = requestAnimationFrame(() => {
    redrawRaf = 0;
    redraw();
  });
}

// 不再用 `deep: true`：box / draft / ops 每次变更都是**整体替换**（`xxx.value = {...}` / `[...]`），
// 引用比较足够；开 deep 会在每个 pointermove 上多走一遍深度遍历。
watch([box, radius, ops, draft], scheduleRedraw);

async function loadBase(url: string) {
  const myGen = sessionGeneration;
  const currentMeta = meta.value;
  if (!currentMeta || !url) return;
  const nextBase = await new Promise<HTMLCanvasElement | null>((resolve) => {
    const im = new Image();
    im.onload = () => {
      const c = document.createElement("canvas");
      c.width = im.naturalWidth;
      c.height = im.naturalHeight;
      c.getContext("2d")?.drawImage(im, 0, 0);
      resolve(c);
    };
    im.onerror = () => resolve(null);
    im.src = url;
  });
  if (myGen !== sessionGeneration || meta.value !== currentMeta) return;
  base = nextBase;
  redraw();
}

// ===== 指针交互 =====

function localPoint(e: PointerEvent) {
  return { x: e.clientX, y: e.clientY };
}

function inBox(p: { x: number; y: number }) {
  const b = box.value;
  return !!b && p.x >= b.x && p.x <= b.x + b.w && p.y >= b.y && p.y <= b.y + b.h;
}

/**
 * 文字标注命中检测（v0.9.8：敲定后的文字要能再选中拖动）。
 * 倒序遍历（最上层优先）；包围盒 = fillText 起点 + measureText 宽 × 字高。
 * 与绘制同源：`600 ${size}px -apple-system, ...`，保证测量与显示逐像素一致。
 * 返回 ops 里的下标，未命中返回 -1。
 */
function hitTextOp(p: { x: number; y: number }): number {
  const c = annoEl.value;
  if (!c) return -1;
  const g = c.getContext("2d");
  if (!g) return -1;
  for (let i = ops.value.length - 1; i >= 0; i--) {
    const op = ops.value[i];
    if (op.k !== "text") continue;
    g.font = `600 ${op.size}px -apple-system, "Segoe UI", "Microsoft YaHei", sans-serif`;
    const w = g.measureText(op.text).width;
    const h = op.size * 1.3; // 与 textBaseline=top 的字形实际占高对齐（含下延部）
    if (p.x >= op.x && p.x <= op.x + w && p.y >= op.y && p.y <= op.y + h) {
      return i;
    }
  }
  return -1;
}

/**
 * v1.3.0（P7-A1）：序号徽标命中检测（倒序取最上层）。
 * 圆形命中：半径与绘制同源（`numberRadius`）+ 2px 点击容差；返回 ops 下标，未命中 -1。
 */
function hitNumberOp(p: { x: number; y: number }): number {
  const g = annoEl.value?.getContext("2d");
  for (let i = ops.value.length - 1; i >= 0; i--) {
    const op = ops.value[i];
    if (op.k !== "number") continue;
    const r = (g ? numberRadius(g, op) : op.size * 0.75) + 2;
    const dx = p.x - op.x;
    const dy = p.y - op.y;
    if (dx * dx + dy * dy <= r * r) return i;
  }
  return -1;
}

function onDown(e: PointerEvent) {
  if (e.button !== 0) return;
  const p = localPoint(e);
  (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
  activePanel.value = null;

  if (textEdit.value) {
    // 点击别处 → 先提交正在输入的文字
    void commitText();
  }

  if (tool.value === "text") {
    if (!inBox(p)) return;
    // v0.9.8：先做命中检测 —— 点到已敲定的文字 = 拖动它（倒序取最上层）；
    // 未命中才走「点空白新建」。修复「文字敲定后无法再次移动」。
    const hit = hitTextOp(p);
    if (hit >= 0) {
      const op = ops.value[hit];
      if (op.k === "text") {
        drag = { kind: "text-move", index: hit, sx: p.x, sy: p.y, from: { ...op } };
        textDragIndex.value = hit;
        return;
      }
    }
    // 掐掉 pointerdown 的默认行为：否则浏览器会在同一轮里把焦点挪到 body，
    // 让 nextTick 刚聚焦的输入框立刻 blur → commitText（空文本）→ 编辑器凭空消失。
    e.preventDefault();
    textEdit.value = { ...p };
    textValue.value = "";
    void nextTick(() => textEl.value?.focus());
    return;
  }

  if (tool.value === "number") {
    // v1.3.0（P7-A1）：先命中已落下的序号 = 整枚拖动；未命中才落新序号
    if (!inBox(p)) return;
    const hit = hitNumberOp(p);
    if (hit >= 0) {
      const op = ops.value[hit];
      if (op.k === "number") {
        drag = { kind: "number-move", index: hit, sx: p.x, sy: p.y, from: { ...op } };
        return;
      }
    }
    if (ops.value.length >= MAX_OPS) return;
    // n = 当前序号型 op 数 + 1：撤销直接裁掉最后一条 op，编号自动回退，不另存计数器
    const n = ops.value.reduce((acc, o) => acc + (o.k === "number" ? 1 : 0), 0) + 1;
    const placed: Op = {
      k: "number",
      x: clamp(p.x, 0, cw.value),
      y: clamp(p.y, 0, ch.value),
      n,
      color: color.value,
      size: textSize.value,
    };
    ops.value = [...ops.value, placed];
    return;
  }

  if (tool.value !== "none") {
    if (!inBox(p)) return;
    const op = beginOp(tool.value, p);
    if (!op) return;
    drag = { kind: "draw", sx: p.x, sy: p.y, op };
    draft.value = op;
    return;
  }

  if (box.value && inBox(p)) {
    drag = { kind: "move", sx: p.x, sy: p.y, from: { ...box.value } };
    return;
  }
  drag = { kind: "new", sx: p.x, sy: p.y };
  box.value = { x: p.x, y: p.y, w: 0, h: 0 };
}

function beginOp(toolName: Tool, p: { x: number; y: number }): Op | null {
  switch (toolName) {
    case "rect":
      return { k: "rect", x: p.x, y: p.y, w: 0, h: 0, color: color.value, width: strokeWidth.value };
    case "ellipse":
      return { k: "ellipse", x: p.x, y: p.y, w: 0, h: 0, color: color.value, width: strokeWidth.value };
    case "arrow":
      return { k: "arrow", x1: p.x, y1: p.y, x2: p.x, y2: p.y, color: color.value, width: strokeWidth.value };
    case "pen":
      return { k: "pen", pts: [[p.x, p.y]], color: color.value, width: strokeWidth.value };
    case "mosaic":
      return { k: "mosaic", x: p.x, y: p.y, w: 0, h: 0, block: mosaicBlock.value };
    default:
      return null;
  }
}

function onMove(e: PointerEvent) {
  // 文字工具下的悬停反馈：指针压在已敲定文字上 → grab 光标（无拖拽时也要给）
  if (!drag && tool.value === "text") {
    textHover.value = hitTextOp(localPoint(e)) >= 0;
  }
  if (!drag) return;
  const p = localPoint(e);
  if (drag.kind === "new") {
    box.value = {
      x: Math.min(drag.sx, p.x),
      y: Math.min(drag.sy, p.y),
      w: Math.abs(p.x - drag.sx),
      h: Math.abs(p.y - drag.sy),
    };
    return;
  }
  if (drag.kind === "text-move") {
    // v0.9.8：拖动已敲定的文字 —— 原 op 摘出、按指针位移改坐标后放回原层。
    // 用 splice 原位替换（不是 filter+push），保持 z 序与撤销语义不漂移。
    const op = drag.from;
    if (op.k !== "text") return;
    const nx = clamp(op.x + (p.x - drag.sx), 0, cw.value);
    const ny = clamp(op.y + (p.y - drag.sy), 0, ch.value);
    const moved: Op = { ...op, x: nx, y: ny };
    const list = [...ops.value];
    list[drag.index] = moved;
    ops.value = list;
    return;
  }
  if (drag.kind === "number-move") {
    // v1.3.0（P7-A1）：拖动已落下的序号（整枚移动，原位替换保持 z 序与撤销语义）
    const op = drag.from;
    if (op.k !== "number") return;
    const nx = clamp(op.x + (p.x - drag.sx), 0, cw.value);
    const ny = clamp(op.y + (p.y - drag.sy), 0, ch.value);
    const list = [...ops.value];
    list[drag.index] = { ...op, x: nx, y: ny };
    ops.value = list;
    return;
  }
  if (drag.kind === "move") {
    const nx = clamp(drag.from.x + (p.x - drag.sx), 0, Math.max(0, cw.value - drag.from.w));
    const ny = clamp(drag.from.y + (p.y - drag.sy), 0, Math.max(0, ch.value - drag.from.h));
    box.value = { ...drag.from, x: nx, y: ny };
    return;
  }
  if (drag.kind === "resize") {
    box.value = resizeBox(drag.from, drag.handle, p.x - drag.sx, p.y - drag.sy);
    return;
  }
  // 绘制中
  const op = drag.op;
  if (op.k === "rect" || op.k === "ellipse" || op.k === "mosaic") {
    op.x = Math.min(drag.sx, p.x);
    op.y = Math.min(drag.sy, p.y);
    op.w = Math.abs(p.x - drag.sx);
    op.h = Math.abs(p.y - drag.sy);
  } else if (op.k === "arrow") {
    op.x2 = p.x;
    op.y2 = p.y;
  } else if (op.k === "pen") {
    const last = op.pts[op.pts.length - 1];
    if (Math.abs(p.x - last[0]) + Math.abs(p.y - last[1]) >= 2) op.pts.push([p.x, p.y]);
  }
  draft.value = { ...op };
}

function onUp() {
  if (!drag) return;
  const d = drag;
  drag = null;
  textDragIndex.value = -1;

  if (d.kind === "new") {
    const b = box.value;
    if (!b || b.w < DRAG_MIN || b.h < DRAG_MIN) {
      selectAll();
    } else {
      box.value = clampBox(b);
    }
    return;
  }
  if (d.kind === "draw") {
    const op = draft.value;
    draft.value = null;
    if (!op) return;
    const ok =
      (op.k === "rect" || op.k === "ellipse" || op.k === "mosaic") && op.w >= 3 && op.h >= 3
        ? true
        : op.k === "arrow"
          ? Math.abs(op.x2 - op.x1) >= 3 || Math.abs(op.y2 - op.y1) >= 3
          : op.k === "pen"
            ? op.pts.length >= 2
            : false;
    if (ok && ops.value.length < MAX_OPS) ops.value = [...ops.value, op];
    return;
  }
  if (d.kind === "resize" && box.value) {
    box.value = clampBox(box.value);
  }
}

function resizeBox(from: Box, handle: Handle, dx: number, dy: number): Box {
  let x1 = from.x;
  let y1 = from.y;
  let x2 = from.x + from.w;
  let y2 = from.y + from.h;
  if (handle.includes("w")) x1 = from.x + dx;
  if (handle.includes("e")) x2 = from.x + from.w + dx;
  if (handle.includes("n")) y1 = from.y + dy;
  if (handle.includes("s")) y2 = from.y + from.h + dy;
  if (x2 - x1 < DRAG_MIN) {
    if (handle.includes("w")) x1 = x2 - DRAG_MIN;
    else x2 = x1 + DRAG_MIN;
  }
  if (y2 - y1 < DRAG_MIN) {
    if (handle.includes("n")) y1 = y2 - DRAG_MIN;
    else y2 = y1 + DRAG_MIN;
  }
  return clampBox({ x: x1, y: y1, w: x2 - x1, h: y2 - y1 });
}

function clampBox(b: Box): Box {
  let { x, y, w, h } = b;
  // v1.2.11：边界用 cw/ch（payload 权威尺寸）。用 vw/vh 时，窗口刚 set_size 完
  // 而 WebView 尚未重排 → 上限停在旧值 → 选区被卡在半屏，拖不到右下角。
  w = clamp(w, DRAG_MIN, cw.value);
  h = clamp(h, DRAG_MIN, ch.value);
  x = clamp(x, 0, Math.max(0, cw.value - w));
  y = clamp(y, 0, Math.max(0, ch.value - h));
  return { x, y, w, h };
}

function onHandleDown(e: PointerEvent, h: Handle) {
  if (!box.value) return;
  (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
  drag = { kind: "resize", handle: h, sx: e.clientX, sy: e.clientY, from: { ...box.value } };
}

// ===== 文字 =====

async function commitText() {
  const at = textEdit.value;
  const v = textValue.value.trim();
  textEdit.value = null;
  textValue.value = "";
  if (!at || !v) return;
  if (ops.value.length >= MAX_OPS) return;
  ops.value = [...ops.value, { k: "text", x: at.x, y: at.y, text: v, size: textSize.value, color: color.value }];
}

function onTextKey(e: KeyboardEvent) {
  if (e.key === "Enter") {
    e.preventDefault();
    void commitText();
  } else if (e.key === "Escape") {
    e.preventDefault();
    textEdit.value = null;
    textValue.value = "";
  }
}

// ===== 取字（本地离线 OCR）=====

function boxSignature(b: Box | null): string {
  return b ? `${b.x},${b.y},${b.w},${b.h}` : "";
}

/**
 * 对当前选区取字。
 *
 * 坐标先换成**物理像素**再交给 Rust —— 与导出合成共用同一个 `k`，
 * 保证「取字的范围」与「导出的范围」是同一块像素。
 * 整屏帧本就缓存在 Rust 侧，所以这里不传图，只传矩形。
 */
async function runOcr() {
  const b = box.value;
  // v0.9.2：选区过小时直接不发起（按钮已 disabled，这里再兜一层防误触）
  if (!b || ocrBusy.value || selTooSmall.value) return;
  const myGen = sessionGeneration;
  const myRequest = ++ocrRequestSeq;
  const selection = boxSignature(b);
  activePanel.value = "ocr";
  ocrBusy.value = true;
  ocrErr.value = "";
  ocrText.value = "";
  ocrCopied.value = false;
  ocrStale.value = false;
  // 引擎徽标也清掉：失败时必须显示的是错误原因，而不是上一次的引擎
  ocrEngine.value = "";
  ocrLines.value = 0;
  try {
    const s = k.value;
    const res = await screenshot.ocr(
      Math.round(b.x * s),
      Math.round(b.y * s),
      Math.max(1, Math.round(b.w * s)),
      Math.max(1, Math.round(b.h * s)),
    );
    if (myGen !== sessionGeneration || myRequest !== ocrRequestSeq || selection !== boxSignature(box.value)) return;
    ocrText.value = res.text.trim();
    ocrLang.value = res.language ?? "";
    ocrEngine.value = res.engine;
    ocrLines.value = res.lines;
    if (!ocrText.value) ocrErr.value = t("shot.ocrEmpty");
  } catch (err) {
    if (myGen === sessionGeneration && myRequest === ocrRequestSeq && selection === boxSignature(box.value)) {
      ocrErr.value = err instanceof Error ? err.message : String(err);
    }
  } finally {
    if (myRequest === ocrRequestSeq) ocrBusy.value = false;
  }
}

/** 复制取字结果（走 Rust 的 arboard，不依赖 WebView 的剪贴板权限） */
async function copyOcr() {
  if (!ocrText.value || ocrStale.value) return;
  try {
    await screenshot.copyText(ocrText.value);
    ocrCopied.value = true;
    window.setTimeout(() => (ocrCopied.value = false), 1600);
  } catch (err) {
    ocrErr.value = err instanceof Error ? err.message : String(err);
  }
}

/** 选区一变，之前取到的文字就对不上了 → 标记过期，免得用户复制走旧文本 */
watch(
  () => boxSignature(box.value),
  () => {
    if (activePanel.value === "ocr" && (ocrBusy.value || ocrText.value)) ocrStale.value = true;
  },
);

// ===== 工具 / 撤销 =====

function pick(name: Tool) {
  tool.value = tool.value === name ? "none" : name;
  activePanel.value = null;
}

// v1.1.1（2026-10-17）：滑动截长图模式已**整体移除**（模板按钮 + 面板 + 本脚本段）。
// 原因：遮罩窗是 always_on_top 置顶窗，它本身就是用户要滚动的那块屏幕的遮挡物，
// 用户无法滚动遮罩下方的目标页面 —— 换任何拼接算法都解决不了。若未来要重启，
// 必须先做「遮罩窗 set_ignore_cursor_events(true) + 控制 UI 移出遮罩窗」。

function togglePanel(name: "radius") {
  activePanel.value = activePanel.value === name ? null : name;
}

function undo() {
  if (ops.value.length === 0) return;
  ops.value = ops.value.slice(0, -1);
}

function selectAll() {
  tool.value = "none";
  activePanel.value = null;
  // v1.2.11（P0）：全选必须覆盖**整块屏幕**，用 payload 的权威尺寸。
  // 旧实现用 vw/vh（window.innerWidth），首次截图时 WebView 尚未按新尺寸重排，
  // 这里拿到的还是 800×600 之类的旧值 → 「全选只有半屏」，正是真机症状。
  box.value = { x: 0, y: 0, w: cw.value, h: ch.value };
}

// ===== 提交 / 取消 =====

/** 把选区 + 标注 + 圆角合成成一张无留白 PNG（data URL）。 */
function compose(): string | null {
  const b = box.value;
  if (!b || !base || !meta.value) return null;
  const s = k.value;
  const cw = Math.round(b.w * s);
  const ch = Math.round(b.h * s);
  if (cw < 1 || ch < 1) return null;
  const r = radius.value * s;

  const c = document.createElement("canvas");
  c.width = cw;
  c.height = ch;
  const g = c.getContext("2d");
  if (!g) return null;

  g.save();
  roundRectPath(g, 0, 0, cw, ch, r);
  g.clip();
  g.drawImage(base, Math.round(b.x * s), Math.round(b.y * s), cw, ch, 0, 0, cw, ch);
  paintOps(g, s, -Math.round(b.x * s), -Math.round(b.y * s), ops.value);
  g.restore();

  return c.toDataURL("image/png");
}

async function cancel() {
  const currentMeta = meta.value;
  const myGen = sessionGeneration;
  if (!currentMeta) return;
  const isCurrent = () => myGen === sessionGeneration && meta.value === currentMeta;

  try {
    // captureSeq 让 Rust 能识别并忽略迟到的旧取消；后端只在序号仍匹配时隐藏原生窗口。
    await screenshot.cancel(currentMeta.seq);
  } catch (err) {
    // 取消失败时保留当前现场，允许显式重试；旧请求不得污染新会话。
    if (isCurrent()) commitError.value = err instanceof Error ? err.message : String(err);
    return;
  }

  // 在途期间若已开启新会话，旧取消不得 reset 新 UI；原生 hide 已由后端按 seq 收尾。
  if (!isCurrent()) return;
  endSession();
  reset();
}

const committing = ref(false);
// v1.3.0（P7-A2）：贴图钉住单飞标记（与提交互斥，避免并发副作用）
const pinning = ref(false);
const commitError = ref("");

// ===== v1.3.4：滚动截长图 =====
// 进入长截图后遮罩窗已整体穿透（Rust 侧 set_ignore_cursor_events），
// 本组件只剩纯展示横幅；完成/取消交互都在 longshot-ctl 控制浮窗。
const longshotActive = ref(false);
const longshotFrames = ref(0);
const longshotHeight = ref(0);

/** 进入长截图：选区换算物理像素交给 Rust（穿透 + 控制浮窗 + 采样线程一步到位） */
async function startLongshot(): Promise<void> {
  if (longshotActive.value || committing.value || pinning.value) return;
  const currentMeta = meta.value;
  const b = box.value;
  if (!currentMeta || !b) {
    commitError.value = t("shot.commitNotReady");
    return;
  }
  const k = currentMeta.scale_factor || 1;
  const px = Math.round(b.x * k);
  const py = Math.round(b.y * k);
  const pw = Math.max(1, Math.round(b.w * k));
  const ph = Math.max(1, Math.round(b.h * k));
  commitError.value = "";
  try {
    await screenshot.beginLongshot(currentMeta.seq, px, py, pw, ph);
    longshotActive.value = true;
    longshotFrames.value = 0;
    longshotHeight.value = 0;
  } catch (err) {
    commitError.value = err instanceof Error ? err.message : String(err);
  }
}

/** 取消长截图（回到截图编辑状态，不动截图会话） */
async function exitLongshot(): Promise<void> {
  if (!longshotActive.value) return;
  try {
    await screenshot.exitLongshot();
    // 遮罩窗恢复交互由 Rust 收尾统一解除；这里立即恢复 UI，不等事件
    longshotActive.value = false;
  } catch (err) {
    commitError.value = err instanceof Error ? err.message : String(err);
  }
}

/** longshot-done：拉取结果并走既有提交管线（剪贴板 / 归档 / 遮罩收尾全复用） */
async function onLongshotDone(payload: { seq: number; reason: string }): Promise<void> {
  const currentMeta = meta.value;
  const myGen = sessionGeneration;
  if (!currentMeta || payload.seq !== currentMeta.seq) return;
  const isCurrent = () => myGen === sessionGeneration && meta.value === currentMeta;
  longshotActive.value = false;
  committing.value = true;
  commitError.value = "";
  try {
    const png = await screenshot.takeLongshotResult();
    if (!isCurrent()) return;
    await screenshot.commit({ captureSeq: currentMeta.seq, pngBase64: png, copy: true, save: autoSave.value });
  } catch (err) {
    if (isCurrent()) commitError.value = err instanceof Error ? err.message : String(err);
    return;
  } finally {
    if (isCurrent()) committing.value = false;
  }
  if (!isCurrent()) return;
  endSession();
  reset();
}

async function commit(copy: boolean, save: boolean) {
  if (committing.value || pinning.value) return;
  const currentMeta = meta.value;
  const myGen = sessionGeneration;
  if (!currentMeta || !base) {
    commitError.value = t("shot.commitNotReady");
    return;
  }
  const png = compose();
  if (!png) {
    commitError.value = t("shot.commitInvalidSelection");
    return;
  }

  const isCurrent = () => myGen === sessionGeneration && meta.value === currentMeta;
  committing.value = true;
  commitError.value = "";
  try {
    await screenshot.commit({ captureSeq: currentMeta.seq, pngBase64: png, copy, save });
  } catch (err) {
    // 失败保留选区与标注；过期请求的错误也不得污染新一轮会话。
    if (isCurrent()) commitError.value = err instanceof Error ? err.message : String(err);
    return;
  } finally {
    if (isCurrent()) committing.value = false;
  }

  // 在途期间可能已取消或开启新截图：旧提交不得结束或重置新会话。
  // 原生 hide 由 Rust 在会话锁内完成，避免此处迟到的直接窗口调用误隐藏新一轮。
  if (!isCurrent()) return;
  endSession();
  reset();
}

/**
 * v1.3.0（P7-A2）：把当前选区（含标注 / 圆角）钉在桌面上。
 * 不写历史、不写剪贴板；Rust 建 `pin-*` 置顶小窗后，复用既有 `screenshot.cancel` 收尾本会话
 * （清活动帧 / 待取载荷 / 恢复 float / 隐藏遮罩），与正常取消同一套清理路径。
 */
async function pinToScreen(): Promise<void> {
  if (pinning.value || committing.value) return;
  const currentMeta = meta.value;
  const myGen = sessionGeneration;
  const b = box.value;
  if (!currentMeta || !base) {
    commitError.value = t("shot.commitNotReady");
    return;
  }
  const png = compose();
  if (!b || !png) {
    commitError.value = t("shot.commitInvalidSelection");
    return;
  }
  const isCurrent = () => myGen === sessionGeneration && meta.value === currentMeta;
  pinning.value = true;
  commitError.value = "";
  try {
    // 选区逻辑坐标（相对遮罩窗）交给 Rust 换算屏幕坐标；屏外自动回落主屏右上角
    await screenshot.createPin(png, b.x, b.y, b.w, b.h);
    // 复用取消命令收尾：清帧 / 清 pending / 恢复自家窗 / 收遮罩（不写历史、不写剪贴板）
    await screenshot.cancel(currentMeta.seq);
  } catch (err) {
    // 失败保留选区与标注；过期请求的错误也不得污染新一轮会话
    if (isCurrent()) commitError.value = err instanceof Error ? err.message : String(err);
    return;
  } finally {
    if (isCurrent()) pinning.value = false;
  }
  if (!isCurrent()) return;
  endSession();
  reset();
}

function reset() {
  meta.value = null;
  imgUrl.value = "";
  box.value = null;
  ops.value = [];
  draft.value = null;
  tool.value = "none";
  activePanel.value = null;
  // v1.3.4：新截图会打断旧长截图（后端 begin_capture 已置 discard 自清），
  // 前端 UI 状态一并复位，避免横幅残留到新一轮。
  longshotActive.value = false;
  longshotFrames.value = 0;
  longshotHeight.value = 0;
  textEdit.value = null;
  textValue.value = "";
  textDragIndex.value = -1;
  textHover.value = false;
  ocrRequestSeq++;
  ocrBusy.value = false;
  ocrText.value = "";
  ocrErr.value = "";
  ocrLang.value = "";
  ocrCopied.value = false;
  ocrStale.value = false;
  committing.value = false;
  commitError.value = "";
  base = null;
  drag = null;
  // 丢掉上一会话残留的重绘任务，避免新会话首帧被旧状态覆盖
  if (redrawRaf) {
    cancelAnimationFrame(redrawRaf);
    redrawRaf = 0;
  }
}

// ===== 键盘 =====

function onKey(e: KeyboardEvent) {
  if (textEdit.value) return; // 正在输入文字，交给输入框自己处理
  // 焦点在输入类控件里（取字文本框 / 滑杆）：除 Esc 外一律不接管，
  // 否则用户在文本框里按 Enter 会把截图直接确认掉
  const tag = (e.target as HTMLElement | null)?.tagName;
  if ((tag === "TEXTAREA" || tag === "INPUT") && e.key !== "Escape") return;
  if (e.key === "Escape") {
    e.preventDefault();
    // v1.3.4：长截图进行中 Esc = 取消长截图回编辑（穿透时键盘一般不落在遮罩窗，
    // 这条是 focus 恰好还在遮罩窗时的兜底；常规路径走控制浮窗）
    if (longshotActive.value) {
      void exitLongshot();
      return;
    }
    if (activePanel.value) {
      activePanel.value = null;
      return;
    }
    if (tool.value !== "none") {
      tool.value = "none";
      return;
    }
    void cancel();
  } else if (e.key === "Enter") {
    e.preventDefault();
    if (longshotActive.value) return;
    if (box.value && !committing.value) void commit(true, autoSave.value);
  } else if ((e.key === "a" || e.key === "A") && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    selectAll();
  } else if ((e.key === "z" || e.key === "Z") && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    undo();
  }
}

// ===== 生命周期 =====

function sync() {
  vw.value = window.innerWidth;
  vh.value = window.innerHeight;
}

onMounted(async () => {
  // 透明化：全局 style.css 的 body{background} 会把遮罩窗变成不透明黑块
  for (const el of [document.documentElement, document.body, document.getElementById("app")]) {
    if (el) {
      el.style.background = "transparent";
      el.style.overflow = "hidden";
      el.style.margin = "0";
      el.style.padding = "0";
    }
  }
  window.addEventListener("resize", sync);
  window.addEventListener("keydown", onKey);

  // v1.2.11（P0）：把「打开一轮截图」做成幂等入口，事件与主动拉取共用。
  //
  // 🔴 真机 bug（macOS 2026-10-28）：**第一次截图只有半个屏幕，第二次才正常**。
  // 根因不在抓屏（日志证明两次都是 2560×1440），而在事件竞态：
  // 遮罩窗 `visible(false)` 懒创建，首次截图时 WebView 正在从头加载 SPA，
  // Rust 的 `emit_to` 即发即弃；本文件的监听器要等 `onMounted` 里的 `await listen`
  // 完成才注册，晚于事件 → 载荷永久丢失 → `meta` 恒为 null、
  // `vw/vh` 停在窗口创建默认值（800×600）→ `selectAll()` 只有半屏、
  // `k` 算出错误的缩放比 → 导出图也按错的尺寸裁剪。
  // 第二次截图时窗口已存在、WebView 已就绪，于是「恢复正常」。
  //
  // 现在两条入口都收敛到 `startSession`，由载荷里的 `seq` 去重，
  // 谁先到都不会重复 reset；而序号变大说明是**新一轮截图**，会重开一轮。

  /**
   * 应用一份截图元信息并拉取整屏帧。
   *
   * ⚠️ 必须先 `await nextTick()` + 一帧 rAF 再 `sync()`：
   * Rust 侧是 `set_position` / `set_size` → `show()` → `emit`，
   * `set_size` 返回**不代表 WebView 已完成重排**。窗口从 800×600 变成
   * 2560×1440 后立刻读 `window.innerWidth`，拿到的可能还是旧值。
   * 等两帧能确保布局已落地（真机上这一步是「半屏」的另一半原因）。
   *
   * ⚠️ 代际守卫：本函数体内有多处 `await`。若用户在等待期间按 Esc 取消
   * （`endSession()` 递增代际），上一轮的异步仍会继续跑，可能把
   * `imgUrl` / `meta` 写进已经重置的新一轮 —— 表现为「取消后画面突然闪一下」。
   * 用 `generation` 递增做失效判断，每次 await 回来都核对一次。
   * 遮罩窗开着时重新触发截图走的也是这里：序号变大 → 代际跟着变大 →
   * 上一轮在途的 `frame()` 回来时自动作废，不会把旧帧写进新一轮。
   */
  async function startSession(payload: CaptureReadyPayload) {
    // 序号没变大 = 同一帧的重复投递（事件与主动拉取各来一次）→ 丢弃。
    // `?? 0` 兜的是「载荷里没有 seq」：此时不去重，宁可多开一轮也不能不刷新画面。
    const seq = payload.seq ?? 0;
    if (seq > 0 && seq <= lastSessionSeq) return;
    lastSessionSeq = Math.max(lastSessionSeq, seq);
    const myGen = ++sessionGeneration;

    reset();
    meta.value = payload;
    radius.value = payload.default_radius ?? 8;

    // 等布局稳定后再取窗口尺寸（见函数头说明）
    await nextTick();
    await new Promise<void>((r) => requestAnimationFrame(() => r()));
    if (myGen !== sessionGeneration) return; // 已被取消 / 被新一轮取代
    sync();

    try {
      const cfg = await screenshot.getConfig();
      if (myGen !== sessionGeneration) return;
      autoSave.value = cfg.auto_save;
      radius.value = cfg.corner_radius;
    } catch {
      /* 忽略：用事件里的默认值兜底 */
    }
    try {
      const url = await screenshot.frame();
      if (myGen !== sessionGeneration) return; // 帧回来时本轮已失效
      imgUrl.value = url;
      await loadBase(url);
    } catch (err) {
      log.warn("[capture] 拉取整屏帧失败", err);
    }
  }

  unlisten = await listen<CaptureReadyPayload>("capture-ready", async (ev) => {
    await startSession(ev.payload);
    // 先把这一帧用起来，**再**清 Rust 侧待取槽：否则事件与拉取两条入口会互相
    // 「吃掉」对方的载荷（遮罩开着时连按快捷键，A 的事件把槽里 B 的载荷 take 走
    // 又丢弃，B 的事件若没到就再也刷不出新帧）。清槽仍然要做 —— 残留的旧载荷
    // 会在窗口重建后被当成新截图消费；`seq` 去重保证同帧的第二份载荷只会空转。
    const taken = await screenshot.takeReady().catch(() => null);
    if (taken) await startSession(taken);
  });

  // v1.3.4：长截图事件三件套（进度 / 出图 / 取消回编辑）
  unlistenLongshotProgress = await listen<{ seq: number; frames: number; height: number }>(
    "longshot-progress",
    (ev) => {
      if (!longshotActive.value) return;
      longshotFrames.value = ev.payload.frames ?? 0;
      longshotHeight.value = ev.payload.height ?? 0;
    },
  );
  unlistenLongshotDone = await listen<{ seq: number; reason: string }>("longshot-done", (ev) => {
    void onLongshotDone(ev.payload);
  });
  unlistenLongshotExited = await listen<{ seq: number }>("longshot-exited", () => {
    longshotActive.value = false;
  });
  // 后端在限制闸触顶 / 会话被打断时也会下发 mode=false（防御性兜底）
  unlistenLongshotMode = await listen<{ seq: number; active: boolean }>("longshot-mode", (ev) => {
    if (!ev.payload.active) longshotActive.value = false;
  });

  // 关键兜底：监听器注册完成之后，主动拉一次。
  // 若事件早于监听器（首次截图常态）→ 这里拿到载荷，正常开一轮；
  // 若事件已被上面的监听器消费 → 返回 null，不重复 reset。
  try {
    const pending = await screenshot.takeReady();
    if (pending) {
      await startSession(pending);
    }
  } catch (err) {
    log.warn("[capture] 主动拉取截图元信息失败", err);
  }
});

onBeforeUnmount(() => {
  window.removeEventListener("resize", sync);
  window.removeEventListener("keydown", onKey);
  unlisten?.();
  unlistenLongshotProgress?.();
  unlistenLongshotDone?.();
  unlistenLongshotExited?.();
  unlistenLongshotMode?.();
  if (redrawRaf) cancelAnimationFrame(redrawRaf);
  redrawRaf = 0;
  scratch = null;
});
</script>

<style scoped>
.cap-root {
  position: fixed;
  inset: 0;
  cursor: crosshair;
  user-select: none;
  overflow: hidden;
}
/* v0.9.8：文字工具下指针压在已敲定文字上（或拖动中）→ 抓手光标 */
.cap-root--grab-text {
  cursor: grab;
}
.cap-root--grab-text:active {
  cursor: grabbing;
}
.shot {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  -webkit-user-drag: none;
}
.anno {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
.dim-all {
  position: absolute;
  inset: 0;
  background: rgba(6, 12, 24, 0.45);
  pointer-events: none;
}
/* 挖洞：自身透明，靠外扩阴影把四周压暗（圆角随之同步） */
.hole {
  position: absolute;
  box-shadow: 0 0 0 100vmax rgba(6, 12, 24, 0.45);
  pointer-events: none;
}
.sel {
  position: absolute;
  border: 1.5px solid #2f6bff;
  pointer-events: none;
}
.handle {
  position: absolute;
  width: 9px;
  height: 9px;
  margin: -5px 0 0 -5px;
  background: #fff;
  border: 1.5px solid #2f6bff;
  border-radius: 2px;
  pointer-events: auto;
}
.handle--nw { cursor: nwse-resize; }
.handle--n { cursor: ns-resize; }
.handle--ne { cursor: nesw-resize; }
.handle--e { cursor: ew-resize; }
.handle--se { cursor: nwse-resize; }
.handle--s { cursor: ns-resize; }
.handle--sw { cursor: nesw-resize; }
.handle--w { cursor: ew-resize; }

.pills {
  position: absolute;
  display: flex;
  gap: 8px;
  pointer-events: none;
}
.pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 26px;
  padding: 0 12px;
  border-radius: 13px;
  font-size: 12px;
  color: #f1f5f9;
  background: rgba(28, 36, 50, 0.94);
  box-shadow: 0 4px 14px rgba(15, 23, 42, 0.32);
  backdrop-filter: blur(10px);
}
.pill--size {
  font-weight: 600;
  background: #2f6bff;
}
.pill--tag {
  opacity: 0.9;
}
.pill-label {
  opacity: 0.72;
}
.pill-num {
  min-width: 18px;
  text-align: center;
  font-weight: 600;
}

.bar,
.style-bar,
.panel {
  position: absolute;
  display: flex;
  align-items: center;
  gap: 4px;
  border-radius: 22px;
  background: rgba(26, 33, 46, 0.95);
  box-shadow: 0 8px 24px rgba(15, 23, 42, 0.38);
  backdrop-filter: blur(12px);
  pointer-events: auto;
  white-space: nowrap;
}
.bar {
  padding: 6px 8px;
}
.commit-error {
  position: fixed;
  left: 50%;
  bottom: 24px;
  transform: translateX(-50%);
  z-index: 20;
  max-width: min(720px, calc(100vw - 48px));
  padding: 10px 16px;
  border-radius: 10px;
  background: rgba(127, 29, 29, 0.96);
  color: #fff;
  font-size: 13px;
  line-height: 1.5;
  pointer-events: auto;
}
/* v1.3.4：长截图进行中横幅（穿透模式下唯一的遮罩窗 UI，纯展示） */
.ls-banner {
  position: fixed;
  left: 50%;
  top: 20px;
  transform: translateX(-50%);
  z-index: 20;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 14px;
  border-radius: 10px;
  background: rgba(23, 23, 28, 0.88);
  color: #fff;
  font-size: 13px;
  line-height: 1.4;
  pointer-events: none;
  user-select: none;
}
.ls-banner-title {
  font-weight: 600;
}
.ls-banner-progress {
  color: rgba(255, 255, 255, 0.75);
  font-variant-numeric: tabular-nums;
}
.style-bar {
  height: 34px;
  padding: 0 10px;
  gap: 6px;
  border-radius: 17px;
}
.panel {
  flex-direction: column;
  align-items: stretch;
  gap: 8px;
  padding: 10px 12px;
  border-radius: 14px;
  width: 216px;
}
.panel-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: #f1f5f9;
}
.radius {
  flex: 1;
  accent-color: #2f6bff;
}
/* 取字面板：比圆角面板更宽更高；文本区必须单独允许选中（.cap-root 全局禁用了 user-select） */
.panel--ocr {
  width: 320px;
  gap: 8px;
}
.ocr-head {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: #f1f5f9;
  font-weight: 500;
}
.ocr-lang {
  padding: 1px 6px;
  border-radius: 6px;
  background: rgba(47, 107, 255, 0.3);
  font-size: 11px;
  font-weight: 400;
  opacity: 0.92;
}
.ocr-lang--warn {
  background: rgba(245, 158, 11, 0.28);
}
/* v0.9.0：增强引擎徽标用青绿区分（一眼看出「这次走的是本地模型」） */
.ocr-lang--enh {
  background: rgba(16, 185, 129, 0.32);
}
.ocr-hint {
  margin: 0;
  padding: 12px 0;
  font-size: 12px;
  line-height: 1.65;
  font-weight: 400;
  color: rgba(241, 245, 249, 0.72);
  white-space: normal;
}
.ocr-hint--err {
  color: #f7c1c1;
}
/* v1.1.0：长图 tentative（低置信拼接）提示——琥珀色，介于正常灰与错误红之间 */
.ocr-hint--warn {
  color: #fbd38d;
}
.ocr-text {
  height: 108px;
  padding: 8px 10px;
  border: 1px solid rgba(148, 163, 184, 0.3);
  border-radius: 8px;
  background: rgba(9, 14, 24, 0.62);
  color: #f1f5f9;
  font: 400 12px/1.6 ui-monospace, "Cascadia Mono", Consolas, monospace;
  white-space: pre-wrap;
  word-break: break-word;
  resize: none;
  user-select: text;
}
.ocr-text:focus {
  outline: none;
  border-color: #2f6bff;
}
.ocr-actions {
  display: flex;
  gap: 8px;
}
.mini {
  flex: 1;
  height: 28px;
  border: none;
  border-radius: 7px;
  background: #2f6bff;
  color: #fff;
  font-size: 12px;
  cursor: pointer;
}
.mini:disabled {
  background: rgba(148, 163, 184, 0.32);
  cursor: default;
}
.mini--ghost {
  flex: 0 0 62px;
  background: rgba(148, 163, 184, 0.22);
  color: #f1f5f9;
}

/* ⚠️ `.mini--ghost` 必须保留**：OCR 面板的「关闭」按钮在用它（见模板 ocr-actions）。 */
/* v1.1.1：长图模式样式（`.hole--ghost` / `.panel--long` / `.mini--ok`）已随长图功能移除。 */
.tb.busy {
  opacity: 0.55;
}

.tb {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 34px;
  height: 34px;
  border: none;
  border-radius: 50%;
  background: transparent;
  color: #e5eaf2;
  cursor: pointer;
  transition: background 0.12s, transform 0.12s;
}
.tb svg {
  fill: none;
  stroke: currentColor;
  stroke-width: 1.7;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.tb:hover:not(:disabled) {
  background: rgba(148, 163, 184, 0.22);
}
.tb:active:not(:disabled) {
  transform: scale(0.94);
}
.tb.on {
  background: #2f6bff;
  color: #fff;
}
.tb:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}
.tb--cancel {
  color: #ff6b6b;
}
.tb--ok {
  background: #22c55e;
  color: #fff;
}
.tb--ok:hover {
  background: #16a34a;
}
.tb-sep {
  width: 1px;
  height: 20px;
  margin: 0 4px;
  background: rgba(148, 163, 184, 0.36);
}

.swatch {
  width: 18px;
  height: 18px;
  border: 2px solid rgba(255, 255, 255, 0.35);
  border-radius: 50%;
  cursor: pointer;
  padding: 0;
}
.swatch.on {
  border-color: #2f6bff;
  transform: scale(1.14);
}
.wbtn,
.sbtn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 24px;
  min-width: 24px;
  padding: 0 8px;
  border: none;
  border-radius: 12px;
  background: transparent;
  color: #e5eaf2;
  font-size: 12px;
  cursor: pointer;
}
.wbtn.on,
.sbtn.on {
  background: #2f6bff;
  color: #fff;
}
.wdot {
  display: block;
  border-radius: 50%;
  background: currentColor;
}
.sb-label {
  font-size: 12px;
  color: rgba(241, 245, 249, 0.72);
}

.text-edit {
  position: absolute;
  min-width: 160px;
  padding: 2px 6px;
  border: 1.5px dashed rgba(47, 107, 255, 0.9);
  border-radius: 4px;
  background: rgba(15, 23, 42, 0.45);
  font-family: -apple-system, "Segoe UI", "Microsoft YaHei", sans-serif;
  font-weight: 600;
  outline: none;
}
.text-edit::placeholder {
  color: rgba(241, 245, 249, 0.55);
  font-weight: 400;
}
.hint {
  position: absolute;
  left: 50%;
  top: 40px;
  transform: translateX(-50%);
  padding: 8px 16px;
  border-radius: 16px;
  font-size: 13px;
  color: #f1f5f9;
  background: rgba(28, 36, 50, 0.9);
  backdrop-filter: blur(10px);
}
</style>
