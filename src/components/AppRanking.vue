<!--
  设计思路：展示应用使用时长排行，组合图标、分类和本地化时长，并区分单日与范围空状态。
  修改历史：2026-11-03 @v1.2.12: 新增 - 补充文件头设计说明与修改历史。
            2026-12-28 @v1.3.0: 修复 - 排行列表固定高度（max-height 420px）内部滚动，
            近 30 天 App 数量多时不再拉长首页（后端 SQL 仍无 LIMIT，数据全量保留可滚动查看）。
-->
<template>
  <!-- App 使用时长排行榜（按当天时长降序） -->
  <section class="card">
    <h3>{{ t("ranking.title") }}</h3>
    <ul class="list" v-if="ranking.length">
      <li v-for="(r, i) in ranking" :key="r.app_id">
        <span class="idx">{{ i + 1 }}</span>
        <span class="icon">
          <img v-if="r.icon_base64" :src="`data:image/png;base64,${r.icon_base64}`" alt="" />
          <span v-else class="ph">{{ r.app_name.slice(0, 1) }}</span>
        </span>
        <span class="name">{{ r.app_name }}</span>
        <span
          class="tag"
          :style="{ background: catColor(r.category_id) + '22', color: catColor(r.category_id) }"
          >{{ catName(r.category_id) }}</span
        >
        <span class="dur">{{ formatDuration(r.total_seconds) }}</span>
      </li>
    </ul>
    <p class="empty" v-else>{{ isRange ? t("ranking.emptyRange") : t("ranking.emptyDay") }}</p>
  </section>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { formatDuration } from "../utils/format";
import { categoryName } from "../i18n/categories";
import type { AppRankingOut, CategoryOut } from "../types";

const { t } = useI18n();
const props = defineProps<{ ranking: AppRankingOut[]; categories: CategoryOut[]; range?: number }>();
const isRange = computed(() => (props.range ?? 0) > 0);

function catColor(id: string): string {
  return props.categories.find((c) => c.id === id)?.color || "#888780";
}
function catName(id: string): string {
  return categoryName(id);
}
</script>

<style scoped>
.card {
  padding: 16px 20px;
}
h3 {
  font-size: 14px;
  font-weight: 500;
  margin: 0 0 8px;
}
.list {
  list-style: none;
  margin: 0;
  padding: 0;
  /* v1.3.0（2026-12-28）：固定高度内部滚动——此前后端无 LIMIT、前端全量渲染，
     近 30 天 App 多时会把首页拉得极长（用户反馈）；数据不丢，超出部分滚动查看 */
  max-height: 420px;
  overflow-y: auto;
}
.list li {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid var(--border);
}
.list li:last-child {
  border-bottom: none;
}
.idx {
  width: 18px;
  color: var(--muted);
  font-size: 13px;
  text-align: center;
}
.icon {
  width: 32px;
  height: 32px;
  border-radius: 8px;
  /* v0.7.9（2026-09-12）：占位底色改主题令牌——原先硬编码浅灰，深色主题下
     浅色方块 + var(--muted) 文字对比度极低（取不到图标时的首字母几乎看不见） */
  background: var(--seg-bg);
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  flex-shrink: 0;
}
.icon img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.icon .ph {
  font-weight: 600;
  font-size: 14px;
  color: var(--muted);
}
.name {
  flex: 1;
  font-size: 14px;
}
.tag {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 6px;
  white-space: nowrap;
}
.dur {
  font-size: 13px;
  font-weight: 500;
  min-width: 84px;
  text-align: right;
}
.empty {
  padding: 24px 0;
  text-align: center;
  color: var(--muted);
  font-size: 13px;
}
</style>
