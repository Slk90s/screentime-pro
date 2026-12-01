// USB HID keyboard usage id → 用户看得懂的键名。
//
// 为什么要单独一个文件：热力图、Top 键位榜、趋势柱图都要给键位取名，各自写一份
// 映射迟早出现「同一个键三处叫法不同」（v1.2.14 的键盘布局表就是这么长出来的）。
// 布局里有字面标签的键（A、7、F1…）由调用方直接用自己的 label，这里只负责
// 「拿到一个 id 该显示什么」，包括需要本地化的功能键。
//
// 修改历史：2026-12-01 @v1.2.15 新增。
import { i18n } from "../i18n";

/** 需要跟随语言的功能键名（i18n 键）。 */
const LOCALIZED: Record<number, string> = {
  0x2c: "keyboard.keys.space",
  0x28: "keyboard.keys.enter",
  0x58: "keyboard.keys.enter",
  0x2a: "keyboard.keys.backspace",
  0x2b: "keyboard.keys.tab",
};

/** 各平台都按字面显示的编辑/导航/修饰键（与键盘布局表同一批命名）。 */
const LITERAL: Record<number, string> = {
  0x29: "Esc",
  0x33: ";",
  0x34: "'",
  0x35: "`",
  0x36: ",",
  0x37: ".",
  0x38: "/",
  0x2d: "-",
  0x2e: "=",
  0x2f: "[",
  0x30: "]",
  0x31: "\\",
  0x39: "Caps",
  0x46: "PrtSc",
  0x47: "ScrLk",
  0x48: "Pause",
  0x49: "Ins",
  0x4a: "Home",
  0x4b: "PgUp",
  0x4c: "Del",
  0x4d: "End",
  0x4e: "PgDn",
  0x4f: "→",
  0x50: "←",
  0x51: "↓",
  0x52: "↑",
  0x53: "Num",
  0x54: "/",
  0x55: "*",
  0x56: "-",
  0x57: "+",
  // 小键盘数字按 HID 递增：0x59=1 … 0x61=9、0x62=0（与 input/macos.rs、input/linux.rs 的映射一致）。
  0x59: "1",
  0x5a: "2",
  0x5b: "3",
  0x5c: "4",
  0x5d: "5",
  0x5e: "6",
  0x5f: "7",
  0x60: "8",
  0x61: "9",
  0x62: "0",
  0x63: ".",
  0x65: "Menu",
  0xe0: "Ctrl",
  0xe1: "Shift",
  0xe2: "Alt",
  0xe3: "Win",
  0xe4: "Ctrl",
  0xe5: "Shift",
  0xe6: "Alt",
  0xe7: "Win",
};

/**
 * 只有「名字需要翻译」的键才返回文案，其余返回 null。
 *
 * 给热力图用：它自己有一张带字面标签的布局表（A、7、F1…），那张表是逐像素摆出来的，
 * 不能被通用表覆盖；但空格/回车这类必须跟随语言，所以先问这个函数，再退回布局标签。
 */
export function localizedKeyName(id: number): string | null {
  const key = LOCALIZED[id];
  return key ? i18n.global.t(key) : null;
}

/** 键位显示名：字母、数字、F1~F12 按区间算，其余查表，查不到退化成「键 {id}」。 */
export function keyLabel(id: number): string {
  if (id >= 0x04 && id <= 0x1d) return String.fromCharCode(65 + id - 0x04);
  // 主键盘数字行：0x1e='1' … 0x27='0'（HID 把 0 排在 9 之后）。
  if (id >= 0x1e && id <= 0x27) return String((id - 0x1e + 1) % 10);
  if (id >= 0x3a && id <= 0x45) return `F${id - 0x39}`;
  const localized = LOCALIZED[id];
  if (localized) return i18n.global.t(localized);
  const literal = LITERAL[id];
  if (literal) return literal;
  return i18n.global.t("keyboard.keyFallback", { id: String(id) });
}

/** 按次数降序取前 N 个键位；同次数按 usage id 升序，保证榜单不抖。 */
export function topKeysByCount<T extends { key_id: number; count: number }>(
  keys: T[],
  limit: number,
): T[] {
  return keys
    .filter((key) => key.count > 0)
    .slice()
    .sort((a, b) => b.count - a.count || a.key_id - b.key_id)
    .slice(0, limit);
}
