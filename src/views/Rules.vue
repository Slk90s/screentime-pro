<!-- 
  设计思路：集中管理分类规则的展示、新增、编辑、删除和历史重算，以弹窗承载编辑并保留失败现场。
  修改历史：2026-11-03 @v1.2.12: 新增 - 补充文件头设计说明与修改历史。
            2026-12-28 @v1.3.0: 调整 - embedded 返回按钮改用全局 .subpage-back 统一样式（src/style.css），
            与标题脱敏 / 使用提醒二级页一致；删除本地 .back-btn 样式。
-->
<template>
  <!-- 分类规则管理视图
       负责：展示/新增/编辑/删除「自动归类规则」，并一键按规则重算历史数据。
       v0.3.1：新增/编辑改成弹窗（避免长规则看不到完成提醒）
       注：开机自启开关已移至「设置」页（Settings.vue），此处不再重复。
       2026-11-02 @v1.2.12: 修复 - 规则校验或提交失败时保持编辑弹窗，成功后才关闭。 -->
  <div class="rules-view">
    <section class="card">
      <div class="head">
        <div class="head-title">
          <button v-if="embedded" class="subpage-back" @click="emit('close')"><span class="arrow">←</span> {{ t("rules.backToSettings") }}</button>
          <h3>{{ t("rules.title") }}</h3>
        </div>
        <div class="head-actions">
          <button class="primary" @click="openCreate">{{ t("rules.add") }}</button>
          <button @click="doReclassify">{{ t("rules.reclassify") }}</button>
        </div>
      </div>
      <p class="hint">{{ t("rules.hint") }}</p>

      <div class="rule-tools">
        <input
          v-model="keyword"
          class="rule-search"
          type="search"
          :placeholder="t('rules.searchPh')"
          :aria-label="t('rules.searchLabel')"
          @input="onSearchInput"
        />
        <span class="rule-total">{{ t("rules.total", { n: total }) }}</span>
      </div>
      <p v-if="loadFailed" class="load-error" role="alert">
        {{ t("rules.loadFailed") }} <button @click="loadRules">{{ t("trends.retry") }}</button>
      </p>

      <div class="table-wrap" :class="{ loading }">
        <table class="rule-table">
          <colgroup>
            <col style="width:10%" /><col style="width:10%" /><col style="width:24%" />
            <col style="width:16%" /><col style="width:8%" /><col style="width:8%" /><col style="width:24%" />
          </colgroup>
          <thead>
            <tr>
              <th class="sortable" @click="setSort('field')">{{ t("rules.colField") }}<span class="sort-ind">{{ sortMark("field") }}</span></th>
              <th class="sortable" @click="setSort('match_type')">{{ t("rules.colMatch") }}<span class="sort-ind">{{ sortMark("match_type") }}</span></th>
              <th class="sortable" @click="setSort('pattern')">{{ t("rules.colPattern") }}<span class="sort-ind">{{ sortMark("pattern") }}</span></th>
              <th class="sortable" @click="setSort('category_id')">{{ t("rules.colCategory") }}<span class="sort-ind">{{ sortMark("category_id") }}</span></th>
              <th class="sortable" @click="setSort('priority')">{{ t("rules.colPriority") }}<span class="sort-ind">{{ sortMark("priority") }}</span></th>
              <th class="sortable" @click="setSort('enabled')">{{ t("rules.colEnabled") }}<span class="sort-ind">{{ sortMark("enabled") }}</span></th>
              <th>{{ t("rules.colOps") }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="r in rules" :key="r.id">
              <td>{{ t("rules.field." + r.field) }}</td>
              <td>{{ t("rules.match." + r.match_type) }}</td>
              <td class="pattern">{{ r.pattern }}</td>
              <td><span class="cat-tag" :style="{ background: catColor(r.category_id) }">{{ catName(r.category_id) }}</span></td>
              <td>{{ r.priority }}</td>
              <td>{{ r.enabled ? t("rules.yes") : t("rules.no") }}</td>
              <td class="ops">
                <button @click="openEdit(r)">{{ t("rules.edit") }}</button>
                <button class="danger" @click="confirmRemove(r.id, r.pattern)">{{ t("rules.remove") }}</button>
              </td>
            </tr>
            <tr v-if="rules.length === 0">
              <td colspan="7" class="empty">{{ keyword ? t("rules.emptySearch") : t("rules.empty") }}</td>
            </tr>
          </tbody>
        </table>
      </div>

      <footer class="pagination">
        <button :disabled="page <= 1 || loading" @click="goPage(page - 1)">{{ t("rules.prevPage") }}</button>
        <span>{{ t("rules.pageInfo", { page, pages: pageCount }) }}</span>
        <button :disabled="page >= pageCount || loading" @click="goPage(page + 1)">{{ t("rules.nextPage") }}</button>
      </footer>
    </section>

    <!-- ============ 新增/编辑 弹窗 ============ -->
    <Modal
      v-model="formOpen"
      :type="'info'"
      :title="editingId === null ? t('rules.createTitle') : t('rules.editTitle', { id: editingId })"
      :confirm-text="editingId === null ? t('rules.addBtn') : t('rules.saveBtn')"
      :cancel-text="t('common.cancel')"
      :close-on-confirm="false"
      :busy="submitting"
      @confirm="submit"
      width="560px"
    >
      <div class="form-grid">
        <label>
          {{ t("rules.lblField") }}
          <select v-model="form.field">
            <option value="process_name">{{ t("rules.field.process_name") }}</option>
            <option value="window_title">{{ t("rules.field.window_title") }}</option>
            <option value="exe_path">{{ t("rules.field.exe_path") }}</option>
            <option value="bundle_id">{{ t("rules.field.bundle_id") }}</option>
            <option value="name">{{ t("rules.field.name") }}</option>
          </select>
        </label>
        <label>
          {{ t("rules.lblMatch") }}
          <select v-model="form.match_type">
            <option value="contains">{{ t("rules.match.contains") }}</option>
            <option value="equals">{{ t("rules.match.equals") }}</option>
            <option value="prefix">{{ t("rules.match.prefix") }}</option>
            <option value="suffix">{{ t("rules.match.suffix") }}</option>
            <option value="regex">{{ t("rules.match.regex") }}</option>
          </select>
        </label>
        <label class="grow">
          {{ t("rules.lblPattern") }}
          <input v-model="form.pattern" :placeholder="t('rules.patternPh')" />
        </label>
        <label>
          {{ t("rules.lblCategory") }}
          <select v-model="form.category_id">
            <option v-for="c in categories" :key="c.id" :value="c.id">{{ catName(c.id) }}</option>
          </select>
        </label>
        <label>
          {{ t("rules.lblPriority") }}
          <input type="number" v-model.number="form.priority" />
        </label>
        <label class="check">
          <input type="checkbox" v-model="form.enabled" /> {{ t("rules.lblEnabled") }}
        </label>
      </div>
    </Modal>

    <!-- 通用提示/确认弹窗 -->
    <Modal
      v-model="alertOpen"
      :type="alertType"
      :title="alertTitle"
      :message="alertMsg"
      :confirm-text="t('common.confirm')"
      :cancel-text="alertType === 'info' ? '' : t('common.cancel')"
      width="380px"
      @confirm="onAlertConfirm"
    />
  </div>
</template>

<script setup lang="ts">
// 分类规则管理界面
// 功能：
// 1. 规则增删改查（get_rules_page / add_rule / update_rule / delete_rule）
// 2. 一键按规则重算历史分类（reclassify_all）
// 注：开机自启开关已移至 Settings.vue，本页只管分类规则。
// 所有代码均带中文注释，符合项目「新增界面必须加注释」的规范。

import { ref, computed, onMounted, onBeforeUnmount } from "vue";
import { useI18n } from "vue-i18n";
import Modal from "../components/Modal.vue";
import { tracker } from "../api/tracker";
import { categoryName } from "../i18n/categories";
import type { CategoryOut, RuleOut } from "../types";
import { log } from "@/lib/logger";

const { t } = useI18n();
withDefaults(defineProps<{ embedded?: boolean }>(), { embedded: false });
const emit = defineEmits<{ close: [] }>();

// 规则列表与分类字典
const rules = ref<RuleOut[]>([]);
const categories = ref<CategoryOut[]>([]);
const keyword = ref("");
const page = ref(1);
const pageSize = 20;
const total = ref(0);
const loading = ref(false);
const loadFailed = ref(false);
let requestGeneration = 0;
let searchTimer: number | null = null;
const pageCount = computed(() => Math.max(1, Math.ceil(total.value / pageSize)));

// v0.6.2-beta.16：表格排序状态
// - 默认按分类（category_id）升序分组 + 同分类内按匹配值（pattern）字母序
// - 单击列头：设为该列升序；再次点击该列：切降序；点击其他列：切到该列升序
type SortKey =
  | "field"
  | "match_type"
  | "pattern"
  | "category_id"
  | "priority"
  | "enabled";
type SortDir = "asc" | "desc";
const sortKey = ref<SortKey>("category_id");
const sortDir = ref<SortDir>("asc");
function setSort(k: SortKey) {
  if (sortKey.value === k) {
    // 同列再次点击：切换升降序
    sortDir.value = sortDir.value === "asc" ? "desc" : "asc";
  } else {
    // 切到新列：升序
    sortKey.value = k;
    sortDir.value = "asc";
  }
  page.value = 1;
  void loadRules();
}
function sortMark(k: SortKey): string {
  if (sortKey.value !== k) return "";
  return sortDir.value === "asc" ? " ▲" : " ▼";
}

// 服务端排序分页：关键词和排序变化都重新查询，旧响应不得覆盖新条件。
async function loadRules(): Promise<void> {
  const generation = ++requestGeneration;
  const input = Object.freeze({
    keyword: keyword.value.trim(),
    page: page.value,
    pageSize,
    sortKey: sortKey.value,
    sortDir: sortDir.value,
  });
  loading.value = true;
  loadFailed.value = false;
  try {
    const result = await tracker.rulesPage(input);
    if (generation !== requestGeneration) return;
    rules.value = result.items;
    total.value = result.total;
    page.value = result.page;
  } catch {
    if (generation === requestGeneration) loadFailed.value = true;
  } finally {
    if (generation === requestGeneration) loading.value = false;
  }
}

function onSearchInput(): void {
  if (searchTimer !== null) clearTimeout(searchTimer);
  searchTimer = window.setTimeout(() => {
    searchTimer = null;
    page.value = 1;
    void loadRules();
  }, 300);
}

function goPage(target: number): void {
  if (target < 1 || target > pageCount.value || target === page.value) return;
  page.value = target;
  void loadRules();
}

// 弹窗控制
// - formOpen: 新增/编辑表单弹窗
// - alertOpen: 通用提示/确认弹窗
const formOpen = ref(false);
const alertOpen = ref(false);
const alertType = ref<"info" | "confirm" | "warn">("info");
const alertTitle = ref("");
const alertMsg = ref("");
/** 通用弹窗：type=info 时只有确定按钮，type=confirm 时确认触发 onConfirm */
let pendingConfirm: (() => void | Promise<void>) | null = null;
function showAlert(
  type: "info" | "confirm" | "warn",
  title: string,
  msg: string,
  onConfirm?: () => void | Promise<void>
) {
  alertType.value = type;
  alertTitle.value = title;
  alertMsg.value = msg;
  pendingConfirm = onConfirm ?? null;
  alertOpen.value = true;
}

// 表单状态：editingId 为 null 表示新增，否则为正在编辑的规则 id
const editingId = ref<number | null>(null);
const submitting = ref(false);
const form = ref({
  field: "process_name",
  match_type: "contains",
  pattern: "",
  category_id: "other",
  priority: 0,
  enabled: true,
});

// 加载规则与分类
async function loadAll() {
  categories.value = await tracker.categories();
  await loadRules();
}

// 分类名（按 id 经 i18n 取本地化显示名；未知 id 回退到 id）
function catName(id: string): string {
  return categoryName(id);
}
// 分类颜色（用于标签背景）
function catColor(id: string): string {
  return categories.value.find((c) => c.id === id)?.color || "#888780";
}

// 提交：新增或保存修改（Modal @confirm 触发）；单次飞行，拦截连击与 Enter 重复确认。
async function submit() {
  if (submitting.value) return;
  submitting.value = true;
  try {
    // 冻结本次提交，等待期间的新输入不会悄悄改变已发出的请求。
    const draft = { ...form.value, pattern: form.value.pattern.trim() };
    if (!draft.pattern) {
      showAlert("warn", t("rules.validateFail"), t("rules.patternEmpty"));
      return;
    }
    const id = editingId.value;
    const pattern = draft.pattern;
    try {
      if (id === null) {
        await tracker.addRule({
          field: draft.field,
          matchType: draft.match_type,
          pattern: draft.pattern,
          categoryId: draft.category_id,
          priority: draft.priority,
          enabled: draft.enabled,
        });
      } else {
        await tracker.updateRule({
          id,
          field: draft.field,
          matchType: draft.match_type,
          pattern: draft.pattern,
          categoryId: draft.category_id,
          priority: draft.priority,
          enabled: draft.enabled,
        });
      }
    } catch (e: any) {
      log.error("[Rules] submit failed:", e);
      showAlert("warn", t("rules.opFailed"), t("rules.opFailedMsg", { err: e?.message || e }));
      return;
    }

    // 写操作已经确认成功，先关闭并重置表单；刷新失败不能推翻成功状态或诱导重复提交。
    resetForm();
    formOpen.value = false;
    if (id === null) {
      showAlert("info", t("rules.added"), t("rules.addedMsg", { pattern }));
    } else {
      showAlert("info", t("rules.updated"), t("rules.updatedMsg", { id }));
    }
    try {
      await loadAll();
    } catch (e) {
      log.error("[Rules] refresh after submit failed:", e);
    }
  } finally {
    submitting.value = false;
  }
}

// 打开「新增」弹窗
function openCreate() {
  resetForm();
  formOpen.value = true;
}
// 打开「编辑」弹窗（载入某条规则到表单）
function openEdit(r: RuleOut) {
  editingId.value = r.id;
  form.value = {
    field: r.field,
    match_type: r.match_type,
    pattern: r.pattern,
    category_id: r.category_id,
    priority: r.priority,
    enabled: r.enabled,
  };
  formOpen.value = true;
}

// 重置表单到「新增」状态
function resetForm() {
  editingId.value = null;
  form.value = {
    field: "process_name",
    match_type: "contains",
    pattern: "",
    category_id: "other",
    priority: 0,
    enabled: true,
  };
}

// 删除规则：先用 Modal 确认
function confirmRemove(id: number, pattern: string) {
  showAlert(
    "confirm",
    t("rules.removeTitle"),
    t("rules.removeMsg", { pattern }),
    async () => {
      try {
        await tracker.deleteRule(id);
      } catch (e: any) {
        log.error("[Rules] deleteRule failed:", e);
        showAlert("warn", t("rules.removeFailed"), t("rules.removeFailedMsg", { err: e?.message || e }));
        return;
      }
      showAlert("info", t("rules.removed"), t("rules.removedMsg", { pattern }));
      try {
        await loadAll();
      } catch (e) {
        // 删除已成功，列表可稍后重新加载；不能显示删除失败而诱导重试。
        log.error("[Rules] refresh after delete failed:", e);
      }
    }
  );
}

// 一键按当前规则重算历史分类
async function doReclassify() {
  try {
    const n = await tracker.reclassify();
    showAlert("info", t("rules.reclassifyDone"), t("rules.reclassifyMsg", { n }));
    await loadAll();
  } catch (e: any) {
    log.error("[Rules] reclassify failed:", e);
    showAlert("warn", t("rules.reclassifyFailed"), t("rules.reclassifyFailedMsg", { err: e?.message || e }));
  }
}

/** 通用弹窗的 confirm 事件：优先执行 pendingConfirm，否则单纯关闭 */
function onAlertConfirm() {
  if (pendingConfirm) {
    const cb = pendingConfirm;
    pendingConfirm = null;
    void cb();
  }
}

onBeforeUnmount(() => {
  requestGeneration++;
  if (searchTimer !== null) clearTimeout(searchTimer);
});
onMounted(loadAll);
</script>

<style scoped>
.rules-view {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.card {
  background: var(--card, #fff);
  border: 1px solid var(--border, #e5e7eb);
  border-radius: 12px;
  padding: 16px;
}
.card h3 {
  margin: 0 0 12px;
  font-size: 15px;
}
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.hint {
  color: var(--text-dim, #6b7280);
  font-size: 12px;
  margin: 0 0 12px;
  line-height: 1.6;
}
/* 规则表格 */
.rule-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 13px;
  table-layout: fixed;
}
.rule-table th,
.rule-table td {
  border-bottom: 1px solid var(--border, #e5e7eb);
  padding: 8px 10px;
  text-align: left;
  vertical-align: middle;
  overflow-wrap: anywhere;
}
/* v0.6.2-beta.16：可排序列头 */
.rule-table th.sortable {
  cursor: pointer;
  user-select: none;
}
.rule-table th.sortable:hover {
  background: rgba(255, 126, 39, 0.08); /* 机械师橙淡底 */
}
.sort-ind {
  font-size: 10px;
  color: var(--brand, #FF7E27);
  margin-left: 4px;
}
.rule-table .pattern {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
}
.rule-table .ops { white-space: nowrap; }
.rule-table .ops button {
  margin-right: 6px;
  font-size: 12px;
  cursor: pointer;
}
.cat-tag {
  display: inline-block;
  padding: 2px 8px;
  border-radius: 999px;
  color: #fff;
  font-size: 12px;
}
.empty {
  text-align: center;
  color: var(--text-dim, #6b7280);
}
/* 头部操作区 */
.head-title { display: flex; align-items: center; gap: 10px; }
.head-title h3 { margin: 0; }
/* 返回按钮样式统一走全局 .subpage-back（src/style.css，v1.3.0），此处不再本地覆盖 */
.head-actions { flex-wrap: wrap; justify-content: flex-end; }
.rule-tools { display: flex; align-items: center; gap: 12px; margin-bottom: 12px; }
.rule-search { flex: 1; max-width: 360px; padding: 8px 10px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg); color: var(--text); }
.rule-total { margin-left: auto; color: var(--text-dim); font-size: 12px; white-space: nowrap; }
.table-wrap { transition: opacity 0.15s ease; }
.table-wrap.loading { opacity: 0.55; }
.load-error { color: var(--danger); font-size: 12px; }
.load-error button { border: none; background: transparent; color: var(--brand); cursor: pointer; }
.pagination { display: flex; align-items: center; justify-content: flex-end; gap: 12px; margin-top: 12px; color: var(--text-dim); font-size: 12px; }
.pagination button { border: 1px solid var(--border); border-radius: 7px; background: var(--card); color: var(--text); padding: 5px 10px; cursor: pointer; }
.pagination button:disabled { opacity: 0.4; cursor: default; }
.head-actions {
  display: flex;
  gap: 8px;
}
/* 弹窗内表单（弹窗化布局） */
.form-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}
.form-grid label {
  display: flex;
  flex-direction: column;
  font-size: 12px;
  color: var(--text-dim, #6b7280);
  gap: 4px;
}
.form-grid label.grow {
  grid-column: 1 / -1;
}
.form-grid label.check {
  flex-direction: row;
  align-items: center;
  gap: 6px;
  grid-column: 1 / -1;
}
.form-grid input,
.form-grid select {
  padding: 6px 8px;
  border: 1px solid var(--border, #e5e7eb);
  border-radius: 8px;
  font-size: 13px;
  background: var(--card, #fff);
  color: var(--text, #1f2937);
}
/* 基础按钮样式；排除统一返回按钮 .subpage-back（走全局样式，避免被本规则特异度覆盖） */
button:not(.subpage-back) {
  border: 1px solid var(--border, #e5e7eb);
  background: var(--card, #fff);
  padding: 6px 14px;
  border-radius: 8px;
  font-size: 13px;
  cursor: pointer;
}
button.primary {
  background: var(--brand, #FF7E27);
  color: #fff;
  border-color: transparent;
}
button.danger {
  color: #c0392b;
}
</style>
