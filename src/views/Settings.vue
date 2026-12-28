<!--
  设计思路：按功能卡片组织设置项，统一处理配置读写、备份、截图和应用更新等操作。
  修改历史：2026-11-03 @v1.2.12: 新增 - 补充文件头设计说明与修改历史。
            2026-12-24 @v1.2.17: 移除 - 桌宠功能下线，删除桌宠卡（开关/皮肤/编辑器）与相关事件监听。
            2026-12-25 @v1.3.0: 新增 - 备份卡增加「导出 CSV（会话明细 / 日汇总）」入口（P7-D）；导出弹窗标题按操作类型动态显示。
            2026-12-26 @v1.3.0: 新增 - 「窗口标题脱敏」卡片（P7-B）：总开关 + 规则列表（匹配方式/匹配值/处理方式/启用/删除）+ 保存。
            2026-12-28 @v1.3.0: 新增 - 「使用提醒」卡片（P7-C）：三类规则（每日总时长上限 / 单应用每日上限 / 连续使用休息）+ 发送测试提醒。
            2026-12-28 @v1.3.0: 调整 - UI 整理：「窗口标题脱敏」并入「分类规则」卡片（新增 rulesCategorySub 子标题，卡片描述覆盖两类规则）；
            「状态栏」卡片排版统一为「行内控件 + ? 详情 Tooltip」，磁盘范围 / 悬浮条 / 玻璃 / 网络探测的冗长提示全部收进详情（删除行下长段落）。
            2026-12-28 @v1.3.0: 调整 - 规则二级编辑页：标题脱敏 / 使用提醒规则列表改为「主卡计数 + 管理规则入口 + 二级页限高滚动」，
            修复无限添加规则拉长设置页的问题；标题脱敏 / 使用提醒 / 自动备份 / 备份目录 / 保留天数 / 日志诊断的说明统一收进 Tooltip 详情。
-->
<template>
  <!-- 设置页（v0.6.2-beta.19 重构）
       视觉：每功能一卡片，head 区域 圆角色块图标 + 标题/副标题，body 区域放交互控件。
       功能不裁：原 Settings 全部功能（设备名/空闲阈值/保留天数/语言/自启/备份导入/日志/危险区/检查更新/关于）全部保留。 -->
  <!-- 2026-11-02 @v1.2.12: 修复 - 所有配置提交前先取得权威基线，读取失败不得写入；截图多选阻止冒泡并在单删后清理已选 ID。 -->
  <div class="settings">
    <RulesView v-if="rulesOpen" embedded @close="closeRules" />
    <!-- v1.3.0：标题脱敏 / 使用提醒规则二级编辑页（与「应用归类」子页同模式，
         避免规则列表无限添加把设置页拉长；编辑页内列表限高滚动） -->
    <template v-else-if="subPage === 'titleMask'">
      <div class="setting-card">
        <div class="card-head subpage-head">
          <button class="subpage-back" @click="closeSubPage"><span class="arrow">←</span> {{ t("rules.backToSettings") }}</button>
          <div class="head-text">
            <h3>{{ t("settings.titleMaskTitle") }}</h3>
            <p>{{ t("settings.titleMaskEditorDesc") }}</p>
          </div>
        </div>
        <div class="card-body">
          <p v-if="titleMask.rules.length === 0" class="field-hint">{{ t("settings.titleMaskEmpty") }}</p>
          <div class="rule-scroll">
            <div v-for="(rule, index) in titleMask.rules" :key="rule.id" class="title-mask-rule">
              <select v-model="rule.match_type" class="text-input tm-match" :title="t('settings.titleMaskMatchLabel')">
                <option value="contains">{{ t("settings.titleMaskMatchContains") }}</option>
                <option value="equals">{{ t("settings.titleMaskMatchEquals") }}</option>
                <option value="prefix">{{ t("settings.titleMaskMatchPrefix") }}</option>
                <option value="suffix">{{ t("settings.titleMaskMatchSuffix") }}</option>
                <option value="regex">{{ t("settings.titleMaskMatchRegex") }}</option>
              </select>
              <input
                v-model="rule.pattern"
                type="text"
                class="text-input tm-pattern"
                :placeholder="t('settings.titleMaskPatternPh')"
                spellcheck="false"
              />
              <select v-model="rule.action" class="text-input tm-action" :title="t('settings.titleMaskActionLabel')">
                <option value="hide">{{ t("settings.titleMaskActionHide") }}</option>
                <option value="redact">{{ t("settings.titleMaskActionRedact") }}</option>
              </select>
              <label class="toggle-switch" :class="{ on: rule.enabled }" :title="t('settings.titleMaskRuleEnabled')">
                <input type="checkbox" v-model="rule.enabled" />
                <span class="toggle-slider" />
              </label>
              <button class="ghost-btn" @click="removeTitleMaskRule(index)">
                {{ t("settings.titleMaskRemove") }}
              </button>
            </div>
          </div>
          <p class="field-hint">{{ t("settings.titleMaskPatternHint") }}</p>
          <div class="btn-row">
            <button class="ghost-btn" @click="addTitleMaskRule">
              {{ t("settings.titleMaskAdd") }}
            </button>
            <button class="primary-btn" :disabled="titleMaskSaving" @click="saveTitleMask">
              {{ titleMaskSaving ? t("settings.titleMaskSaving") : t("settings.titleMaskSave") }}
            </button>
          </div>
        </div>
      </div>
    </template>
    <template v-else-if="subPage === 'reminder'">
      <div class="setting-card">
        <div class="card-head subpage-head">
          <button class="subpage-back" @click="closeSubPage"><span class="arrow">←</span> {{ t("rules.backToSettings") }}</button>
          <div class="head-text">
            <h3>{{ t("settings.reminderTitle") }}</h3>
            <p>{{ t("settings.reminderEditorDesc") }}</p>
          </div>
        </div>
        <div class="card-body">
          <p v-if="reminderConfig.rules.length === 0" class="field-hint">{{ t("settings.reminderEmpty") }}</p>
          <div class="rule-scroll">
            <div v-for="(rule, index) in reminderConfig.rules" :key="rule.id" class="reminder-rule">
              <select
                v-model="rule.kind"
                class="text-input rm-kind"
                :title="t('settings.reminderKindLabel')"
                @change="onReminderKindChange(rule)"
              >
                <option value="daily_total_limit">{{ t("settings.reminderKindDailyTotal") }}</option>
                <option value="app_daily_limit">{{ t("settings.reminderKindAppDaily") }}</option>
                <option value="continuous_limit">{{ t("settings.reminderKindContinuous") }}</option>
              </select>
              <template v-if="rule.kind === 'app_daily_limit'">
                <select v-model="rule.process_name" class="text-input rm-app" :title="t('settings.reminderAppLabel')">
                  <option value="" disabled>{{ t("settings.reminderAppPlaceholder") }}</option>
                  <option v-for="a in reminderAppOptions(rule)" :key="a.process_name" :value="a.process_name">
                    {{ a.app_name }}
                  </option>
                </select>
              </template>
              <label class="rm-minutes-wrap">
                <input
                  v-model.number="rule.minutes"
                  type="number"
                  min="1"
                  max="1440"
                  class="text-input rm-minutes"
                  :title="t('settings.reminderMinutesLabel')"
                />
                <span class="rm-unit">{{ t("settings.reminderMinutesUnit") }}</span>
              </label>
              <template v-if="rule.kind === 'continuous_limit'">
                <label class="rm-minutes-wrap" :title="t('settings.reminderBreakResetHint')">
                  <span class="rm-unit">{{ t("settings.reminderBreakResetLabel") }}</span>
                  <input
                    v-model.number="rule.break_reset_minutes"
                    type="number"
                    min="1"
                    max="120"
                    class="text-input rm-minutes"
                  />
                </label>
              </template>
              <label class="toggle-switch" :class="{ on: rule.enabled }" :title="t('settings.reminderRuleEnabled')">
                <input type="checkbox" v-model="rule.enabled" />
                <span class="toggle-slider" />
              </label>
              <button class="ghost-btn" @click="removeReminderRule(index)">
                {{ t("settings.reminderRemove") }}
              </button>
            </div>
          </div>
          <p v-if="reminderConfig.rules.some((r) => r.kind === 'continuous_limit')" class="field-hint">
            {{ t("settings.reminderBreakResetHint") }}
          </p>
          <div class="btn-row">
            <button class="ghost-btn" @click="addReminderRule">{{ t("settings.reminderAdd") }}</button>
            <button class="primary-btn" :disabled="reminderSaving" @click="saveReminder">
              {{ reminderSaving ? t("settings.reminderSaving") : t("settings.reminderSave") }}
            </button>
            <button class="ghost-btn" :disabled="reminderTesting" @click="sendTestReminder">
              {{ reminderTesting ? t("settings.reminderTesting") : t("settings.reminderTest") }}
            </button>
          </div>
        </div>
      </div>
    </template>
    <template v-else>
    <!-- ============ 顶部品牌色横条 + 标题 ============ -->
    <div class="settings-header">
      <div class="header-bar" />
      <h2>设置</h2>
    </div>

    <!-- ============ 语言 ============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-orange">
          <AppIcon name="language" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.languageTitle") }}</h3>
          <p>{{ t("settings.languageDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="radio-pills">
          <label class="radio-pill" :class="{ active: i18n.global.locale.value === 'zh-CN' }">
            <input
              type="radio"
              name="lang"
              value="zh-CN"
              :checked="i18n.global.locale.value === 'zh-CN'"
              @change="onLangChange"
            />
            <span class="radio-dot" />
            <span>简体中文</span>
          </label>
          <label class="radio-pill" :class="{ active: i18n.global.locale.value === 'en-US' }">
            <input
              type="radio"
              name="lang"
              value="en-US"
              :checked="i18n.global.locale.value === 'en-US'"
              @change="onLangChange"
            />
            <span class="radio-dot" />
            <span>English</span>
          </label>
        </div>
      </div>
    </div>

    <!-- ============ 通用（设备名 / 空闲阈值 / 保留天数 / 开机自启）============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-blue">
          <AppIcon name="settings" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.generalTitle") }}</h3>
          <p>{{ t("settings.generalDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="form-row">
          <label>{{ t("settings.deviceName") }}</label>
          <input
            v-model="deviceName"
            type="text"
            class="text-input"
            :placeholder="t('settings.deviceNamePh')"
          />
          <p class="field-hint">{{ t("settings.deviceNameHint") }}</p>
        </div>

        <div class="form-row">
          <label>{{ t("settings.idleThreshold") }}</label>
          <input
            v-model.number="idleMin"
            type="number"
            min="1"
            max="60"
            class="text-input narrow"
          />
          <p class="field-hint">{{ t("settings.idleHint") }}</p>
        </div>

        <div class="form-row">
          <label>{{ t("settings.retention") }}</label>
          <input
            v-model.number="retention"
            type="number"
            min="30"
            max="3650"
            class="text-input narrow"
          />
          <p class="field-hint">{{ t("settings.retentionHint") }}</p>
        </div>

        <div class="form-row row">
          <label>{{ t("settings.autostart") }}</label>
          <label class="toggle-switch" :class="{ on: autostart }">
            <input
              type="checkbox"
              :checked="autostart"
              @change="onAutostart($event)"
            />
            <span class="toggle-slider" />
            <span class="toggle-state">
              {{ autostart ? t("settings.autostartOn") : t("settings.autostartOff") }}
            </span>
          </label>
        </div>

        <div class="card-actions">
          <button class="primary-btn" @click="onSave">
            <AppIcon name="save" :size="14" /> {{ t("settings.save") }}
          </button>
        </div>
      </div>
    </div>

    <!-- ============ 分类规则：应用归类（子页管理）+ 窗口标题脱敏（v1.3.0 合并板块） ============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-orange">
          <AppIcon name="tool" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.rulesTitle") }}</h3>
          <p>{{ t("settings.rulesDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <!-- 应用归类：只放入口，管理在独立子页 -->
        <div class="sub-zone">
          <h4><AppIcon name="tool" :size="14" /> {{ t("settings.rulesCategorySub") }}</h4>
          <div class="form-row row between">
            <span class="field-hint">{{ t("settings.rulesCount", { n: ruleTotal }) }}</span>
            <button class="ghost-btn" @click="openRules">{{ t("settings.rulesManage") }}</button>
          </div>
        </div>
        <!-- 窗口标题脱敏：主卡只留开关与入口，规则编辑在二级页（避免无限拉长） -->
        <div class="sub-zone">
          <h4><AppIcon name="lock" :size="14" /> {{ t("settings.titleMaskTitle") }}</h4>
          <div class="form-row row between">
            <label>
              {{ t("settings.titleMaskEnabled") }}
              <Tooltip :content="t('settings.titleMaskScopeHint')" />
            </label>
            <label class="toggle-switch" :class="{ on: titleMask.enabled }">
              <input type="checkbox" :checked="titleMask.enabled" @change="onTitleMaskToggle($event)" />
              <span class="toggle-slider" />
              <span class="toggle-state">
                {{ titleMask.enabled ? t("settings.statusBarOn") : t("settings.statusBarOff") }}
              </span>
            </label>
          </div>
          <div class="form-row row between">
            <span class="field-hint">{{ t("settings.titleMaskCount", { n: titleMask.rules.length }) }}</span>
            <button class="ghost-btn" @click="openSubPage('titleMask')">{{ t("settings.rulesManage") }}</button>
          </div>
        </div>
      </div>
    </div>

    <!-- ============ 键盘输入统计：明确 opt-in 与隐私边界 ============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-green">
          <AppIcon name="keyRound" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.keyboardTitle") }}</h3>
          <p>{{ t("settings.keyboardDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="form-row row between">
          <label>{{ t("settings.keyboardTitle") }}</label>
          <label class="toggle-switch" :class="{ on: keyboardConfig.enabled }">
            <input
              type="checkbox"
              :checked="keyboardConfig.enabled"
              :disabled="!keyboardLoaded || keyboardSaving || keyboardConfig.status === 'unsupported'"
              @change="onKeyboardToggle"
            />
            <span class="toggle-slider" />
          </label>
        </div>
        <p class="field-hint" v-if="keyboardConfig.status === 'ready'">
          {{ t("settings.keyboardPrivacy") }}
          <Tooltip :content="t('settings.keyboardPrivacyDetail')" />
        </p>
        <p class="field-hint" v-else-if="keyboardConfig.status === 'permission_required'">
          {{ t("settings.keyboardPermission") }}
          <button v-if="IS_MAC" class="ghost-btn" @click="onPermOpenInputMonitoring">{{ t("settings.permOpenSettings") }}</button>
          <button class="ghost-btn" :disabled="keyboardSaving" @click="retryKeyboardEnable">{{ t("settings.keyboardRetry") }}</button>
        </p>
        <p class="field-hint" v-else-if="keyboardConfig.status === 'unsupported'">{{ t("settings.keyboardUnsupported") }}</p>
        <p class="field-hint" v-else>
          {{ t("settings.keyboardPrivacy") }}
          <Tooltip :content="t('settings.keyboardPrivacyDetail')" />
        </p>
      </div>
    </div>

    <!-- ============ 状态栏（v0.7.6：总开关 + 3 个子项复选框）============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-orange">
          <AppIcon name="tool" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.statusBarTitle") }}</h3>
          <p>{{ t("settings.statusBarDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <!-- 总开关：启用状态栏（v1.3.0：冗长提示改「?」详情，排版与其他板块统一） -->
        <div class="form-row row between">
          <label>
            {{ t("settings.statusBarEnabled") }}
            <Tooltip :content="t('settings.statusBarHint')" />
          </label>
          <label class="toggle-switch" :class="{ on: statusBarConfig.enabled }">
            <input
              type="checkbox"
              :checked="statusBarConfig.enabled"
              @change="onStatusBarEnabled($event)"
            />
            <span class="toggle-slider" />
            <span class="toggle-state">
              {{ statusBarConfig.enabled ? t("settings.statusBarOn") : t("settings.statusBarOff") }}
            </span>
          </label>
        </div>

        <!-- 3 个子项复选框（仅启用时可交互） -->
        <div class="sub-zone" :class="{ disabled: !statusBarConfig.enabled }">
          <div class="form-row row between">
            <label>{{ t("settings.statusBarShowCpu") }}</label>
            <input
              type="checkbox"
              class="check-input"
              :checked="statusBarConfig.show_cpu"
              :disabled="statusBarChildrenDisabled"
              @change="onStatusBarItem($event, 'show_cpu')"
            />
          </div>
          <div class="form-row row between">
            <label>{{ t("settings.statusBarShowMem") }}</label>
            <input
              type="checkbox"
              class="check-input"
              :checked="statusBarConfig.show_mem"
              :disabled="statusBarChildrenDisabled"
              @change="onStatusBarItem($event, 'show_mem')"
            />
          </div>
          <!-- v0.7.7（2026-09-10）：磁盘占用（取系统盘；三平台均已支持采样，默认关） -->
          <div class="form-row row between">
            <label>{{ t("settings.statusBarShowDisk") }}</label>
            <input
              type="checkbox"
              class="check-input"
              :checked="statusBarConfig.show_disk"
              :disabled="statusBarChildrenDisabled"
              @change="onStatusBarItem($event, 'show_disk')"
            />
          </div>
          <div class="form-row">
            <label>
              {{ t("settings.diskScope") }}
              <Tooltip :content="t('settings.diskScopeHint')" />
            </label>
            <select v-model="diskMode" class="text-input" :disabled="statusBarChildrenDisabled">
              <option value="system">{{ t("settings.diskScopeSystem") }}</option>
              <option value="all">{{ t("settings.diskScopeAll") }}</option>
              <option v-for="v in diskVolumes" :key="v.mount" :value="v.mount">{{ v.mount }}</option>
            </select>
          </div>
          <div class="form-row row between">
            <label>{{ t("settings.statusBarShowNet") }}</label>
            <input
              type="checkbox"
              class="check-input"
              :checked="statusBarConfig.show_net"
              :disabled="statusBarChildrenDisabled"
              @change="onStatusBarItem($event, 'show_net')"
            />
          </div>

          <!-- v0.7.6：悬浮指标条（2026-09-10 起受「启用状态栏」总开关统管，随子项一并置灰；
               可拖拽，全屏自动隐藏。旧设计「独立于总开关」作废——死开关体验，见 CHANGELOG） -->
          <div class="form-row row between">
            <label>
              {{ t("settings.statusBarFloat") }}
              <Tooltip :content="t('settings.statusBarFloatHint')" />
            </label>
            <input
              type="checkbox"
              class="check-input"
              :checked="statusBarConfig.float_enabled"
              :disabled="statusBarChildrenDisabled"
              @change="onStatusBarItem($event, 'float_enabled')"
            />
          </div>

          <!-- v1.2.2（2026-10-21）：液态玻璃外观。
               受三重门控：① 总开关启用；② 浮窗本身开启（玻璃只作用于浮窗）；
               ③ `supported`（老系统 / Linux 无系统材质 → 置灰并给出原因）。
               开关值随正式配置一起提交，Rust 侧 set_status_bar_config 检测到翻转后
               会立刻重新应用/清除材质并同步窗口高度，无需额外 IPC。 -->
          <div class="form-row row between">
            <label>
              {{ t("settings.statusBarGlass") }}
              <Tooltip :content="glassHint" />
            </label>
            <input
              type="checkbox"
              class="check-input"
              :checked="statusBarConfig.float_glass"
              :disabled="!statusBarConfig.enabled || !statusBarConfig.float_enabled || !glassSupported"
              :title="glassReason"
              @change="onStatusBarItem($event, 'float_glass')"
            />
          </div>
        </div>

        <!-- 质量探测与公网信息查询分别 opt-in；保存时提交同一份权威双字段快照。 -->
        <div class="sub-zone network-probe-settings">
          <div class="form-row row between">
            <label>
              {{ t("settings.networkProbeEnabled") }}
              <Tooltip :content="networkProbeHintText" />
            </label>
            <label class="toggle-switch" :class="{ on: networkProbeConfig.enabled }">
              <input
                type="checkbox"
                :checked="networkProbeConfig.enabled"
                :disabled="!networkProbeLoaded || networkProbeSaving"
                :aria-label="t('settings.networkProbeEnabled')"
                @change="onNetworkProbeToggle($event, 'enabled')"
              />
              <span class="toggle-slider" />
              <span class="toggle-state">
                {{ networkProbeConfig.enabled ? t("settings.statusBarOn") : t("settings.statusBarOff") }}
              </span>
            </label>
          </div>

          <div class="form-row row between network-public-ip-row">
            <label>
              {{ t("settings.networkPublicIpEnabled") }}
              <Tooltip :content="t('settings.networkPublicIpHint')" />
            </label>
            <label class="toggle-switch" :class="{ on: networkProbeConfig.public_ip_enabled }">
              <input
                type="checkbox"
                :checked="networkProbeConfig.public_ip_enabled"
                :disabled="!networkProbeLoaded || networkProbeSaving"
                :aria-label="t('settings.networkPublicIpEnabled')"
                @change="onNetworkProbeToggle($event, 'public_ip_enabled')"
              />
              <span class="toggle-slider" />
              <span class="toggle-state">
                {{ networkProbeConfig.public_ip_enabled ? t("settings.statusBarOn") : t("settings.statusBarOff") }}
              </span>
            </label>
          </div>
        </div>
      </div>
    </div>

    <!-- ============ 屏幕截图（v0.8.0）============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-pink">
          <AppIcon name="crop" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.shotTitle") }}</h3>
          <p>{{ t("settings.shotDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="form-row row between">
          <label>{{ t("settings.shotEnabled") }}</label>
          <label class="toggle-switch" :class="{ on: shotConfig.enabled }">
            <input type="checkbox" :checked="shotConfig.enabled" @change="onShotEnabled($event)" />
            <span class="toggle-slider" />
            <span class="toggle-state">
              {{ shotConfig.enabled ? t("settings.statusBarOn") : t("settings.statusBarOff") }}
            </span>
          </label>
        </div>

        <div class="sub-zone" :class="{ disabled: !shotConfig.enabled }">
          <!-- 快捷键：点击后**直接按下组合键**即录入。
               v0.8.0 初版是个纯文本框，用户按组合键时修饰键不产生字符 → 看起来"设置不了"；
               而且当时 Rust 无论注册成败都返回成功，填了被占用的组合也显示"已设置"，
               实际快捷键是死的 → 这就是「快捷键无法设置」的两条根因。 -->
          <div class="form-row row between">
            <label>{{ t("settings.shotShortcut") }}</label>
            <div class="hotkey-row">
              <button
                ref="hotkeyBtnEl"
                class="hotkey-btn"
                :class="{ recording: hotkeyRecording, invalid: !!hotkeyError }"
                :disabled="!shotConfig.enabled"
                @click="startHotkeyRecording"
                @blur="stopHotkeyRecording"
                @keydown="onHotkeyKeydown"
              >
                <template v-if="hotkeyRecording">{{ hotkeyPreview || t("settings.shotShortcutRecording") }}</template>
                <template v-else>{{ formatHotkey(shotConfig.shortcut) }}</template>
              </button>
              <button class="ghost-btn" :disabled="!shotConfig.enabled" @click="resetHotkey">
                {{ t("settings.shotShortcutReset") }}
              </button>
            </div>
          </div>
          <p v-if="hotkeyError" class="field-hint field-hint--error">{{ hotkeyError }}</p>
          <p class="field-hint">
            {{ t("settings.shotShortcutShort") }}
            <Tooltip :content="t('settings.shotShortcutHint')" />
          </p>

          <div class="form-row row between">
            <label>{{ t("settings.shotAutoSave") }}</label>
            <input
              type="checkbox"
              class="check-input"
              :checked="shotConfig.auto_save"
              :disabled="!shotConfig.enabled"
              @change="onShotToggle($event, 'auto_save')"
            />
          </div>
          <p class="field-hint">
            {{ t("settings.shotAutoSaveShort") }}
            <Tooltip :content="t('settings.shotAutoSaveHint')" />
          </p>

          <!-- v0.9.0：取字引擎切换（标准 = 系统内置 / 增强 = PaddleOCR-ONNX 本地模型）。
               「标准」在 Windows = WinRT、macOS = 系统 Vision；Linux 暂无，此时置灰。
               「增强」只在**模型缺失**（= 安装不完整）时置灰；运行库缺失不是禁用理由
               —— macOS / Linux 的运行库本就不随包，得靠选中「增强」才触发后台下载。 -->
          <p class="zone-title">{{ t("settings.shotOcrEngine") }}</p>
          <div class="engine-picker">
            <label
              class="engine-opt"
              :class="{ on: shotConfig.ocr_engine === 'system', off: ocrInfo && !ocrInfo.system_available }"
            >
              <input
                type="radio"
                name="ocr-engine"
                value="system"
                :checked="shotConfig.ocr_engine === 'system'"
                :disabled="!shotConfig.enabled || (!!ocrInfo && !ocrInfo.system_available)"
                @change="onOcrEngine('system')"
              />
              <b>{{ t("settings.shotOcrEngineSystem") }}</b>
              <span>{{ systemEngineShort }}<Tooltip :content="systemEngineDesc" /></span>
            </label>
            <label
              class="engine-opt"
              :class="{ on: shotConfig.ocr_engine === 'enhanced', off: ocrInfo && !ocrInfo.enhanced_models_ready }"
            >
              <input
                type="radio"
                name="ocr-engine"
                value="enhanced"
                :checked="shotConfig.ocr_engine === 'enhanced'"
                :disabled="!shotConfig.enabled || !enhancedSelectable"
                @change="onOcrEngine('enhanced')"
              />
              <b>{{ t("settings.shotOcrEngineEnhanced") }}</b>
              <span>
                {{ t("settings.shotOcrEngineEnhancedShort") }}
                <Tooltip :content="t('settings.shotOcrEngineEnhancedDesc')" />
              </span>
            </label>
          </div>
          <p class="field-hint">
            {{ ocrEngineShortHint }}
            <Tooltip v-if="ocrEngineShortHint !== ocrEngineHint" :content="ocrEngineHint" />
          </p>

          <p class="zone-title">{{ t("settings.shotExportStyle") }}</p>
          <div class="form-row row between">
            <label>{{ t("settings.shotRadius") }} · {{ shotConfig.corner_radius }}px</label>
            <input
              v-model.number="shotConfig.corner_radius"
              class="range-input"
              type="range"
              min="0"
              max="40"
              step="2"
              :disabled="!shotConfig.enabled"
              @change="persistShotConfig('corner_radius')"
            />
          </div>
          <!-- v1.2.2：投影开关已移除（功能整体下线），此处只留圆角 -->
          <p class="field-hint">
            {{ t("settings.shotRadiusShort") }}
            <Tooltip :content="t('settings.shotRadiusHint')" />
          </p>

          <div class="form-row row between">
            <label>{{ t("settings.shotMaxCount") }}</label>
            <input
              v-model.number="shotConfig.max_count"
              class="text-input narrow"
              type="number"
              min="10"
              max="5000"
              :disabled="!shotConfig.enabled"
              @change="persistShotConfig('max_count')"
            />
          </div>
          <p class="field-hint">
            {{ t("settings.shotMaxCountShort") }}
            <Tooltip :content="t('settings.shotMaxCountHint')" />
          </p>

          <div class="form-row row between">
            <label>{{ t("settings.shotDir") }}</label>
            <div class="dir-row">
              <span class="path-text" :title="shotDir">{{ shotDir || "—" }}</span>
              <button class="ghost-btn" @click="openShotDir">{{ t("settings.shotOpenDir") }}</button>
            </div>
          </div>

          <!-- v1.2.2：移除「立即截图」按钮 —— 触发入口保留在浮窗胶囊与全局快捷键，
               设置页不该成为第三个讲不清"按了会发生什么"的入口。 -->
          <!-- v1.1.0：延时截图（借鉴 Snapzy）——倒计时后进入正常截图，可先摆好界面 -->
          <div class="form-row row between">
            <label>
              {{ t("settings.shotDelay") }}
              <Tooltip :content="t('settings.shotDelayHint')" />
            </label>
            <div class="btn-row">
              <button
                v-for="sec in [3, 5, 10]"
                :key="sec"
                class="ghost-btn"
                :disabled="!shotConfig.enabled"
                @click="onShotDelayed(sec)"
              >
                {{ sec }}s
              </button>
            </div>
          </div>
        </div>

        <!-- 截图历史（缩略图按需拉取，避免一次把 200 张全读进内存） -->
        <p class="zone-title">{{ t("settings.shotHistory") }}</p>
        <p v-if="shotHistory.length === 0" class="field-hint">{{ t("settings.shotHistoryEmpty") }}</p>
        <template v-else>
          <div class="shot-toolbar">
            <button class="ghost-btn" @click="toggleShotSelecting">
              {{ shotSelecting ? t("settings.shotSelectDone") : t("settings.shotSelect") }}
            </button>
            <template v-if="shotSelecting">
              <button class="ghost-btn" @click="selectAllShots">{{ t("settings.shotSelectAll") }}</button>
              <button class="ghost-btn" @click="clearShotSelection">{{ t("settings.shotSelectNone") }}</button>
              <span class="shot-sel-count">{{ t("settings.shotSelected", { n: selectedShotIds.length }) }}</span>
              <button
                class="danger-btn"
                :disabled="selectedShotIds.length === 0"
                @click="deleteSelectedShots"
              >
                {{ t("settings.shotDeleteSelected") }} ({{ selectedShotIds.length }})
              </button>
            </template>
          </div>
          <div class="shot-grid">
            <figure
              v-for="s in shotHistory"
              :key="s.id"
              class="shot-item"
              :class="{ selected: shotSelecting && selectedShotIds.includes(s.id), selectable: shotSelecting }"
              @click="shotSelecting && toggleShotSelect(s.id)"
            >
              <label v-if="shotSelecting" class="shot-check" @click.prevent.stop="toggleShotSelect(s.id)">
                <input type="checkbox" :checked="selectedShotIds.includes(s.id)" />
              </label>
              <img v-if="shotThumbs[s.id]" class="shot-img" :src="shotThumbs[s.id]" :alt="s.file_name" />
              <div v-else class="shot-img shot-img--empty"></div>
              <figcaption class="shot-cap">
                <span class="shot-meta">{{ s.width }}×{{ s.height }} · {{ formatBytes(s.bytes) }}</span>
                <span class="shot-meta shot-date">{{ s.created_at.slice(0, 16).replace("T", " ") }}</span>
                <span class="shot-actions">
                  <button class="ghost-btn" @click.stop="revealShot(s.id)">{{ t("settings.shotReveal") }}</button>
                  <button class="danger-btn" @click.stop="deleteShot(s.id)">{{ t("settings.shotDelete") }}</button>
                </span>
              </figcaption>
            </figure>
          </div>
          <!-- v1.1.1：加载更多（分页追加），与 max_count 解耦 -->
          <div v-if="shotHasMore" class="shot-more">
            <button class="ghost-btn" :disabled="shotLoadingMore" @click="loadMoreShots">
              {{ shotLoadingMore ? t("settings.shotLoading") : t("settings.shotLoadMore") }}
            </button>
          </div>
        </template>
      </div>
    </div>

    <!-- ============ v1.2.10：权限中心 ============
         为什么放在截图卡片之后：本应用在 macOS 上真正需要的唯一授权就是「屏幕录制」，
         且它只服务截图取字与窗口标题 —— 与截图功能语义相邻，用户排查截图问题时
         视线不用跳。
         为什么只读展示 + 手动刷新、不做自动轮询：Rust 的 check_permissions 在未放行时
         会跑 codesign / xattr 两个子进程做诊断（见 commands/platform/macos.rs 的警告），
         接进轮询等于每 2 秒 fork 两个进程。用户在系统设置里改完授权后点一下「刷新」即可。 -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-green">
          <AppIcon name="lock" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.permissionCenterTitle") }}</h3>
          <p>{{ t("settings.permissionCenterDesc") }}</p>
        </div>
        <button v-if="IS_MAC" class="ghost-btn perm-refresh" @click="loadPermissions">
          <AppIcon name="refresh" :size="14" />
          {{ t("settings.permRefresh") }}
        </button>
      </div>
      <div class="card-body">
        <!-- 非 macOS 抓屏不需要 TCC 授权，卡片只留一句结论，不摆永远显示「已授权」的假开关 -->
        <p v-if="!IS_MAC" class="field-hint perm-hint-nomac">{{ t("settings.permNotRequired") }}</p>
        <template v-else>
        <!-- 屏幕录制 -->
        <div class="perm-row">
          <div class="perm-main">
            <span class="perm-label">{{ t("settings.permScreenCapture") }}</span>
            <span
              v-if="permissions"
              class="perm-badge"
              :class="permissions.screen_capture ? 'ok' : 'bad'"
            >
              <i class="perm-dot" />{{
                permissions.screen_capture ? t("settings.permGranted") : t("settings.permNotGranted")
              }}
            </span>
            <span v-else class="perm-badge pending">…</span>
            <div class="perm-actions">
              <button
                v-if="!permissions || !permissions.screen_capture"
                class="ghost-btn"
                @click="onPermGrantScreen"
              >
                {{ t("settings.permGrant") }}
              </button>
              <button class="ghost-btn" @click="onPermResetRestartFor('screen_capture')">
                {{ t("settings.permResetRestart") }}
              </button>
            </div>
          </div>
          <p class="field-hint">{{ t("settings.permScreenCaptureDesc") }}</p>
        </div>
        <!-- 辅助功能 -->
        <div class="perm-row">
          <div class="perm-main">
            <span class="perm-label">{{ t("settings.permAccessibility") }}</span>
            <span
              v-if="permissions"
              class="perm-badge"
              :class="permissions.accessibility ? 'ok' : 'bad'"
            >
              <i class="perm-dot" />{{
                permissions.accessibility ? t("settings.permGranted") : t("settings.permNotGranted")
              }}
            </span>
            <span v-else class="perm-badge pending">…</span>
            <div class="perm-actions">
              <button class="ghost-btn" @click="onPermOpenAccessibility">
                {{ t("settings.permOpenSettings") }}
              </button>
              <!-- v1.2.11：辅助功能此前只有「去系统设置」—— 用户在系统设置里
                   关了又开、删了又加都无效时（TCC 记录指向旧 cdhash），界面上
                   没有任何清除手段。现在两行各清各的服务。 -->
              <button class="ghost-btn" @click="onPermResetRestartFor('accessibility')">
                {{ t("settings.permResetRestart") }}
              </button>
            </div>
          </div>
          <p class="field-hint">{{ t("settings.permAccessibilityDesc") }}</p>
        </div>
        <!-- 输入监控（v1.2.15）：键盘计数在 macOS 需要这项，且缺权限时系统只弹一次框，
             被拒后列表里可能根本没有本应用条目 —— 没有这一行，用户就没有自查入口。 -->
        <div class="perm-row">
          <div class="perm-main">
            <span class="perm-label">{{ t("settings.permInputMonitoring") }}</span>
            <span
              v-if="permissions"
              class="perm-badge"
              :class="permissions.input_monitoring ? 'ok' : 'bad'"
            >
              <i class="perm-dot" />{{
                permissions.input_monitoring ? t("settings.permGranted") : t("settings.permNotGranted")
              }}
            </span>
            <span v-else class="perm-badge pending">…</span>
            <div class="perm-actions">
              <button class="ghost-btn" @click="onPermOpenInputMonitoring">
                {{ t("settings.permOpenSettings") }}
              </button>
              <button class="ghost-btn" @click="onPermResetRestartFor('input_monitoring')">
                {{ t("settings.permResetRestart") }}
              </button>
            </div>
          </div>
          <p class="field-hint">{{ t("settings.permInputMonitoringDesc") }}</p>
        </div>
        <!-- 系统设置里开关开着、这里仍显示未授权 —— 这是 ad-hoc 签名的典型症状，
             不解释用户只会反复点「去授权」而不理解为什么没用。

             v1.2.11 修正：原条件是 `!permissions.screen_capture`，**漏掉了最常见的
             「辅助功能未授权 + 录屏已授权」**（本次用户反馈的正是这种）。那段文案
             本该解释「为什么开关开着仍报未授权」，却偏偏在这种场景下不显示。
             反过来在「录屏未授权」时显示也不对 —— 那条的处置是「去授权」。 -->
        <p v-if="permissions && !permissions.accessibility" class="field-hint perm-hint-warn">
          {{ t("settings.permRevokedHint") }}
        </p>
        <p
          v-if="permissions && !permissions.screen_capture"
          class="field-hint perm-hint-warn"
        >
          {{ t("settings.permScreenCaptureRevokedHint") }}
        </p>
        </template>
      </div>
    </div>

    <!-- ============ 设备 ID ============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-blue">
          <AppIcon name="keyRound" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.deviceIdTitle") }}</h3>
          <p>{{ t("settings.deviceIdDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="id-bar">
          <code class="id-mono">{{ settings.device_id || "—" }}</code>
          <div class="id-actions">
            <button class="ghost-btn" @click="copy(settings.device_id || '')">
              <AppIcon name="copy" :size="14" /> {{ t("common.copy") }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- ============ 备份与多设备合并 ============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-green">
          <AppIcon name="database" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.backupMerge") }}</h3>
          <p>{{ t("settings.backupHint") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="btn-row">
          <button class="ghost-btn" @click="onExport">
            <AppIcon name="download" :size="14" /> {{ t("settings.export") }}
          </button>
          <!-- v1.3.0（P7-D）：CSV 导出，本地生成；JSON 备份/导入格式不变 -->
          <button class="ghost-btn" @click="onExportCsv('sessions')">
            <AppIcon name="download" :size="14" /> {{ t("settings.exportCsvSessions") }}
          </button>
          <button class="ghost-btn" @click="onExportCsv('daily')">
            <AppIcon name="download" :size="14" /> {{ t("settings.exportCsvDaily") }}
          </button>
          <button class="ghost-btn" @click="pickImport">
            <AppIcon name="upload" :size="14" /> {{ t("settings.import") }}
          </button>
          <input
            ref="fileInput"
            type="file"
            accept="application/json,.json"
            hidden
            @change="onImport"
          />
        </div>

        <!-- v0.7.2 本地自动备份（参考微信桌面版：本地落盘 JSON，用户自行拷到云盘即"云备份"） -->
        <div class="sub-zone">
          <h4>
            <AppIcon name="clock" :size="14" />
            {{ t("settings.autoBackup") }}
            <Tooltip :content="t('settings.autoBackupDesc')" />
          </h4>
          <div class="form-row row">
            <label>{{ t("settings.autoBackupOn") }}</label>
            <label class="toggle-switch" :class="{ on: backupConfig.enabled }">
              <input
                type="checkbox"
                :checked="backupConfig.enabled"
                @change="onToggleAutoBackup"
              />
              <span class="toggle-slider" />
              <span class="toggle-state">
                {{ backupConfig.enabled ? t("settings.autostartOn") : t("settings.autostartOff") }}
              </span>
            </label>
          </div>

          <div class="form-row">
            <label>
              {{ t("settings.backupPath") }}
              <Tooltip :content="t('settings.backupPathHint')" />
            </label>
            <div class="path-row">
              <input
                v-model="backupConfig.path"
                type="text"
                class="text-input"
                :placeholder="t('settings.backupPathPh')"
                readonly
              />
              <button class="ghost-btn" @click="chooseBackupFolder">
                <AppIcon name="folder" :size="14" /> {{ t("settings.chooseFolder") }}
              </button>
            </div>
          </div>

          <div class="form-row">
            <label>
              {{ t("settings.backupKeep") }}
              <Tooltip :content="t('settings.backupKeepHint')" />
            </label>
            <input
              v-model.number="backupConfig.keep_days"
              type="number"
              min="1"
              max="3650"
              class="text-input narrow"
              @change="onBackupKeepDays"
            />
          </div>

          <div class="form-row row between">
            <span class="last-backup">
              {{ t("settings.backupLast") }}
              <b>{{ backupConfig.last_date || t("settings.backupNever") }}</b>
            </span>
            <button class="primary-btn" :disabled="backupBusy" @click="onBackupNow">
              <AppIcon name="download" :size="14" />
              {{ backupBusy ? t("settings.backingUp") : t("settings.backupNow") }}
            </button>
          </div>
        </div>

        <div class="sub-zone">
          <h4>
            <AppIcon name="tool" :size="14" />
            {{ t("settings.diag") }}
            <Tooltip :content="t('settings.diagHint')" />
          </h4>
          <p class="field-hint" v-if="logSize !== null" v-html="t('settings.logSize', { size: formatBytes(logSize) })" />
          <div class="btn-row">
            <button class="ghost-btn" @click="exportLogs">
              <AppIcon name="clipboard" :size="14" /> {{ t("settings.exportLogs") }}
            </button>
            <button class="ghost-btn" @click="revealLogDir">
              <AppIcon name="folder" :size="14" /> {{ t("settings.openLogDir") }}
            </button>
            <button class="ghost-btn" @click="refreshLogSize">
              <AppIcon name="refresh" :size="14" /> {{ t("settings.refresh") }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- ============ v1.3.0（P7-B）：窗口标题脱敏 ============ -->
    <!-- ============ v1.3.0（P7-C）：使用提醒 ============ -->
    <!-- 窗口标题脱敏已并入上方「分类规则」板块（v1.3.0 UI 整理） -->

    <!-- 三类规则：每日总时长上限 / 单应用每日上限 / 连续使用休息；同一规则同一天只提醒一次 -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-orange">
          <AppIcon name="clock" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.reminderTitle") }}</h3>
          <p>{{ t("settings.reminderDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="form-row row between">
          <label>
            {{ t("settings.reminderEnabled") }}
            <Tooltip :content="t('settings.reminderPlatformHint')" />
          </label>
          <label class="toggle-switch" :class="{ on: reminderConfig.enabled }">
            <input type="checkbox" :checked="reminderConfig.enabled" @change="onReminderToggle($event)" />
            <span class="toggle-slider" />
            <span class="toggle-state">
              {{ reminderConfig.enabled ? t("settings.statusBarOn") : t("settings.statusBarOff") }}
            </span>
          </label>
        </div>

        <!-- 规则编辑在二级页（避免无限添加拉长设置页） -->
        <div class="sub-zone">
          <h4><AppIcon name="clock" :size="14" /> {{ t("settings.reminderRules") }}</h4>
          <div class="form-row row between">
            <span class="field-hint">{{ t("settings.reminderCount", { n: reminderConfig.rules.length }) }}</span>
            <button class="ghost-btn" @click="openSubPage('reminder')">{{ t("settings.rulesManage") }}</button>
          </div>
        </div>
      </div>
    </div>

    <!-- ============ 检查更新 ============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-blue">
          <AppIcon name="refresh" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.updateTitle") }}</h3>
          <p>{{ t("settings.updateDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="btn-row btn-row-end">
          <button class="primary-btn outline" :disabled="checking" @click="onCheckUpdate">
            <AppIcon name="refresh" :size="14" />
            {{ checking ? t("settings.checking") : t("settings.checkUpdate") }}
          </button>
        </div>
        <p v-if="updateResult" class="field-hint" :class="{ outdated: updateResult.has_update }">
          <template v-if="updateResult.has_update">
            {{ t("settings.foundNew") }} <b>v{{ updateResult.latest }}</b>（当前 v{{ updateResult.current }}）
            <!--
              v1.2.11：能应用内升级时给「一键升级」，否则退回「去下载」。
              两个按钮**互斥**而不是并列：对可升级用户，「去下载」是多余的绕路；
              对不可升级用户（macOS / deb / rpm），「一键升级」根本不该出现 ——
              显示了再报错是多余的一次失败交互。
            -->
            <button v-if="nativeUpdate" class="link-btn" :disabled="installing" @click="onInstallUpdate">
              {{ installing ? t("settings.updating") : t("settings.updateNow") }}
            </button>
            <button v-else class="link-btn" @click="goDownload(updateResult.url)">
              {{ t("settings.goDownload") }}
            </button>
          </template>
          <template v-else>
            {{ t("settings.upToDate", { current: updateResult.current }) }}
          </template>
        </p>
        <!-- 下载/安装进度。仅应用内升级路径会出现；Windows 装完进程即退出，进度条是最后的画面。 -->
        <p v-if="installing" class="field-hint">
          {{ progressText }}
        </p>
      </div>
    </div>

    <!-- ============ 关于 ============ -->
    <div class="setting-card">
      <div class="card-head">
        <div class="head-icon icon-blue">
          <AppIcon name="info" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.about") }}</h3>
          <p>{{ t("settings.aboutDesc") }}</p>
        </div>
      </div>
      <div class="card-body about-list">
        <div class="meta-row">
          <span class="meta-label">{{ t("settings.appVersion") }}</span>
          <span class="meta-value mono">{{ version }}</span>
        </div>
        <div class="meta-row">
          <span class="meta-label">{{ t("settings.deviceId") }}</span>
          <span class="meta-value mono">{{ settings.device_id || "—" }}</span>
        </div>
        <div class="meta-row">
          <span class="meta-label">{{ t("settings.storageLabel") }}</span>
          <span class="meta-value">{{ t("settings.storage") }}</span>
        </div>
      </div>
    </div>

    <!-- ============ 危险区 ============ -->
    <div class="setting-card danger-card">
      <div class="card-head">
        <div class="head-icon icon-red">
          <AppIcon name="warning" :size="20" />
        </div>
        <div class="head-text">
          <h3>{{ t("settings.danger") }}</h3>
          <p>{{ t("settings.dangerZoneDesc") }}</p>
        </div>
      </div>
      <div class="card-body">
        <div class="btn-row">
          <button class="danger-btn" @click="confirmCleanAll">
            <AppIcon name="trash" :size="14" />
            {{ t("settings.cleanOld", { days: retention }) }}
          </button>
          <button class="danger-btn" @click="openDevicePrune">
            <AppIcon name="trash" :size="14" /> {{ t("settings.pruneByDevice") }}
          </button>
          <!-- v1.3.3：清除键盘统计移入危险区（原在键盘统计卡片内，属于不可逆数据清理） -->
          <button class="danger-btn" @click="confirmClearKeyboard">
            <AppIcon name="trash" :size="14" /> {{ t("settings.keyboardClear") }}
          </button>
        </div>
        <p class="danger-hint">{{ t("settings.dangerHint") }}</p>
      </div>
    </div>

    <!-- ============ 通用反馈/确认弹窗 ============ -->
    <Modal
      v-model="alertOpen"
      :type="alertType"
      :title="alertTitle"
      :message="alertMsg"
      :confirm-text="alertConfirmText || t('common.confirm')"
      :cancel-text="alertType === 'info' ? '' : t('common.cancel')"
      width="420px"
      @confirm="onAlertConfirm"
    >
      <!--
        截图缺「屏幕录制」权限时，footer 多一个「重启应用」。
        原因：macOS 的 TCC 授权**只对新启动的进程生效** —— 用户在系统设置里把开关打开后，
        当前进程依然拿不到授权，现象就是「系统设置里明明是开着的，应用却一直说没权限」。
        这里给一键重启，用户不必自己 Cmd+Q 再打开（多数人不会这么做，于是卡成死循环）。

        ⚠️ 覆盖 footer 后，Modal 自带的按钮不再渲染 —— 下面 else 分支必须复刻它原本的
        行为（confirm/warn 显示「取消 + 确定」，info 只显示「确定」），否则弹窗会没有按钮。
      -->
      <template #footer>
        <template v-if="alertPermRestart">
          <button class="modal-btn cancel" @click="alertOpen = false">{{ t("common.cancel") }}</button>
          <button class="modal-btn cancel" @click="onAlertRestart">{{ t("settings.shotPermFix") }}</button>
          <button class="modal-btn primary" @click="onAlertConfirm">
            {{ alertConfirmText || t("common.confirm") }}
          </button>
        </template>
        <template v-else>
          <button v-if="alertType !== 'info'" class="modal-btn cancel" @click="alertOpen = false">
            {{ t("common.cancel") }}
          </button>
          <button class="modal-btn primary" @click="onAlertConfirm">
            {{ alertConfirmText || t("common.confirm") }}
          </button>
        </template>
      </template>
    </Modal>

    <!-- ============ 导出成功后的弹窗 ============ -->
    <Modal
      v-model="exportDialogOpen"
      type="info"
      :title="exportDialogTitle || t('settings.exportedBackup')"
      :message="t('settings.exportedMsg', { path: exportPath })"
      :confirm-text="t('common.confirm')"
      cancel-text=""
      width="520px"
    >
      <template #footer>
        <button class="modal-btn cancel" @click="reveal(exportPath)">{{ t("common.revealInFM") }}</button>
        <button class="modal-btn cancel" @click="copy(exportPath)">{{ t("common.copyPath") }}</button>
        <button class="modal-btn primary" @click="exportDialogOpen = false">{{ t("common.close") }}</button>
      </template>
    </Modal>

    <!-- ============ 日志导出成功后的弹窗 ============ -->
    <Modal
      v-model="logExportDialogOpen"
      type="info"
      :title="t('settings.logExported')"
      :message="t('settings.logExportedMsg', { path: logExportPath })"
      :confirm-text="t('common.confirm')"
      cancel-text=""
      width="520px"
    >
      <template #footer>
        <button class="modal-btn cancel" @click="reveal(logExportPath)">{{ t("common.revealInFM") }}</button>
        <button class="modal-btn cancel" @click="copy(logExportPath)">{{ t("common.copyPath") }}</button>
        <button class="modal-btn primary" @click="logExportDialogOpen = false">{{ t("common.close") }}</button>
      </template>
    </Modal>

    <!-- ============ 按设备清理弹窗 ============ -->
    <Modal
      v-model="pruneDialogOpen"
      type="warn"
      :title="t('settings.pruneTitle')"
      :message="t('settings.pruneMsg')"
      :confirm-text="selectedDeviceIds.length === 0 ? t('settings.pruneAllConfirm') : t('settings.pruneNConfirm', { n: selectedDeviceIds.length })"
      :cancel-text="t('common.cancel')"
      width="640px"
      @confirm="onConfirmPruneByDevice"
    >
      <div class="device-list">
        <div v-if="deviceStats.length === 0" class="empty">
          {{ t("settings.loading") }}
        </div>
        <div v-else>
          <label
            v-for="d in deviceStats"
            :key="d.device_id"
            class="device-row"
            :class="{ checked: selectedDeviceIds.includes(d.device_id) }"
          >
            <input
              type="checkbox"
              :value="d.device_id"
              v-model="selectedDeviceIds"
            />
            <div class="device-info">
              <div class="device-name">
                {{ d.device_name || d.device_id }}
                <span v-if="d.device_id === settings.device_id" class="self-tag">{{ t("settings.selfTag") }}</span>
                <span
                  v-else-if="!d.device_name || d.device_name === d.device_id"
                  class="default-tag"
                  :title="t('settings.unnamedTip', '该设备没有设置名称（可能是从旧版备份导入的数据）')"
                >{{ t("settings.unnamed") }}</span>
              </div>
              <div class="device-meta">
                <span class="mono">{{ d.device_id }}</span>
                <span>·</span>
                <span>{{ formatSeconds(d.total_seconds) }}</span>
                <span>·</span>
                <span>{{ t("settings.sessions", { n: d.session_count }) }}</span>
                <span v-if="d.earliest_date">·</span>
                <span v-if="d.earliest_date">{{ d.earliest_date }} → {{ d.latest_date }}</span>
              </div>
            </div>
          </label>
          <p class="field-hint" v-html="t('settings.pruneHint', { days: retention })" />
        </div>
      </div>
    </Modal>
    </template>
  </div>
</template>

<script setup lang="ts">
// 设置页（v0.6.2-beta.19 重构）
// - 视觉：按"图标 + 标题/描述 + 控件"卡片化重组（原 card 列表 → 多功能分卡）
// - 功能：100% 保留，script 段内方法、状态、副作用与原实现一致
// - 关键变更：
//   1. 语言 radio 改成"胶囊式"组件（截图风格），仍走 i18n.setLocale
//   2. 设备 ID 抽出独立卡片，仅"复制"按钮（截图里的"重置"按钮非原功能，移除避免调用未注册的 reset_device_id）
//   3. 备份与诊断合并到一张卡（"数据库"图标）
//   4. 桌宠卡（开关 / 操作按钮 / 皮肤 / 编辑器入口）—— 已于 v1.2.17 随桌宠功能下线移除
//   5. 危险区改为独立卡片，警示色
//
// ── 修改历史 ────────────────────────────────────────────────
// 2026-10-26 @v1.2.10：新增「权限中心」卡片（截图卡片之后、设备 ID 之前）。
//   · 背景：设置页 grep checkPermissions 零命中 —— 用户想主动确认「到底授权了没有」
//     在界面上无路可走，只能靠顶部横幅出现/消失猜；横幅还同时承担通知与操作两个职责。
//   · 本版把「状态展示 + 全部操作按钮」收口到这张卡，横幅此后只承担通知。
//   · 为什么只 onMounted 查一次 + 手动刷新，不做轮询：后端 check_permissions 在未放行时
//     会跑 codesign / xattr 两个子进程做诊断（commands/platform/macos.rs 有明确警告），
//     接进轮询等于每 2 秒 fork 两个进程。用户改完系统设置点「刷新状态」即可。
//   · 非 macOS：抓屏不需要 TCC 授权，卡片只留一句「本平台无需授权」，不摆假开关。
// 2026-10-23 @v1.2.7：修「进设置页立刻点开关，改动会被晚到的加载覆盖」
//   · 症状：进设置页后马上点「显示网速」，光标闪一下就弹回原值，用户以为点不动。
//   · 真机复现（CDP + debug 构建，进入页面 25–46ms 内点击）：
//       +3ms checked=false（用户点成功）→ +858ms checked=true（被冲回）
//       且点击瞬间 disabled=true，点击被浏览器直接吞掉，连 change 都不发。
//   · 根因两条，都在「加载晚于交互」这一个窗口里：
//     ① 加载方向：`ref.value = await load()` 整体替换，冲掉窗口期内用户写值。
//     ② 提交方向：提交时发整个本地对象，而本地初值是**默认值**（enabled:false），
//        于是把后端原本 true 的字段一并写坏 —— 这是**数据损坏**，不只是显示问题。
//   · 修法：改用「权威基线 + 用户差量」模型（statusBarBaseline/statusBarDirty、
//     shotConfigBaseline/shotConfigDirty）：
//       加载返回 → { ...loaded, ...delta }，只让改过的键覆盖权威值
//       提交     → { ...baseline, ...delta }，不把未加载的默认值当真值发出去
//   · ⚠️ 踩过的坑：第一版写成 `{ ...loaded, ...statusBarConfig.value }`（整对象
//     冒充差量），实测把 show_disk / float_enabled / float_glass / enabled 全打成
//     false 并写回 DB。修 lost update 必须有**真正的差量来源**，否则就是反向丢更新。
//   · ⚠️ 注意：这是「加载晚于交互」的通用坑。以后新增 `ref.value = await load()`
//     式初始化，若该 ref 也能被用户即时编辑，必须沿用同一保护。
// 2026-10-22 @v1.2.5：液态玻璃（v1.2.2）之后无改动，仅体积优化涉及构建产物。

import { ref, onMounted, onBeforeUnmount, computed, nextTick, watch } from "vue";
import { useI18n } from "vue-i18n";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import Modal from "../components/Modal.vue";
import AppIcon from "../components/AppIcon.vue";
import RulesView from "./Rules.vue";
import Tooltip from "../components/Tooltip.vue";
import { tracker, isTauri } from "../api/tracker";
// v1.2.11：应用内自动升级（Windows / AppImage 启用；macOS / deb / rpm 由后端判为不支持）
import * as appUpdate from "../api/appUpdate";
import { screenshot, DEFAULT_SCREENSHOT_CONFIG } from "../api/screenshot";
import { i18n, setLocale, type Locale } from "../i18n";
import type {
  BackupConfig,
  DeviceStats,
  DiskVolume,
  NetworkProbeConfig,
  SettingsOut,
  StatusBarConfig,
  UpdateInfo,
  PermissionStatus,
  ScreenshotConfig,
  ScreenshotOut,
  OcrEngineInfo,
  OcrEngineKind,
  FloatGlassTier,
  KeyboardConfigOut,
  TitleMaskConfig,
  ReminderConfig,
  ReminderRule,
} from "../types";
import { formatDuration } from "../utils/format";
import { log } from "@/lib/logger";

const { t } = useI18n();

const rulesOpen = ref(false);
const ruleTotal = ref(0);
async function loadRuleTotal(): Promise<void> {
  try {
    const result = await tracker.rulesPage({
      keyword: "", page: 1, pageSize: 1, sortKey: "category_id", sortDir: "asc",
    });
    ruleTotal.value = result.total;
  } catch {
    ruleTotal.value = 0;
  }
}
function openRules(): void {
  rulesOpen.value = true;
}
async function closeRules(): Promise<void> {
  rulesOpen.value = false;
  await loadRuleTotal();
}

// ── v1.3.0：规则二级编辑页（标题脱敏 / 使用提醒）──
// 与「应用归类」子页同模式：主卡只留开关 + 计数 + 入口，规则列表在独立页内限高滚动，
// 避免无限添加规则把设置页拉长。返回设置时无需额外刷新（配置都在本组件内存中）。
const subPage = ref<"" | "titleMask" | "reminder">("");
function openSubPage(page: "titleMask" | "reminder"): void {
  subPage.value = page;
}
function closeSubPage(): void {
  subPage.value = "";
}

const keyboardConfig = ref<KeyboardConfigOut>({ enabled: false, status: "unsupported", reason: null });
const keyboardLoaded = ref(false);
const keyboardSaving = ref(false);
async function loadKeyboardConfig(): Promise<void> {
  try {
    keyboardConfig.value = await tracker.getKeyboardConfig();
  } catch {
    keyboardConfig.value = { enabled: false, status: "unsupported", reason: null };
  } finally {
    keyboardLoaded.value = true;
  }
}
async function onKeyboardToggle(event: Event): Promise<void> {
  if (!keyboardLoaded.value || keyboardSaving.value) return;
  const target = (event.target as HTMLInputElement).checked;
  await applyKeyboardEnabled(target);
}
async function retryKeyboardEnable(): Promise<void> {
  if (!keyboardLoaded.value || keyboardSaving.value) return;
  await applyKeyboardEnabled(true);
}
async function applyKeyboardEnabled(target: boolean): Promise<void> {
  const previous = { ...keyboardConfig.value };
  keyboardSaving.value = true;
  keyboardConfig.value = { ...previous, enabled: target };
  try {
    keyboardConfig.value = await tracker.setKeyboardEnabled(target);
    window.dispatchEvent(new CustomEvent("keyboard-stats-changed"));
    // 开启这次如果卡在缺权限上，后端已经顺带把应用登记进「输入监控」列表，
    // 立刻复查一次，权限中心的徽标才不会一直显示旧状态。
    if (target && keyboardConfig.value.status === "permission_required") await loadPermissions();
  } catch (error) {
    keyboardConfig.value = previous;
    // 后端会把内部标记（permission_required: / unsupported:）剥掉后再返回，但 IPC 原始
    // 文本仍可能是实现细节，不能直接当用户文案弹出去（v1.2.14 实机反馈）。
    log.warn("[Settings] 键盘采集开关保存失败", error);
    showAlert("warn", t("settings.keyboardTitle"), t("settings.keyboardSaveFailed"));
    if (target) await loadPermissions();
  } finally {
    keyboardSaving.value = false;
  }
}
function confirmClearKeyboard(): void {
  showAlert(
    "confirm",
    t("settings.keyboardClearTitle"),
    t("settings.keyboardClearMsg"),
    async () => {
      try {
        await tracker.clearKeyboardStats();
        window.dispatchEvent(new CustomEvent("keyboard-stats-changed"));
        showAlert("info", t("settings.keyboardTitle"), t("settings.keyboardClearDone"));
      } catch (error) {
        showAlert("warn", t("settings.keyboardTitle"), String(error));
      }
    },
  );
}

// ============ v1.3.0（P7-B）：窗口标题脱敏 ============
// 口径：只对开启后新保存的会话 / 实时返回 / 今后导入生效，历史记录保持原样（不提供回填入口）。
const titleMask = ref<TitleMaskConfig>({ enabled: false, rules: [] });
const titleMaskSaving = ref(false);

/** 前端生成规则唯一 id（后端只透传不解析） */
function newTitleMaskRuleId(): string {
  return `tm-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

async function loadTitleMaskConfig(): Promise<void> {
  try {
    const loaded = await tracker.getTitleMaskConfig();
    titleMask.value = {
      enabled: loaded.enabled,
      rules: loaded.rules.map((rule) => ({ ...rule })),
    };
  } catch (err) {
    log.warn("[Settings] 读取窗口标题脱敏配置失败", err);
  }
}

function onTitleMaskToggle(event: Event): void {
  titleMask.value.enabled = (event.target as HTMLInputElement).checked;
}

// v1.3.0：二级编辑页限高滚动容器——新增规则后自动滚到新行（否则看起来像没反应）
function scrollRuleListToNewRow(): void {
  void nextTick(() => {
    const sc = document.querySelector<HTMLElement>(".rule-scroll");
    if (sc) sc.scrollTop = sc.scrollHeight;
  });
}

function addTitleMaskRule(): void {
  titleMask.value.rules.push({
    id: newTitleMaskRuleId(),
    match_type: "contains",
    pattern: "",
    action: "hide",
    enabled: true,
  });
  scrollRuleListToNewRow();
}

function removeTitleMaskRule(index: number): void {
  titleMask.value.rules.splice(index, 1);
}

async function saveTitleMask(): Promise<void> {
  if (titleMaskSaving.value) return;
  // 空匹配值先在本地拦下（提示带规则序号）；正则等其余校验以 Rust validate 为准
  const emptyIndex = titleMask.value.rules.findIndex((rule) => !rule.pattern.trim());
  if (emptyIndex >= 0) {
    showAlert(
      "warn",
      t("settings.titleMaskTitle"),
      t("settings.titleMaskEmptyPattern", { n: emptyIndex + 1 }),
    );
    return;
  }
  titleMaskSaving.value = true;
  try {
    const payload: TitleMaskConfig = {
      enabled: titleMask.value.enabled,
      rules: titleMask.value.rules.map((rule) => ({
        id: rule.id || newTitleMaskRuleId(),
        match_type: rule.match_type,
        pattern: rule.pattern,
        action: rule.action,
        enabled: rule.enabled,
      })),
    };
    await tracker.setTitleMaskConfig(payload);
    // 用提交口径回写本地（补齐空 id），与持久化保持一致
    titleMask.value = payload;
    showAlert("info", t("settings.titleMaskTitle"), t("settings.titleMaskSaved"));
  } catch (err) {
    // 校验失败保持表单不丢，用户改完可再保存
    log.error("[Settings] 保存窗口标题脱敏配置失败", err);
    showAlert(
      "warn",
      t("settings.titleMaskTitle"),
      err instanceof Error ? err.message : String(err),
    );
  } finally {
    titleMaskSaving.value = false;
  }
}

// ============ v1.3.0（P7-C）：使用提醒 ============
// 三类规则：每日总时长上限 / 单应用每日上限 / 连续使用休息；同一规则同一天只提醒一次。
const reminderConfig = ref<ReminderConfig>({ enabled: false, rules: [] });
const reminderSaving = ref(false);
const reminderTesting = ref(false);
// 应用列表（复用 get_app_ranking，不新增 IPC）：只存 process_name + 展示名
const reminderApps = ref<Array<{ process_name: string; app_name: string }>>([]);

function newReminderRuleId(): string {
  return `rm-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

function localTodayStr(): string {
  const d = new Date();
  const mm = String(d.getMonth() + 1).padStart(2, "0");
  const dd = String(d.getDate()).padStart(2, "0");
  return `${d.getFullYear()}-${mm}-${dd}`;
}

async function loadReminderConfig(): Promise<void> {
  try {
    const loaded = await tracker.getReminderConfig();
    reminderConfig.value = {
      enabled: loaded.enabled,
      rules: loaded.rules.map((rule) => ({ ...rule })),
    };
  } catch (err) {
    log.warn("[Settings] 读取使用提醒配置失败", err);
  }
  // 应用列表：近 30 天排行去重（用于「单应用每日上限」的应用选择器）
  try {
    const ranking = await tracker.ranking(30, localTodayStr());
    const seen = new Set<string>();
    const list: Array<{ process_name: string; app_name: string }> = [];
    for (const app of ranking) {
      if (!app.process_name || seen.has(app.process_name)) continue;
      seen.add(app.process_name);
      list.push({ process_name: app.process_name, app_name: app.app_name });
    }
    reminderApps.value = list;
  } catch (err) {
    log.warn("[Settings] 读取应用列表失败（使用提醒）", err);
  }
}

/** 规则行的应用下拉选项：已保存但近 30 天未出现的进程也要能回显（否则选项丢失显示为空） */
function reminderAppOptions(rule: ReminderRule): Array<{ process_name: string; app_name: string }> {
  const proc = (rule.process_name ?? "").trim();
  if (!proc || reminderApps.value.some((a) => a.process_name === proc)) {
    return reminderApps.value;
  }
  return [{ process_name: proc, app_name: proc }, ...reminderApps.value];
}

function onReminderToggle(event: Event): void {
  reminderConfig.value.enabled = (event.target as HTMLInputElement).checked;
}

function addReminderRule(): void {
  reminderConfig.value.rules.push({
    id: newReminderRuleId(),
    kind: "daily_total_limit",
    enabled: true,
    minutes: 60,
    process_name: null,
    break_reset_minutes: null,
  });
  scrollRuleListToNewRow();
}

function removeReminderRule(index: number): void {
  reminderConfig.value.rules.splice(index, 1);
}

/** 切换规则类型时补默认值：单应用默认选第一个应用；连续使用默认 5 分钟休息重置 */
function onReminderKindChange(rule: ReminderRule): void {
  if (rule.kind === "app_daily_limit" && !(rule.process_name ?? "").trim()) {
    rule.process_name = reminderApps.value[0]?.process_name ?? "";
  }
  if (rule.kind === "continuous_limit" && !rule.break_reset_minutes) {
    rule.break_reset_minutes = 5;
  }
}

async function saveReminder(): Promise<void> {
  if (reminderSaving.value) return;
  // 本地先拦明显非法值（带规则序号）；其余校验以 Rust validate 为准
  for (let i = 0; i < reminderConfig.value.rules.length; i++) {
    const rule = reminderConfig.value.rules[i];
    const n = i + 1;
    if (!Number.isFinite(rule.minutes) || Math.round(rule.minutes) < 1) {
      showAlert("warn", t("settings.reminderTitle"), t("settings.reminderMinutesInvalid", { n }));
      return;
    }
    if (rule.kind === "app_daily_limit" && !(rule.process_name ?? "").trim()) {
      showAlert("warn", t("settings.reminderTitle"), t("settings.reminderAppMissing", { n }));
      return;
    }
    if (rule.kind === "continuous_limit" && Math.round(rule.break_reset_minutes ?? 5) < 1) {
      showAlert("warn", t("settings.reminderTitle"), t("settings.reminderBreakInvalid", { n }));
      return;
    }
  }
  reminderSaving.value = true;
  try {
    const payload: ReminderConfig = {
      enabled: reminderConfig.value.enabled,
      rules: reminderConfig.value.rules.map((rule) => ({
        id: rule.id || newReminderRuleId(),
        kind: rule.kind,
        enabled: rule.enabled,
        minutes: Math.round(Number(rule.minutes) || 0),
        process_name:
          rule.kind === "app_daily_limit" ? (rule.process_name ?? "").trim() || null : null,
        break_reset_minutes:
          rule.kind === "continuous_limit" ? Math.round(Number(rule.break_reset_minutes) || 5) : null,
      })),
    };
    await tracker.setReminderConfig(payload);
    reminderConfig.value = payload;
    showAlert("info", t("settings.reminderTitle"), t("settings.reminderSaved"));
  } catch (err) {
    // 校验失败保留表单不丢，用户改完可再保存
    log.error("[Settings] 保存使用提醒配置失败", err);
    showAlert(
      "warn",
      t("settings.reminderTitle"),
      err instanceof Error ? err.message : String(err),
    );
  } finally {
    reminderSaving.value = false;
  }
}

/** 发送测试提醒：成功提示已发送；失败弹应用内提示并附平台说明（不隐藏平台差异） */
async function sendTestReminder(): Promise<void> {
  if (reminderTesting.value) return;
  reminderTesting.value = true;
  try {
    await tracker.showReminderNotification(t("reminder.testTitle"), t("reminder.testBody"));
    showAlert("info", t("settings.reminderTitle"), t("settings.reminderTestSent"));
  } catch (err) {
    log.warn("[Settings] 发送测试提醒失败", err);
    const detail = err instanceof Error ? err.message : String(err);
    showAlert(
      "warn",
      t("settings.reminderTitle"),
      `${t("settings.reminderTestFailed")} ${t("settings.reminderPlatformHint")}（${detail}）`,
    );
  } finally {
    reminderTesting.value = false;
  }
}

// v0.7.6（2026-09-10）：托盘右键快捷开关 ↔ 设置页双向同步
let unlistenStatusBarCfg: (() => void) | null = null;
// v0.9.2：截图完成 → 刷新历史列表（注销函数需保存，防监听器泄漏）
let unlistenShotDone: (() => void) | null = null;
// v1.2.11（整改 0.11）：`await listen(...)` 要等一个 IPC 往返才拿得到注销函数。
// 用户在这段窗口期里切走页面时，`onBeforeUnmount` 读到的还是 null → 什么都不注销；
// 往返回来后监听器照样注册成功，并永久挂在事件总线上（反复进出设置页就一层层叠起来，
// 每个事件多跑一遍回调，回调里改的还是早已卸载的组件状态）。
// 上面那句 `await appUpdate.isSupported()` 把这段窗口期拉得更长，所以更容易撞上。
// 用 disposed 标记把「回来后才发现已经卸载」的注销函数立刻补调用掉。
let disposed = false;
// 单一 onMounted 汇聚全部初始化（v1.1.1 合并，原分散在 4 处）：
// ① 跨窗口事件监听（托盘状态栏勾选）
// ② 截图配置 + 取字引擎 + 截图历史 + screenshot-done 监听
// ③ 版本 + 通用设置 + 备份配置 + 状态栏配置
// ④ 日志大小
onMounted(async () => {
  void loadRuleTotal();
  void loadKeyboardConfig();
  // v1.3.0（P7-B）：窗口标题脱敏配置（读取失败按默认关闭，不阻塞页面）
  void loadTitleMaskConfig();
  // v1.3.0（P7-C）：使用提醒配置 + 应用列表（读取失败按默认关闭，不阻塞页面）
  void loadReminderConfig();
  // v1.2.11：先问后端本平台能否应用内升级，决定「发现新版本」时给「一键升级」还是「去下载」。
  // 故意**不**在失败时抛错：这只是决定 UI 形态，拿不到就当不支持（退回浏览器下载）。
  try {
    nativeUpdate.value = await appUpdate.isSupported();
  } catch (e) {
    log.error("[Settings] 查询应用内升级支持情况失败", e);
    nativeUpdate.value = false;
  }
  if (isTauri) {
    // 托盘菜单勾选后后端 emit 此事件，设置页卡片即时反映（避免两处状态不一致）
    // v1.2.7：仍要保留「用户刚改、尚在提交中」的差量 —— 托盘事件可能在用户点击
    // 之后、IPC 返回之前到达，此时整体覆盖会把乐观更新的值冲掉（同上 lost update）。
    try {
      const un = await listen<StatusBarConfig>(
        "status-bar-config-changed",
        (e) => {
          // 托盘快照与保存确认共用 revision：使较早发出的 load/save 响应失效。
          statusBarConfigRevision += 1;
          statusBarBaseline = { ...e.payload };
          statusBarConfig.value =
            statusBarDirty.size > 0
              ? { ...e.payload, ...statusBarDelta() }
              : { ...e.payload };
        },
      );
      if (disposed) un();
      else unlistenStatusBarCfg = un;
    } catch (e) {
      log.error("[Settings] 监听 status-bar-config-changed 失败", e);
    }
  }
  void initScreenshot();
  void initSettings();
  void loadDiskVolumes();
  void loadNetworkProbeConfig();
  void refreshLogSize();
  // v1.2.10：权限状态只查这一次（+ 卡片上的手动刷新），不轮询 —— 见 loadPermissions 说明
  void loadPermissions();
});
onBeforeUnmount(() => {
  // 先置位：此后任何还在 await 中的 listen 返回时会被立刻补注销（见 disposed 说明）
  disposed = true;
  if (unlistenStatusBarCfg) unlistenStatusBarCfg();
  if (unlistenShotDone) unlistenShotDone();
});

// 语言切换
function onLangChange(e: Event) {
  setLocale((e.target as HTMLInputElement).value as Locale);
}

const settings = ref<SettingsOut>({
  device_id: "",
  device_name: "",
  idle_threshold: 300,
  data_retention_days: 365,
  sample_interval: 2,
  autostart: false,
});

const version = ref("");
const checking = ref(false);
const updateResult = ref<UpdateInfo | null>(null);

// ===== v1.2.11：应用内自动升级（仅 Windows / AppImage）=====
//
// 与上面的 updateResult 并存但**不等价**：updateResult 来自旧的「版本告知」通道
// （三源抓 tag，给出下载页链接），macOS 用户只能靠它。「能否应用内升级」由后端
// install_supported() 判断（bundle_type 在二进制里，前端算不出来）。
//
// nativeUpdate: 本平台能否一键升级；false 时 UI 只显示「去下载」。
// installing:   下载/安装进行中（禁用按钮 + 显示进度）。
const nativeUpdate = ref(false);
const installing = ref(false);
const progressText = ref("");

const deviceName = ref("");
const idleMin = ref(5);
const retention = ref(365);
const autostart = ref(false);

const fileInput = ref<HTMLInputElement>();

const DISK_MODE_KEY = "screentime-disk-mode";
const diskMode = ref(localStorage.getItem(DISK_MODE_KEY) || "system");
const diskVolumes = ref<DiskVolume[]>([]);
watch(diskMode, (value) => localStorage.setItem(DISK_MODE_KEY, value));

async function loadDiskVolumes() {
  try {
    diskVolumes.value = await tracker.getDiskVolumes();
  } catch (err) {
    log.warn("[Settings] 读取磁盘卷失败", err);
  }
}

// ============ v0.7.2 本地自动备份（微信桌面版式）============
const backupConfig = ref<BackupConfig>({
  enabled: false,
  path: "",
  keep_days: 30,
  last_date: "",
});
const backupBusy = ref(false);

// v1.2.7：与状态栏/截图配置同源 —— `loadBackupConfig` 是整体替换，而备份开关
// 是**即时保存**（onToggleAutoBackup 立刻写后端）。若加载晚于点击，UI 会被
// 回滚成旧值，而后端已是新值 → 两边不一致，重进页面又「自己变回去」。
// 故同样记「权威基线 + 用户差量」，只让改过的键覆盖加载值。
let backupBaseline: BackupConfig | null = null;
const backupDirty = new Set<keyof BackupConfig>();

async function loadBackupConfig() {
  try {
    const loaded = await tracker.getBackupConfig();
    backupBaseline = loaded;
    if (backupDirty.size > 0) {
      const delta: Record<string, unknown> = {};
      for (const k of backupDirty) delta[k as string] = backupConfig.value[k];
      backupConfig.value = { ...loaded, ...delta } as BackupConfig;
      log.info(
        `[Settings] 备份配置加载晚于用户操作，已保留改动键：${[...backupDirty].join(",")}`,
      );
    } else {
      backupConfig.value = loaded;
    }
  } catch {
    /* 浏览器预览模式忽略 */
  }
}

async function onToggleAutoBackup(e: Event) {
  const next = (e.target as HTMLInputElement).checked;
  backupConfig.value.enabled = next; // 乐观更新
  backupDirty.add("enabled");
  try {
    await persistBackupConfig();
    if (backupBaseline) backupBaseline = { ...backupConfig.value };
    backupDirty.delete("enabled");
  } catch (err) {
    showAlert("warn", t("settings.saveFailed"), t("settings.saveFailedMsg", { err: err instanceof Error ? err.message : String(err) }));
  }
}

async function chooseBackupFolder() {
  try {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string" && selected) {
      backupConfig.value.path = selected;
      backupDirty.add("path"); // v1.2.7：同 onToggleAutoBackup，防被晚到的加载覆盖
      await persistBackupConfig();
      if (backupBaseline) backupBaseline = { ...backupConfig.value };
      backupDirty.delete("path");
    }
  } catch (err) {
    showAlert("warn", t("settings.openFailed"), t("settings.openFailedMsg", { err: err instanceof Error ? err.message : String(err) }));
  }
}

async function persistBackupConfig() {
  if (!backupBaseline) backupBaseline = await tracker.getBackupConfig();
  const base = backupBaseline;
  const payload = {
    enabled: base.enabled,
    path: base.path,
    keepDays: base.keep_days,
  };
  for (const k of backupDirty) {
    if (k === "enabled") payload.enabled = backupConfig.value.enabled;
    if (k === "path") payload.path = backupConfig.value.path;
    if (k === "keep_days") payload.keepDays = backupConfig.value.keep_days;
  }
  await tracker.saveBackupConfig(payload);
}

async function onBackupKeepDays() {
  backupDirty.add("keep_days");
  try {
    await persistBackupConfig();
    if (backupBaseline) backupBaseline = { ...backupConfig.value };
    backupDirty.delete("keep_days");
  } catch (err) {
    showAlert("warn", t("settings.saveFailed"), t("settings.saveFailedMsg", { err: err instanceof Error ? err.message : String(err) }));
  }
}

async function onBackupNow() {
  backupBusy.value = true;
  try {
    const res = await tracker.runBackupNow();
    exportPath.value = res.path;
    exportDialogTitle.value = t("settings.exportedBackup");
    exportDialogOpen.value = true;
  } catch (err) {
    showAlert("warn", t("settings.exportFailed"), t("settings.exportFailedMsg", { err: err instanceof Error ? err.message : String(err) }));
  } finally {
    backupBusy.value = false;
  }
}

// ============ 通用弹窗 ============
const alertOpen = ref(false);
const alertType = ref<"info" | "confirm" | "warn">("info");
const alertTitle = ref("");
const alertMsg = ref("");
/**
 * 自定义确认按钮文案（留空则用 i18n 默认「确定」）。
 * v0.9.1：截图权限缺失时按钮要显示「打开系统设置」——比「确定」明确得多，
 * 用户知道点下去会发生什么（跳系统设置），而不是以为点完问题就解决了。
 */
const alertConfirmText = ref("");
/**
 * 弹窗 footer 是否多给一个「重启应用」按钮。
 * 只有「截图缺屏幕录制权限」这一种场景需要：TCC 新授权必须重启进程才生效。
 */
const alertPermRestart = ref(false);
let pendingConfirm: (() => void | Promise<void>) | null = null;
function showAlert(
  type: "info" | "confirm" | "warn",
  title: string,
  msg: string,
  onConfirm?: () => void | Promise<void>,
  confirmText?: string,
  /**
   * 是否在 footer 追加「重启应用」（默认否，显式传 true 才出现）。
   * 默认重置为 false，避免上一次带重启按钮的弹窗把状态残留给后续普通提示。
   */
  showRestart = false
) {
  alertType.value = type;
  alertTitle.value = title;
  alertMsg.value = msg;
  alertConfirmText.value = confirmText ?? "";
  alertPermRestart.value = showRestart;
  pendingConfirm = onConfirm ?? null;
  alertOpen.value = true;
}

/**
 * 一键「重置授权 + 重启」（macOS）。
 *
 * 为什么是两步而不是单纯重启：系统里那条屏幕录制授权记录可能指向**旧版本的代码签名指纹**
 * （未签名的包每次升级都会这样），这种脏记录在系统设置界面里清不掉 —— 用户把开关关了再开、
 * 把条目按「−」删了再加，写进去的往往还是旧身份。所以先 `tccutil reset` 清干净，再重启进程。
 * 两步缺一不可：只清不重启，新授权对当前进程无效；只重启，脏记录还在。
 *
 * 成功时进程会直接退出，restartApp 的 await 不会返回；catch 兜的是 IPC 本身失败。
 */
async function onAlertRestart() {
  alertOpen.value = false;
  try {
    await tracker.resetScreenCapturePermission();
  } catch (err) {
    // 重置失败不阻断重启：tccutil 在个别系统上需要 sudo，此时至少让「重启」这条路还能走
    log.warn("[shot] 重置屏幕录制授权失败:", err);
  }
  try {
    await tracker.restartApp();
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}
function onAlertConfirm() {
  // v0.9.5 修复：footer slot 覆盖了 Modal 自带按钮后，自带按钮的 close() 行为也一并丢失
  //（v0.9.4 起「确定」点了没反应，只能 X / 遮罩 / Esc 关闭）。这里补上关闭动作。
  // 注意顺序：先关再跑回调 —— 回调里常会再 showAlert 弹「结果弹窗」
  //（如确认清理 → 弹「已清理」），若先跑回调，后执行的 alertOpen=false 会把结果弹窗误关。
  alertOpen.value = false;
  if (pendingConfirm) {
    const cb = pendingConfirm;
    pendingConfirm = null;
    void cb();
  }
}

// ============ 导出/按设备清理 ============
const exportDialogOpen = ref(false);
// v1.3.0：导出结果弹窗标题（备份 / 自动备份 / CSV 共用同一个弹窗）
const exportDialogTitle = ref("");

// ============ v0.7.6：状态栏配置（总开关 + 子项）============
// v0.7.7（2026-09-10）：内存与磁盘采样已补齐三平台，不再按平台禁用子项
//（旧版用于禁用内存项的 isMac 判据与后端 MEMORY_SUPPORTED 编译期常量一并作废）。
// v0.7.11（2026-09-13）：三端统一只用「悬浮指标条」——macOS 原菜单栏文字指标已从
// Rust 侧整体移除，故不再需要 isMac 判据来切换平台说明文案（原 isMac 常量已删除）。
const statusBarConfig = ref<StatusBarConfig>({
  enabled: false,
  show_cpu: true,
  show_mem: true,
  show_disk: false,
  show_net: true,
  float_enabled: false,
  // v0.8.2：截图总开关透传（只读视图，权威源在 screenshot 模块；此处仅占位满足类型）
  screenshot_enabled: true,
  // v1.2.2：液态玻璃开关（默认关，首次 loadStatusBarConfig 由后端权威值覆盖）
  float_glass: false,
});

// 两项主动网络查询均独立 opt-in、默认关闭。加载完成前禁用，避免本地默认值覆盖权威配置。
const networkProbeConfig = ref<NetworkProbeConfig>({
  enabled: false,
  public_ip_enabled: false,
});
const networkProbeLoaded = ref(false);
const networkProbeSaving = ref(false);
const networkProbeLoadFailed = ref(false);
const networkProbeHintText = computed(() =>
  t(networkProbeLoadFailed.value ? "settings.networkProbeLoadFailed" : "settings.networkProbeHint"),
);

async function loadNetworkProbeConfig() {
  networkProbeLoaded.value = false;
  networkProbeLoadFailed.value = false;
  try {
    const loaded = await tracker.getNetworkProbeConfig();
    // 两个开关都以同一次后端读取为准，不用本地缺省值补写未加载字段。
    networkProbeConfig.value = {
      enabled: loaded.enabled,
      public_ip_enabled: loaded.public_ip_enabled,
    };
    networkProbeLoaded.value = true;
  } catch (err) {
    networkProbeLoadFailed.value = true;
    log.warn("[Settings] 加载网络探测配置失败", err);
  }
}

async function onNetworkProbeToggle(e: Event, key: keyof NetworkProbeConfig) {
  const next = (e.target as HTMLInputElement).checked;
  const previous = { ...networkProbeConfig.value };
  const snapshot: NetworkProbeConfig = { ...previous, [key]: next };
  networkProbeConfig.value = snapshot;
  // 保存期间锁住两个开关，确保失败回滚不会覆盖另一次较新的用户编辑。
  networkProbeSaving.value = true;
  try {
    await tracker.setNetworkProbeConfig(snapshot.enabled, snapshot.public_ip_enabled);
  } catch (err) {
    networkProbeConfig.value = previous;
    showAlert(
      "warn",
      t(key === "enabled" ? "settings.networkProbeEnabled" : "settings.networkPublicIpEnabled"),
      t("settings.saveFailedMsg", { err: err instanceof Error ? err.message : String(err) }),
    );
  } finally {
    networkProbeSaving.value = false;
  }
}

// ===== v1.2.2（2026-10-21）：液态玻璃能力探测 =====
// `supported=false` 时开关置灰，并换用「不支持」文案（避免"开了没效果"的死开关）。
// 探测在 loadStatusBarConfig 里一并发起（同一卡片、同一次进入设置页）。
// 默认 false：探测回来前先按不可用渲染，宁可短暂置灰也不让用户点到一个假开关。
const glassSupported = ref(false);
const glassReason = ref("");
// Windows 的 tier 也是 "acrylic"，但实测系统材质对无边框窗口不透光，
// 实际效果是「高透光但无模糊」——文案必须如实说明，不能让用户以为有模糊。
const glassTier = ref<FloatGlassTier>("none");
async function loadGlassSupport() {
  try {
    const s = await tracker.getFloatGlassSupport();
    glassSupported.value = s.supported;
    glassTier.value = s.tier;
    // 直接把后端返回的能力说明当 tooltip 用（英文技术描述，不另做 i18n，
    // 它是给排障看的，不是给普通用户读的）
    glassReason.value = s.reason;
    // 能力不支持但配置里还开着（典型场景：从 macOS 26 机器把配置同步到了旧系统）
    // → 前端不静默关掉用户配置（用户可能只是临时在别的机器上看），
    //   仅置灰展示；Rust 侧 apply 失败会记 warn，浮窗自动退化 CSS 兜底。
  } catch (err) {
    log.warn("[Settings] 液态玻璃能力探测失败", err);
    glassSupported.value = false;
    glassTier.value = "none";
    glassReason.value = "";
  }
}

// 说明文案三态：不支持 → 不支持；Windows(acrylic) → 明说无模糊；其余（macOS）→ 完整描述
const glassHint = computed(() => {
  if (!glassSupported.value) return t("settings.statusBarGlassUnsupported");
  if (glassTier.value === "acrylic") return t("settings.statusBarGlassWindows");
  return t("settings.statusBarGlassHint");
});

// ── v1.2.7：修「进设置页立刻点状态栏开关，会被晚到的加载覆盖」──
//
// 缺陷复现（真机 CDP，debug 构建，进入设置页 25–46ms 内就点「显示网速」）：
//   +3ms    checked=False   ← 用户这一下点成功了（乐观更新已生效）
//   +858ms  checked=True    ← 被 loadStatusBarConfig 的**整体覆盖**冲回去了
//   +2209ms checked=True    ← 稳定在旧值，用户视角就是「点了没反应」
//
// 根因：`initSettings()` 里 `await getSettings() → await loadBackupConfig()
//   → await loadStatusBarConfig()` 是串行 await，debug 构建下整条链要 2–4s
//   （其中 loadStatusBarConfig 还要等 loadGlassSupport 并发完成）。
//   而 `statusBarConfig.value = await tracker.getStatusBarConfig()` 是一次
//   **整对象替换**，会把用户在这段窗口里写进去的字段一并冲掉 —— 典型
//   lost update。release 下窗口只有几十毫秒，所以很难撞上，但并非不可能。
//
// ── 修法（v1.2.7 最终版）：权威基线 + 用户差量 ────────────────────
//
// ⚠️ 第一版修法错了，记录在此避免重犯：
//   初版写成 `statusBarConfig.value = { ...loaded, ...statusBarConfig.value }`，
//   想法是「用户值优先」。但右边是**完整对象**（含全部本地默认值），不是差量，
//   于是 spread 把 loaded 里用户**没碰过**的字段也一起盖回本地默认值 ——
//   为了修丢更新，引入了反向丢更新。真机实测（probe_merge_regression.py）：
//     只点「显示网速」→ show_disk / float_enabled / float_glass / enabled
//     全被静默打成 false，且经 set_status_bar_config **写回 DB 持久化**。
//   教训：合并「用户值优先」必须有**差量来源**，不能用整对象冒充差量。
//
// 正确模型：
//   · `statusBarBaseline` —— 后端权威值的快照（加载成功时更新；未加载时为 null）
//   · `statusBarDirty`    —— 用户**实际改过**的键集合（不是布尔「碰过没有」）
//   两个用途：
//   ① 加载返回时合并：`{ ...loaded, ...pick(dirty) }` —— 只让改过的键覆盖权威值
//   ② 提交时合成：      dirty 非空时，以 baseline 打底再叠 dirty，避免把
//                        「未加载的本地默认值」当作真实值提交给后端
//
// 为什么 ② 必需：`statusBarConfig` 初值是 `enabled:false`，若用户在加载完成前
//   （debug 下实测 25–46ms 就能点到）点了「显示网速」，旧代码提交的是整个本地
//   对象，会把后端本来是 true 的总开关/磁盘/浮窗一并写成 false —— 探测脚本实测
//   复现了这个数据损坏。只加「用户值优先合并」是修不了这条的，因为损坏发生在
//   提交方向，不在加载方向。
let statusBarBaseline: StatusBarConfig | null = null;
const statusBarDirty = new Set<keyof StatusBarConfig>();
const statusBarRevisions = new Map<keyof StatusBarConfig, number>();
let statusBarSaveQueue: Promise<void> = Promise.resolve();
let statusBarConfigRevision = 0;
let statusBarTouched = false;
const statusBarLoaded = ref(false);

/** 取 dirty 键构成的差量对象（只有用户真正改过的字段） */
function statusBarDelta(): Partial<StatusBarConfig> {
  const delta: Record<string, unknown> = {};
  for (const k of statusBarDirty) delta[k as string] = statusBarConfig.value[k];
  return delta as Partial<StatusBarConfig>;
}

/** 记录一次用户编辑；revision 用来区分「值碰巧相同」的先后两次编辑。 */
function markStatusBarDirty(key: keyof StatusBarConfig): number {
  const revision = (statusBarRevisions.get(key) ?? 0) + 1;
  statusBarRevisions.set(key, revision);
  statusBarDirty.add(key);
  return revision;
}

/**
 * v1.2.7：**提交前确保有权威基线**。
 *
 * ⚠️ 这里踩过一次坑，务必保留：`statusBarBaseline ?? statusBarConfig.value` 在
 *   基线还没到手时退化成「本地默认值」，等于给污染开了后门。实测（probe）：
 *   用户在加载完成前点「显示网速」，提交出去的 payload 里 enabled/float_glass/
 *   show_disk/float_enabled 全是本地默认的 false，把后端全写坏了 —— 加不加
 *   dirty 集合都拦不住，因为保护的是「合并」而不是「打底来源」。
 *
 * 因此：只要基线为空（首次加载还没回来 / 上次加载失败），提交前先同步拉一次
 * 后端真值当基线。这一次 IPC 很便宜（读内存里的 config，非 IO），且只在
 * 「加载还没完成」这个极短窗口里才会发生。
 */
async function ensureStatusBarBaseline() {
  if (statusBarBaseline) return;
  const revisionAtStart = statusBarConfigRevision;
  try {
    const loaded = await tracker.getStatusBarConfig();
    // 等待读取时到达的托盘快照更新，不能用较早的读结果将其覆盖。
    if (revisionAtStart === statusBarConfigRevision || !statusBarBaseline) {
      statusBarBaseline = { ...loaded };
    }
    statusBarLoaded.value = true;
  } catch (err) {
    log.warn("[Settings] 提交前获取状态栏权威配置失败", err);
    throw err;
  }
}

// v1.2.7：子项是否置灰 —— 语义是「总开关关着 → 子项不可点」。
// ⚠️ 必须区分「还没加载到」与「后端确实是 false」：未加载时 statusBarConfig
// 里是本地默认 `enabled:false`，若直接据此置灰，用户在加载窗口内点击会被浏览器
// 吞掉（实测 27–36ms 时 disabled=True，连 change 都不触发）。所以未加载时不置灰，
// 让乐观更新先顶上。
// statusBarTouched 为真时可点：用户已把总开关打开（乐观更新领先于加载），
// 若仍按后端旧值置灰，会看到自己刚打开的开关又把子项锁死。
const statusBarChildrenDisabled = computed(
  () => !statusBarTouched && statusBarLoaded.value && !statusBarConfig.value.enabled,
);

async function loadStatusBarConfig() {
  const revisionAtStart = statusBarConfigRevision;
  // 两件事互不依赖，并发发起；任一失败只影响自己的 UI 分支
  await Promise.all([loadGlassSupport(), (async () => {
    try {
      const loaded = await tracker.getStatusBarConfig();
      // 加载途中已有保存确认或托盘快照时，晚到的旧读结果不得反向覆盖。
      if (revisionAtStart === statusBarConfigRevision || !statusBarBaseline) {
        statusBarBaseline = { ...loaded };
      }
      const base = statusBarBaseline ?? loaded;
      if (statusBarDirty.size > 0) {
        // 只让「用户改过的键」覆盖权威值，其余一律以后端为准
        statusBarConfig.value = { ...base, ...statusBarDelta() };
        log.info(
          `[Settings] 状态栏配置加载晚于用户操作，已保留改动键：${[...statusBarDirty].join(",")}`,
        );
      } else {
        statusBarConfig.value = { ...base };
      }
    } catch (err) {
      log.warn("[Settings] 加载状态栏配置失败", err);
    } finally {
      statusBarLoaded.value = true;
    }
  })()]);
}

/**
 * 状态栏保存按域串行；调用时冻结字段值和 revision，执行时只叠加到最新权威基线。
 * 成功只确认本次快照，失败也只回滚本次字段，后续编辑由 revision 保护。
 */
function commitStatusBarConfig<K extends keyof StatusBarConfig>(
  key: K,
  value: StatusBarConfig[K],
  previous: StatusBarConfig[K],
  revision: number,
): Promise<void> {
  const delta = { [key]: value } as Partial<StatusBarConfig>;
  const run = async () => {
    let rollbackValue = previous;
    let configRevisionAtStart = statusBarConfigRevision;
    try {
      await ensureStatusBarBaseline();
      const previousBaseline = { ...(statusBarBaseline as StatusBarConfig) };
      rollbackValue = previousBaseline[key];
      const snapshot: StatusBarConfig = { ...previousBaseline, ...delta };
      configRevisionAtStart = statusBarConfigRevision;
      await tracker.setStatusBarConfig(snapshot);

      // 托盘事件会在保存途中推进 revision；旧响应只能确认自己的 dirty 字段，
      // 不能把较新的托盘基线或界面整体覆盖回去。
      const responseIsStale = configRevisionAtStart !== statusBarConfigRevision;
      if (!responseIsStale) statusBarBaseline = { ...snapshot };
      statusBarConfigRevision += 1;
      if (statusBarRevisions.get(key) === revision) statusBarDirty.delete(key);
      // 保留确认期间产生的新差量；绝不用实时整对象推进基线。
      statusBarConfig.value = { ...(statusBarBaseline ?? snapshot), ...statusBarDelta() };
    } catch (err) {
      if (statusBarRevisions.get(key) === revision) {
        statusBarDirty.delete(key);
        if (configRevisionAtStart !== statusBarConfigRevision && statusBarBaseline) {
          // 失败响应同样不能回滚掉等待期间到达的托盘状态。
          statusBarConfig.value = { ...statusBarBaseline, ...statusBarDelta() };
        } else {
          statusBarConfig.value = { ...statusBarConfig.value, [key]: rollbackValue };
        }
      }
      throw err;
    }
  };
  const result = statusBarSaveQueue.then(run);
  statusBarSaveQueue = result.then(() => undefined, () => undefined);
  return result;
}

// 乐观更新：先翻 ref 再 await IPC，失败回滚（与 onAutostart 模式一致）
async function onStatusBarEnabled(e: Event) {
  const next = (e.target as HTMLInputElement).checked;
  const prev = statusBarConfig.value.enabled;
  statusBarTouched = true;
  const revision = markStatusBarDirty("enabled");
  statusBarConfig.value = { ...statusBarConfig.value, enabled: next };
  try {
    await commitStatusBarConfig("enabled", next, prev, revision);
  } catch (err) {
    showAlert(
      "warn",
      t("settings.statusBarOff"),
      err instanceof Error ? err.message : String(err),
    );
  }
}
async function onStatusBarItem(
  e: Event,
  // v1.2.2：新增 float_glass。它在 Rust 侧 set_status_bar_config 里触发材质重应用，
  // 与其它纯布尔项走同一条路径（乐观更新 + 失败回滚），无需单独的提交函数。
  key: "show_cpu" | "show_mem" | "show_disk" | "show_net" | "float_enabled" | "float_glass",
) {
  const next = (e.target as HTMLInputElement).checked;
  const prev = statusBarConfig.value[key];
  statusBarTouched = true;
  const revision = markStatusBarDirty(key);
  statusBarConfig.value = { ...statusBarConfig.value, [key]: next };
  try {
    await commitStatusBarConfig(key, next, prev, revision);
  } catch (err) {
    showAlert(
      "warn",
      t("settings.statusBarOff"),
      err instanceof Error ? err.message : String(err),
    );
  }
}
const exportPath = ref("");

// ============ v0.8.0：屏幕截图（配置 + 历史）============
// 设计：所有改动即时持久化（与状态栏卡片同款「乐观更新 + 失败回滚」），
// 不设「保存」按钮——截图是轻量高频操作，用户不希望改个圆角还要点保存。
const shotConfig = ref<ScreenshotConfig>({ ...DEFAULT_SCREENSHOT_CONFIG });
const shotDir = ref("");
const shotHistory = ref<ScreenshotOut[]>([]);
/** id → 缩略图 data URL（按需拉取；文件缺失的条目不会进这张表） */
const shotThumbs = ref<Record<number, string>>({});
// v1.1.1：截图历史分页 —— 与 max_count（FIFO 上限）解耦，按「加载更多」翻页
const SHOT_PAGE_SIZE = 60;
/** 已加载到第几张（= shotHistory.length），作为下次加载的 offset */
const shotHasMore = ref(true);
/** 加载更多按钮是否忙碌（防连点） */
const shotLoadingMore = ref(false);

// v1.2.7：与状态栏配置同源的 lost update —— 用户刚改的截图配置可能被晚到的
// `getConfig()` 整体覆盖。模型与状态栏完全一致：权威基线 + 差量键集合
// （为什么不能用「整对象 + 布尔标记」，见 loadStatusBarConfig 顶部的踩坑记录）。
let shotConfigBaseline: ScreenshotConfig | null = null;
const shotConfigDirty = new Set<keyof ScreenshotConfig>();
const shotConfigRevisions = new Map<keyof ScreenshotConfig, number>();
let shotConfigSaveQueue: Promise<void> = Promise.resolve();
let shotConfigAckVersion = 0;

/** 取 dirty 键构成的差量对象（只有用户真正改过的字段） */
function shotConfigDelta(): Partial<ScreenshotConfig> {
  const delta: Record<string, unknown> = {};
  for (const k of shotConfigDirty) delta[k as string] = shotConfig.value[k];
  return delta as Partial<ScreenshotConfig>;
}

/** 记录一次截图配置编辑，并返回本次编辑的 revision。 */
function markShotConfigDirty(key: keyof ScreenshotConfig): number {
  const revision = (shotConfigRevisions.get(key) ?? 0) + 1;
  shotConfigRevisions.set(key, revision);
  shotConfigDirty.add(key);
  return revision;
}

/**
 * v1.2.7：提交前确保有权威基线 —— 与 ensureStatusBarBaseline 同因同解。
 * 基线为空时 `?? shotConfig.value` 会退化成「本地默认值」，把后端未触碰字段写坏。
 * 截图配置的默认值与后端 Default 恰好一致（enabled:true 等），所以现实中不易撞上，
 * 但不能靠「默认值碰巧相同」来保证正确性（`max_count`/`ocr_engine` 平台差异就是反例）。
 */
async function ensureShotBaseline() {
  if (shotConfigBaseline) return;
  try {
    shotConfigBaseline = await screenshot.getConfig();
  } catch (err) {
    log.warn("[Settings] 提交前获取截图权威配置失败", err);
    throw err;
  }
}

interface ShotCommitResult {
  response: Awaited<ReturnType<typeof screenshot.setConfig>>;
  previous: ScreenshotConfig;
  snapshot: ScreenshotConfig;
}

/** 截图保存同样按域串行；每次请求只携带调用时冻结的一个字段差量。 */
function commitShotConfig<K extends keyof ScreenshotConfig>(
  key: K,
  value: ScreenshotConfig[K],
  previous: ScreenshotConfig[K],
  revision: number,
): Promise<ShotCommitResult> {
  const delta = { [key]: value } as Partial<ScreenshotConfig>;
  const run = async (): Promise<ShotCommitResult> => {
    let rollbackValue = previous;
    try {
      await ensureShotBaseline();
      const previousBaseline = { ...(shotConfigBaseline as ScreenshotConfig) };
      rollbackValue = previousBaseline[key];
      const snapshot: ScreenshotConfig = { ...previousBaseline, ...delta };
      const response = await screenshot.setConfig(snapshot);

      // applied=false 仅表示热键注册失败；后端已经保存并采用该配置快照。
      shotConfigBaseline = { ...snapshot };
      shotConfigAckVersion += 1;
      if (shotConfigRevisions.get(key) === revision) shotConfigDirty.delete(key);
      shotConfig.value = { ...snapshot, ...shotConfigDelta() };
      return { response, previous: previousBaseline, snapshot };
    } catch (err) {
      if (shotConfigRevisions.get(key) === revision) {
        shotConfig.value = { ...shotConfig.value, [key]: rollbackValue };
        shotConfigDirty.delete(key);
      }
      throw err;
    }
  };
  const result = shotConfigSaveQueue.then(run);
  shotConfigSaveQueue = result.then(() => undefined, () => undefined);
  return result;
}

async function loadShotConfig() {
  const ackAtStart = shotConfigAckVersion;
  try {
    const loaded = await screenshot.getConfig();
    // 不让保存前发起、保存后才返回的读结果覆盖已确认快照。
    if (ackAtStart === shotConfigAckVersion || !shotConfigBaseline) {
      shotConfigBaseline = { ...loaded };
    }
    const base = shotConfigBaseline ?? loaded;
    if (shotConfigDirty.size > 0) {
      shotConfig.value = { ...base, ...shotConfigDelta() };
      log.info(
        `[Settings] 截图配置加载晚于用户操作，已保留改动键：${[...shotConfigDirty].join(",")}`,
      );
    } else {
      shotConfig.value = { ...base };
    }
    shotDir.value = await screenshot.dir();
  } catch (err) {
    log.warn("[Settings] 加载截图配置失败", err);
  }
}

// ---- v0.9.0：取字引擎 ----
/** 引擎资源探测结果（决定「增强」选项是否可选，以及提示文案） */
const ocrInfo = ref<OcrEngineInfo | null>(null);

async function loadOcrEngineInfo() {
  try {
    ocrInfo.value = await screenshot.ocrEngineInfo();
  } catch (err) {
    log.warn("[Settings] 读取取字引擎信息失败", err);
  }
}

/** 引擎选择提示：资源缺失时说清「为什么不能选」，齐备时报体积（用户对体积有知情权） */
/**
 * 「标准」引擎的描述：按本平台的实际实现换文案。
 * 有系统引擎时顺带写明实现是什么（Windows WinRT / macOS Vision）——
 * 「标准」在不同平台背后是完全不同的东西，写清楚就不用用户猜。
 */
// 引擎卡片只显示一行短说明，长文案收进旁边的详情浮层（v1.2.15 文案精简）。
// 判据分支必须与 systemEngineDesc 一致，否则短标签会和浮层里的详情对不上。
const systemEngineShort = computed(() => {
  const info = ocrInfo.value;
  if (!info) return t("settings.shotOcrEngineSystemShort");
  if (!info.system_available) return t("settings.shotOcrEngineSystemUnsupportedShort");
  if (info.system_engine === "vision") return t("settings.shotOcrEngineSystemVisionShort");
  return t("settings.shotOcrEngineSystemShort");
});

const systemEngineDesc = computed(() => {
  const info = ocrInfo.value;
  if (!info) return t("settings.shotOcrEngineSystemDesc");
  if (!info.system_available) return t("settings.shotOcrEngineSystemUnsupported");
  if (info.system_engine === "vision") return t("settings.shotOcrEngineSystemVision");
  return t("settings.shotOcrEngineSystemDesc");
});

/**
 * 「增强」引擎可否被选中 —— 判据是**模型是否齐备**（三端随包），
 * 而不是 `enhanced_ready`（= 运行库 + 模型）。
 *
 * ⚠️ 这条判据改过两次，别再改回去：
 * - v0.9.0 首发：只要 `!enhanced_ready` 就禁用。macOS 上运行库不随包、下载又
 *   **只在选中「增强」后才触发** → 「标准」禁用（当时 mac 没有系统引擎）、
 *   「增强」也禁用 → **两个都点不了**，用户被永久卡死。
 * - 中间态（未发布）：`enhanced_ready || !system_available`（拿「本平台没有系统引擎」兜底）。
 *   一旦给 macOS 接上系统 Vision，这个兜底条件在 mac 上**不再成立**，
 *   死锁会原样复现（mac 默认走 system → 永远选不中 enhanced → 运行库永不下载）。
 * - 现在：只看 `enhanced_models_ready`。运行库缺失**不是**禁用理由 ——
 *   它由后台下载补齐，提示文案会说清「首次自动下载」。
 */
const enhancedSelectable = computed(() => ocrInfo.value?.enhanced_models_ready === true);

// 与 ocrEngineHint 逐分支对应的短标签；分支顺序必须保持一致，否则短标签配错详情。
const ocrEngineShortHint = computed(() => {
  const info = ocrInfo.value;
  if (!info) return t("settings.shotOcrEngineChecking");
  if (!info.enhanced_models_ready) return t("settings.shotOcrEngineModelsMissingShort");
  if (!info.enhanced_runtime_ready) return t("settings.shotOcrEngineDownloadingShort");
  return t("settings.shotOcrEngineReadyShort", { mb: String(info.enhanced_size_mb) });
});

const ocrEngineHint = computed(() => {
  const info = ocrInfo.value;
  if (!info) return t("settings.shotOcrEngineChecking");
  // 模型缺失 = 安装不完整 —— 这是唯一「选了也用不了」的情形
  if (!info.enhanced_models_ready) return t("settings.shotOcrEngineModelsMissing");
  // 模型在、运行库不在：macOS / Linux 的**正常初始状态**，选中后会后台下载。
  // 「正在获取」与「缺失/请重装」必须分开说，否则用户会以为坏了。
  if (!info.enhanced_runtime_ready) return t("settings.shotOcrEngineDownloading");
  return t("settings.shotOcrEngineReady", { mb: String(info.enhanced_size_mb) });
});

/** 切换取字引擎：乐观更新 + 失败回滚（与卡片内其他开关同款约定） */
async function onOcrEngine(kind: OcrEngineKind) {
  const prev = shotConfig.value.ocr_engine;
  if (prev === kind) return;
  const revision = markShotConfigDirty("ocr_engine");
  shotConfig.value = { ...shotConfig.value, ocr_engine: kind };
  try {
    await commitShotConfig("ocr_engine", kind, prev, revision);
    // 切换后重新探测一次：后端会顺带回报资源状态与当前生效引擎
    await loadOcrEngineInfo();
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}

/** 数值类改动：change 事件明确携带字段，v-model 已写入的新值在调用时冻结。 */
async function persistShotConfig(key: "corner_radius" | "max_count") {
  const next = shotConfig.value[key];
  const prev = shotConfigBaseline?.[key] ?? DEFAULT_SCREENSHOT_CONFIG[key];
  const revision = markShotConfigDirty(key);
  try {
    const { response, snapshot } = await commitShotConfig(key, next, prev, revision);
    if (!response.applied && snapshot.enabled) {
      // 快捷键没注册上（被系统/其他软件占用）——其余配置已保存，只是热键没生效
      hotkeyError.value = t("settings.shotShortcutConflict") + " " + (response.error ?? "");
      await loadShotConfig();
    }
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
    await loadShotConfig();
  }
}

// ===== v0.8.0 修订：快捷键「按键录制」控件 =====
// 交互：点一下按钮进入录制态 → 直接按下想要的组合键 → 自动归一化成 global-hotkey 语法并保存；
// 保存后 Rust 会把**真实注册结果**带回来，被占用则红字提示并回滚到原组合（不用让用户猜）。
const hotkeyRecording = ref(false);
const hotkeyError = ref("");
/** 录制中只按了修饰键时的实时预览（如 "Ctrl + Shift + …"） */
const hotkeyPreview = ref("");
const hotkeyBtnEl = ref<HTMLButtonElement | null>(null);

const IS_MAC =
  typeof navigator !== "undefined" &&
  /mac/i.test(`${navigator.platform} ${navigator.userAgent}`);

// ===== v1.2.10（2026-10-26）：权限中心 =====
//
// 为什么要有这块：v1.2.10 之前权限状态只存在于顶部横幅和截图授权弹窗里，设置页
// 「checkPermissions」零命中 —— 用户想主动确认「我到底授权了没有」在界面上无路可走，
// 只能靠横幅出现/消失猜。横幅此后只承担「通知」，操作统一收进这张卡片。
//
// 为什么 onMounted 查一次 + 手动刷新，不做定时轮询：Rust 的 `check_permissions`
// 在未放行时会跑 `codesign` / `xattr` 两个子进程做诊断，接进 1Hz/2Hz 轮询等于
// 每 2 秒 fork 两个进程（见 `commands/platform/macos.rs` 的明确警告）。
// 用户从系统设置改完授权后点一下「刷新状态」重查即可，成本只落在他主动操作时。
/** null = 还没查到第一次（渲染成占位符，避免闪一下「未授权」） */
const permissions = ref<PermissionStatus | null>(null);

async function loadPermissions() {
  if (!IS_MAC) return;
  try {
    permissions.value = await tracker.checkPermissions();
  } catch (err) {
    log.warn("[Settings] 读取权限状态失败", err);
  }
}

/** 「去授权」：主动弹系统授权框（非 macOS 恒 true）。失败不提示 —— 用户能看到状态没变。 */
async function onPermGrantScreen() {
  try {
    await screenshot.requestPermission();
  } catch (err) {
    log.warn("[shot] 请求屏幕录制授权失败", err);
  }
  // 系统框是异步的，紧接着查通常还是旧值；仍查一次，让「已授权」的情况立刻刷新。
  await loadPermissions();
}

/**
 * 「重置并重启」：tccutil 清掉指向旧版本签名指纹的脏记录，再重启进程。
 * 两步缺一不可 —— 只清不重启，新授权对当前进程无效；只重启，脏记录还在。
 * 成功后进程直接退出，下面的 await 不会返回。
 *
 * v1.2.11：加 `pane` 参数。原来硬编码清 `ScreenCapture`，而辅助功能那一行的提示
 * 也让用户点这个动作 —— 清的是另一个服务，用户点完毫无变化。现在两行各传各的：
 * `"screen_capture"` / `"accessibility"`。
 */
async function onPermResetRestartFor(pane: "accessibility" | "screen_capture" | "input_monitoring") {
  try {
    await tracker.resetPermission(pane);
  } catch (err) {
    // 重置失败不阻断重启：tccutil 在个别系统上要 sudo，至少让「重启」这条路还能走
    log.warn(`[perm] 重置授权失败（${pane}）`, err);
  }
  try {
    await tracker.restartApp();
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}

/**
 * 辅助功能「去系统设置」。
 *
 * 为什么直接跳转而不先弹授权框：本仓库全程没有 AXUIElement / CGEventTap 调用，
 * 空闲检测走的是 `CGEventSourceSecondsSinceLastEventType`（不需要辅助功能）。
 * 这里的开关只影响空闲判据精度，缺失时按「不空闲」处理，统计照常可用 ——
 * 不值得为它再弹一个用户看不懂的系统框。跳到列表页让用户自己决定即可。
 */
async function onPermOpenAccessibility() {
  try {
    await tracker.openPrivacySettings("accessibility");
  } catch (err) {
    log.warn("[Settings] 打开辅助功能设置失败", err);
  }
}

/**
 * 打开「隐私与安全性 → 输入监控」。
 *
 * 这是键盘采集缺权限时唯一能自查的入口：`CGRequestListenEventAccess` 的授权框
 * 每个安装只弹一次，被拒过一次后再开开关是**没有任何反应**的（v1.2.14 实机反馈），
 * 只能把用户送到这一页手动勾选。
 */
async function onPermOpenInputMonitoring() {
  try {
    await tracker.openPrivacySettings("input_monitoring");
  } catch (err) {
    log.warn("[Settings] 打开输入监控设置失败", err);
  }
}

/** 把存储语法（CmdOrCtrl+Shift+A）渲染成用户看得懂的按键标签 */
function formatHotkey(s: string): string {
  if (!s) return "—";
  const parts = s.split("+").map((p) => p.trim()).filter(Boolean);
  const out: string[] = [];
  for (const p of parts) {
    const u = p.toUpperCase();
    if (["CMDORCTRL", "CMDORCONTROL", "COMMANDORCTRL", "COMMANDORCONTROL"].includes(u)) {
      out.push(IS_MAC ? "⌘" : "Ctrl");
    } else if (["SUPER", "CMD", "COMMAND", "META"].includes(u)) {
      out.push(IS_MAC ? "⌘" : "Win");
    } else if (u === "CTRL" || u === "CONTROL") {
      out.push(IS_MAC ? "⌃" : "Ctrl");
    } else if (u === "ALT" || u === "OPTION") {
      out.push(IS_MAC ? "⌥" : "Alt");
    } else if (u === "SHIFT") {
      out.push(IS_MAC ? "⇧" : "Shift");
    } else {
      out.push(p.length === 1 ? p.toUpperCase() : p);
    }
  }
  return out.join(IS_MAC ? "" : " + ");
}

function startHotkeyRecording() {
  hotkeyRecording.value = true;
  hotkeyPreview.value = "";
  hotkeyError.value = "";
  // macOS 上点击按钮不会自动获得焦点（Safari/WKWebView 行为），
  // 不主动 focus 的话 keydown 会派发到 document，录制看起来"没反应"。
  void nextTick(() => hotkeyBtnEl.value?.focus());
}

function stopHotkeyRecording() {
  hotkeyRecording.value = false;
  hotkeyPreview.value = "";
}

/** 修饰键 → global-hotkey 记号。Ctrl 统一记成 CmdOrCtrl，让配置能跨平台复用 */
function modifierTokens(e: KeyboardEvent): string[] {
  const out: string[] = [];
  if (e.ctrlKey) out.push("CmdOrCtrl");
  if (e.metaKey) out.push("Super");
  if (e.altKey) out.push("Alt");
  if (e.shiftKey) out.push("Shift");
  return out;
}

/** 主键 → global-hotkey 记号；返回 null 表示「只是按了修饰键」或该键无法表达 */
function mainToken(e: KeyboardEvent): string | null {
  const k = e.key;
  if (["Control", "Shift", "Alt", "Meta", "AltGraph", "CapsLock"].includes(k)) return null;
  if (k === " ") return "Space";
  // '+' 是语法分隔符，无法表达；让用户换一个键而不是静默写入一个永远解析失败的字符串
  if (k === "+") return null;
  if (/^Arrow(Up|Down|Left|Right)$/.test(k)) return k.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(k)) return k.toUpperCase();
  if (k.length === 1) return k.toUpperCase();
  if (["Enter", "Tab", "Backspace", "Delete", "Home", "End", "PageUp", "PageDown", "Insert", "PrintScreen"].includes(k)) {
    return k;
  }
  return null;
}

async function onHotkeyKeydown(e: KeyboardEvent) {
  if (!hotkeyRecording.value) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.key === "Escape") {
    stopHotkeyRecording();
    return;
  }
  const mods = modifierTokens(e);
  const main = mainToken(e);
  if (!main) {
    hotkeyPreview.value = mods.length ? `${formatHotkey(mods.join("+"))}${IS_MAC ? "" : " + …"}` : "";
    return;
  }
  if (mods.length === 0) {
    hotkeyError.value = t("settings.shotShortcutNeedModifier");
    return;
  }
  stopHotkeyRecording();
  await applyHotkey([...mods, main].join("+"));
}

/** 写入并保存；Rust 报注册失败则回滚到上一个可用组合 */
async function applyHotkey(combo: string) {
  const prev = shotConfig.value.shortcut;
  if (combo === prev) {
    hotkeyError.value = "";
    return;
  }
  let revision = markShotConfigDirty("shortcut");
  shotConfig.value = { ...shotConfig.value, shortcut: combo };
  try {
    const { response, previous, snapshot } = await commitShotConfig(
      "shortcut",
      combo,
      prev,
      revision,
    );
    if (response.applied) {
      if (shotConfigRevisions.get("shortcut") === revision) hotkeyError.value = "";
      return;
    }
    // 用户已录入更新的组合时，旧请求的失败不得把它回滚或再提交一次。
    if (shotConfigRevisions.get("shortcut") !== revision) return;
    hotkeyError.value = `${t("settings.shotShortcutConflict")} ${response.error ?? ""}`;
    const restore = previous.shortcut;
    revision = markShotConfigDirty("shortcut");
    shotConfig.value = { ...shotConfig.value, shortcut: restore };
    await commitShotConfig("shortcut", restore, snapshot.shortcut, revision);
  } catch (err) {
    if (shotConfigRevisions.get("shortcut") === revision) {
      hotkeyError.value = err instanceof Error ? err.message : String(err);
    }
  }
}

async function resetHotkey() {
  await applyHotkey(DEFAULT_SCREENSHOT_CONFIG.shortcut);
}


async function onShotEnabled(e: Event) {
  const next = (e.target as HTMLInputElement).checked;
  const prev = shotConfig.value.enabled;
  const revision = markShotConfigDirty("enabled");
  shotConfig.value = { ...shotConfig.value, enabled: next };
  try {
    await commitShotConfig("enabled", next, prev, revision);
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}

async function onShotToggle(e: Event, key: "auto_save") {
  const next = (e.target as HTMLInputElement).checked;
  const prev = shotConfig.value[key];
  const revision = markShotConfigDirty(key);
  shotConfig.value = { ...shotConfig.value, [key]: next };
  try {
    await commitShotConfig(key, next, prev, revision);
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}

// v1.1.0：延时截图（借鉴 Snapzy）。倒计时渲染与取消入口在 main 窗的悬浮倒计时组件
//（监听 screenshot-countdown 事件），本函数只负责发起。
async function onShotDelayed(seconds: number) {
  try {
    await screenshot.triggerDelayed(seconds);
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}

async function openShotDir() {
  if (!shotDir.value) return;
  try {
    await tracker.revealPath(shotDir.value);
  } catch {
    /* 打不开目录不影响主流程 */
  }
}

async function loadShotHistory() {
  try {
    // v1.1.1：首页加载（offset=0），成功后再按「加载更多」追加翻页
    shotHistory.value = await screenshot.list(SHOT_PAGE_SIZE, 0);
    shotHasMore.value = shotHistory.value.length === SHOT_PAGE_SIZE;
    await fetchShotThumbs(shotHistory.value);
  } catch (err) {
    log.warn("[Settings] 加载截图历史失败", err);
  }
}

/** 按需拉取一批截图的缩略图（并发；文件缺失的条目返回空串，不进表） */
async function fetchShotThumbs(items: ScreenshotOut[]) {
  const pairs = await Promise.all(
    items.map(async (s) => [s.id, await screenshot.thumbnail(s.id, 320)] as const),
  );
  const map: Record<number, string> = {};
  for (const [id, url] of pairs) {
    if (url) map[id] = url;
  }
  shotThumbs.value = { ...shotThumbs.value, ...map };
}

/** 「加载更多」：以当前已加载数量为 offset 翻下一页并追加 */
async function loadMoreShots() {
  if (shotLoadingMore.value) return;
  shotLoadingMore.value = true;
  try {
    const next = await screenshot.list(SHOT_PAGE_SIZE, shotHistory.value.length);
    if (next.length === 0) {
      shotHasMore.value = false;
    } else {
      shotHistory.value = [...shotHistory.value, ...next];
      shotHasMore.value = next.length === SHOT_PAGE_SIZE;
      await fetchShotThumbs(next);
    }
  } catch (err) {
    log.warn("[Settings] 加载更多截图失败", err);
  } finally {
    shotLoadingMore.value = false;
  }
}

async function revealShot(id: number) {
  try {
    await screenshot.reveal(id);
  } catch {
    /* ignore */
  }
}

async function deleteShot(id: number) {
  try {
    await screenshot.remove(id);
    shotHistory.value = shotHistory.value.filter((s) => s.id !== id);
    selectedShotIds.value = selectedShotIds.value.filter((selectedId) => selectedId !== id);
    delete shotThumbs.value[id];
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}

// v0.9.1：截图历史多选（批量删除）
const shotSelecting = ref(false);
const selectedShotIds = ref<number[]>([]);

function toggleShotSelecting() {
  shotSelecting.value = !shotSelecting.value;
  if (!shotSelecting.value) selectedShotIds.value = [];
}
function toggleShotSelect(id: number) {
  const i = selectedShotIds.value.indexOf(id);
  if (i >= 0) selectedShotIds.value.splice(i, 1);
  else selectedShotIds.value.push(id);
}
function selectAllShots() {
  selectedShotIds.value = shotHistory.value.map((s) => s.id);
}
function clearShotSelection() {
  selectedShotIds.value = [];
}
async function deleteSelectedShots() {
  if (selectedShotIds.value.length === 0) return;
  const ids = [...selectedShotIds.value];
  try {
    await screenshot.removeMany(ids);
    shotHistory.value = shotHistory.value.filter((s) => !ids.includes(s.id));
    for (const id of ids) delete shotThumbs.value[id];
    selectedShotIds.value = [];
    shotSelecting.value = false;
  } catch (err) {
    showAlert("warn", t("settings.shotTitle"), err instanceof Error ? err.message : String(err));
  }
}

// 截图初始化：配置 + 取字引擎 + 历史 + screenshot-done 监听（主窗口收到 Rust 事件后刷新）
async function initScreenshot() {
  await loadShotConfig();
  await loadOcrEngineInfo();
  await loadShotHistory();
  try {
    const un = await listen("screenshot-done", () => {
      void loadShotHistory();
    });
    // 上面 3 个 await（配置 / 引擎 / 60 张缩略图）把注册推到挂载后很久，
    // 期间切走页面 → onBeforeUnmount 已跑完，这里必须自己收尾（见 disposed 说明）
    if (disposed) un();
    else unlistenShotDone = un;
    // v0.9.2：截图失败提示已统一提升到主窗口 App.vue 的**全局 toast**
    // （此前只在设置页弹错 → 用户用快捷键截图、人不在设置页时失败是静默的），
    // 此处不再重复监听，避免同一次失败弹两次提示。
  } catch {
    /* 非 Tauri 环境 */
  }
}

const pruneDialogOpen = ref(false);
const deviceStats = ref<DeviceStats[]>([]);
const selectedDeviceIds = ref<string[]>([]);

async function openDevicePrune() {
  pruneDialogOpen.value = true;
  selectedDeviceIds.value = [];
  try {
    deviceStats.value = await tracker.devicesWithStats();
  } catch (e: any) {
    showAlert("warn", t("settings.loadFailed"), t("settings.loadDevicesFailed", { err: e?.message || e }));
  }
}

function formatSeconds(s: number): string {
  return formatDuration(s);
}

async function onConfirmPruneByDevice() {
  const ids = selectedDeviceIds.value;
  if (ids.length === 0) {
    try {
      const n = await tracker.pruneData(retention.value);
      showAlert("info", t("settings.cleaned"), t("settings.cleanedOld", { n, days: retention.value }));
      pruneDialogOpen.value = false;
    } catch (e) {
      showAlert("warn", t("settings.cleanFailed"), t("settings.cleanFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
    }
    return;
  }
  pruneDialogOpen.value = false;
  let totalDeleted = 0;
  const backups: string[] = [];
  try {
    for (const id of ids) {
      const res = await tracker.backupAndPruneDevice(id);
      totalDeleted += res.deleted_count;
      backups.push(res.backup_path);
    }
    showAlert(
      "info",
      t("settings.cleaned"),
      t("settings.cleanedByDeviceMsg", { n: totalDeleted, devices: ids.length, backups: backups.join("\n") })
    );
  } catch (e) {
    log.error("按设备清理失败", e);
    showAlert("warn", t("settings.cleanFailed"), t("settings.cleanFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
  }
}

function confirmCleanAll() {
  showAlert(
    "confirm",
    t("settings.cleanAllConfirmTitle"),
    t("settings.cleanAllConfirmMsg", { days: retention.value }),
    async () => {
      try {
        const n = await tracker.pruneData(retention.value);
        showAlert("info", t("settings.cleaned"), t("settings.cleanedSimple", { n }));
      } catch (e) {
        log.error("清理失败", e);
        showAlert("warn", t("settings.cleanFailed"), t("settings.cleanFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
      }
    }
  );
}

// （v0.6.2-beta.19 移除"重置设备 ID"按钮：后端未实现 reset_device_id 命令，截图里的"重置"按钮只用作视觉示意，保留会让用户点了报错。设备 ID 不可重置：它绑定了 sessions 数据。）

// 通用设置初始化：版本 + 通用设置 + 备份配置 + 状态栏配置
//
// ── v1.2.7：这一组字段也栽在同一个坑里（收尾审计发现的第三处）──
// 症状（release 构建实测，进设置页 +17ms 就开始打字）：
//     用户输入 '__race_probe_name__' → getSettings() 返回后被回填成 'TEST-HOST'
//   · 用户在设备名框里打的字被静默清空并填回旧值。更糟的是：若他接着点「保存」，
//     保存回去的就是**旧名字**（因为 v-model 已被覆盖），用户会以为「改名不生效」。
//   · `autostart` 更隐蔽：它有即时提交（onAutostart 直接写后端），若加载晚于点击，
//     UI 被回滚成旧值而后端已是新值 → 两边长期不一致，下次进页面又「自己变回去」。
//
// 修法同前两处：权威基线 + 差量。区别是这组字段**没有独立的 change handler**
// （`deviceName`/`idleMin`/`retention` 是 v-model 直改），所以差量靠「当前值 vs
// 基线」比较反推，而不是靠标记 —— 比较法对 v-model 直改也适用。
//
// ⚠️ 关键细节：比较必须在**用新基线覆盖之前**做。若先 `settingsBaseline = s`
//   再比较，空的 deviceName('') 与 s.device_name 必然不等 → 被误判成「用户改过」
//   → 用户永远看不到真实的设备名。这是很容易写错的顺序问题。
let settingsBaseline: Awaited<ReturnType<typeof tracker.getSettings>> | null = null;
/** 用户是否已经动过某个表单字段（动过就不许被加载覆盖） */
type SettingsDirtyKey =
  | "device_name"
  | "idle_threshold"
  | "data_retention_days"
  | "autostart";
const settingsDirty = new Set<SettingsDirtyKey>();

/**
 * 表单「未加载」时的初值 —— 用作 first-load 的隐式基线。
 * ⚠️ 必须与下面 `const deviceName = ref("")` 等几个 ref 的初值保持一致。
 * 改那几个 ref 的初值时，这里要同步改，否则「加载窗口内的用户输入」会被
 * 误判成「没改过」而被覆盖（或反过来把初值误判成用户改动）。
 */
const FORM_INIT = {
  device_name: "",
  idle_threshold: 5 * 60,
  data_retention_days: 365,
  autostart: false,
} as const;

/** 依据「当前 UI 值 vs 旧基线」反推哪些键被用户改过（v-model 直改也能捕捉到） */
function collectSettingsDirty(prev: typeof settingsBaseline) {
  // ⚠️ 首次加载时 `prev` 是 null，但不能就此 return —— 那会让「首次进入页面、
  //    加载还没回来就打字」这一最常见场景完全失去保护（实测就是这么漏的）：
  //    deviceName 初值 ''、用户输入 '__race_probe_name__'，这一改必须被记住。
  //    解法：没有旧基线时用**表单初值**当基线（FORM_INIT 常量，见上）。
  const base = prev ?? FORM_INIT;
  if (deviceName.value !== base.device_name) settingsDirty.add("device_name");
  if (Math.round(idleMin.value * 60) !== base.idle_threshold) {
    settingsDirty.add("idle_threshold");
  }
  if (retention.value !== base.data_retention_days) {
    settingsDirty.add("data_retention_days");
  }
  if (autostart.value !== base.autostart) settingsDirty.add("autostart");
}

async function ensureSettingsBaseline() {
  if (settingsBaseline) return;
  const s = await tracker.getSettings();
  collectSettingsDirty(null);
  settingsBaseline = s;
  settings.value = s;
  if (!settingsDirty.has("device_name")) deviceName.value = s.device_name;
  if (!settingsDirty.has("idle_threshold")) idleMin.value = Math.max(1, Math.round(s.idle_threshold / 60));
  if (!settingsDirty.has("data_retention_days")) retention.value = s.data_retention_days;
  if (!settingsDirty.has("autostart")) autostart.value = s.autostart;
}

async function initSettings() {
  try {
    version.value = await getVersion();
  } catch {
    /* 浏览器预览模式忽略 */
  }
  try {
    await ensureSettingsBaseline();
  } catch {
    /* 浏览器预览模式忽略 */
  }
  try {
    await loadBackupConfig();
  } catch {
    /* 浏览器预览模式忽略 */
  }
  try {
    await loadStatusBarConfig();
  } catch {
    /* 浏览器预览模式忽略 */
  }
}

// 切换开机自启（v0.6.2-beta.23：去掉成功弹窗；v0.6.2-beta.24：乐观更新 + 失败回滚）
// 关键：<input> 是单向 :checked 绑定，vue 下次 render 会用 autostart.value 强制覆盖原生 checked，
// 若这里不翻转 autostart.value，toggle 会"弹回"，表现成"点不动"。故先乐观翻转，失败再回滚。
async function onAutostart(e: Event) {
  const next = (e.target as HTMLInputElement).checked;
  autostart.value = next; // 乐观更新：立即反映到 :checked 与 :class="{ on }"
  // v1.2.7：autostart 是即时提交的，用户一点就代表「我希望它是这个值」，
  // 记进 dirty 以免晚到的 getSettings() 把它回滚成旧值（那会造成 UI 与后端不一致）
  settingsDirty.add("autostart");
  try {
    await tracker.setAutostart(next);
    // 提交成功：把该字段并入基线，解除 dirty
    if (settingsBaseline) settingsBaseline = { ...settingsBaseline, autostart: next };
    settingsDirty.delete("autostart");
  } catch (err) {
    autostart.value = !next; // 失败回滚
    settingsDirty.delete("autostart");
    showAlert("warn", t("settings.autostartFailed"), t("settings.autostartFailedMsg", { err: err instanceof Error ? err.message : String(err) }));
  }
}

async function onSave() {
  try {
    await ensureSettingsBaseline();
    // 实际生效值：设备名为空时后端回落旧名（见 save_settings 语义），
    // 保存成功后用真实生效值回写，避免「输入框空、实际用旧名」的不一致。
    const effectiveName = deviceName.value.trim() || settings.value.device_name;
    const effectiveIdle = idleMin.value * 60;
    const effectiveRetention = retention.value;
    await tracker.saveSettings({
      idleThreshold: effectiveIdle,
      deviceName: effectiveName,
      dataRetentionDays: effectiveRetention,
    });
    // 同步内存态与界面，保持「所见即所得」
    settings.value.device_name = effectiveName;
    settings.value.idle_threshold = effectiveIdle;
    settings.value.data_retention_days = effectiveRetention;
    deviceName.value = effectiveName;
    // v1.2.7：保存成功即视为「用户改动已被后端接受」，清掉差量并刷新基线，
    // 否则下次进页面还带着旧 dirty，会挡住后续的权威值刷新。
    settingsBaseline = { ...settings.value };
    settingsDirty.clear();
    showAlert("info", t("settings.saved"), t("settings.savedMsg"));
  } catch (e) {
    log.error("保存设置失败", e);
    showAlert("warn", t("settings.saveFailed"), t("settings.saveFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
  }
}

async function onExport() {
  try {
    const res = await tracker.exportAll();
    exportPath.value = res.path;
    exportDialogTitle.value = t("settings.exportedBackup");
    exportDialogOpen.value = true;
  } catch (e) {
    log.error("导出失败", e);
    showAlert("warn", t("settings.exportFailed"), t("settings.exportFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
  }
}

/**
 * v1.3.0（P7-D）：导出 CSV。
 * scope = "sessions"（会话明细）| "daily"（按天+应用聚合），与 Rust `export_csv` 一致。
 */
async function onExportCsv(scope: "sessions" | "daily") {
  try {
    const res = await tracker.exportCsv(scope);
    exportPath.value = res.path;
    exportDialogTitle.value = t("settings.csvExported");
    exportDialogOpen.value = true;
  } catch (e) {
    log.error("导出 CSV 失败", e);
    showAlert("warn", t("settings.exportFailed"), t("settings.exportFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
  }
}

async function reveal(path: string) {
  try {
    await tracker.revealPath(path);
  } catch (e) {
    showAlert("warn", t("settings.openFailed"), t("settings.openFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
  }
}

async function copy(path: string) {
  try {
    await navigator.clipboard.writeText(path);
    showAlert("info", t("settings.copied"), t("settings.copiedMsg"));
  } catch {
    showAlert("warn", t("settings.copyFailed"), t("settings.copyFailedMsg", { err: path }));
  }
}

const logSize = ref<number | null>(null);
const logExportDialogOpen = ref(false);
const logExportPath = ref("");

function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  const i = Math.floor(Math.log(bytes) / Math.log(1024));
  return `${(bytes / Math.pow(1024, i)).toFixed(2)} ${units[i]}`;
}

async function refreshLogSize() {
  if (!isTauri) {
    logSize.value = 0;
    return;
  }
  try {
    const size = await invoke<number>("get_log_size");
    logSize.value = size;
  } catch (e) {
    log.error("读取日志大小失败", e);
    logSize.value = null;
  }
}

async function exportLogs() {
  try {
    const res = await invoke<{ path: string }>("export_logs");
    logExportPath.value = res.path;
    logExportDialogOpen.value = true;
    void refreshLogSize();
  } catch (e) {
    log.error("导出日志失败", e);
    showAlert("warn", t("settings.exportFailed"), t("settings.exportFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
  }
}

async function revealLogDir() {
  try {
    const logDir = await invoke<string>("get_log_dir");
    await tracker.revealPath(logDir);
  } catch (e) {
    log.error("打开日志目录失败", e);
    showAlert("warn", t("settings.openFailed"), t("settings.openFailedMsg", { err: e instanceof Error ? e.message : String(e) }));
  }
}

function pickImport() {
  fileInput.value?.click();
}

async function onImport(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  try {
    const text = await file.text();
    const n = await tracker.importData(text);
    showAlert("info", t("settings.importSuccess"), t("settings.importedMsg", { n }));
  } catch (err) {
    log.error("导入失败", err);
    showAlert("warn", t("settings.importFailed"), t("settings.importFailedMsg", { err: err instanceof Error ? err.message : String(err) }));
  } finally {
    (e.target as HTMLInputElement).value = "";
  }
}

async function goDownload(url: string) {
  try {
    await tracker.openUrl(url);
  } catch (e: any) {
    showAlert("warn", t("settings.openFailed"), t("settings.openDownloadFailed", { err: e?.message || e, url }));
  }
}

async function onCheckUpdate() {
  checking.value = true;
  updateResult.value = null;
  try {
    // v1.2.11：若本平台支持应用内升级，**先**问官方 updater。
    // 为什么先问它：它读的是 latest.json 的 version 字段，且带签名校验，
    // 与「真正会被安装的东西」严格一致；旧的 checkUpdate 读的是 GitHub tag，
    // 两者在「tag 已推、包还没传完」的窗口期会不一致 —— 那时旧通道说「有新版」
    // 但点一键升级会拿到 TargetsNotFound。所以能走 udpater 就只信它。
    if (nativeUpdate.value) {
      const appUpd = await appUpdate.check();
      if (appUpd) {
        // 复用 UpdateInfo 的形状，让下面这段模板不必再分两套。
        // url 留空：应用内升级不需要下载页链接。但 notes 可能为空，
        // 前端只显示版本号，不需要为它做特殊分支。
        updateResult.value = {
          current: appUpd.current,
          latest: appUpd.version,
          has_update: true,
          url: "",
          notes: appUpd.notes,
        };
        showAlert("info", t("settings.foundNew"), t("settings.newVersionMsg", {
          current: appUpd.current,
          latest: appUpd.version,
        }));
        return;
      }
      // appUpd === null：已是最新。**不要**再落到旧通道 —— 见上一条注释，
      // 旧通道可能因为「tag 先推、包后传」而误报有新版。
      showAlert("info", t("settings.upToDate", { current: version.value }), t("settings.upToDateMsg", { current: version.value }));
      return;
    }

    const res = await tracker.checkUpdate();
    updateResult.value = res;
    if (res.has_update) {
      showAlert("info", t("settings.foundNew"), t("settings.newVersionMsg", { current: res.current, latest: res.latest }));
    } else {
      showAlert("info", t("settings.upToDate", { current: res.current }), t("settings.upToDateMsg", { current: res.current }));
    }
  } catch (e: any) {
    log.error("检查更新失败", e);
    showAlert("warn", t("settings.checkUpdateFailed"), t("settings.checkUpdateFailedMsg", { err: e?.message || e }));
  } finally {
    checking.value = false;
  }
}

/**
 * 应用内升级：下载 → 验签 → 交给平台安装器。
 *
 * ⚠️ **不要在这里写「安装成功」**：Windows 上 Rust 侧 `install_inner` 拉起
 * setup.exe 后立刻 `process::exit(0)`，`install()` 的 Promise 永远不会 resolve，
 * 所以 `await` 之后的成功分支在 Windows 上**执行不到**。用户看到的最后画面是
 * 进度条满格 → 应用消失 → 安装器接管。Linux 上 Promise 会 resolve，但 Rust 侧
 * 紧接着调 `app.restart()`，进程立刻重启，也不需要成功提示。
 *
 * 因此这里只处理「失败」分支 —— 成功时进程要么没了、要么在重启，没有可展示的界面。
 */
async function onInstallUpdate() {
  if (installing.value) return;
  installing.value = true;
  progressText.value = t("settings.updatePreparing");
  try {
    await appUpdate.install((p) => {
      if (p.total && p.total > 0) {
        const pct = Math.min(100, Math.round((p.downloaded / p.total) * 100));
        progressText.value = t("settings.updateDownloading", {
          pct,
          mb: (p.downloaded / 1048576).toFixed(1),
          total: (p.total / 1048576).toFixed(1),
        });
      } else {
        // 服务端没给 Content-Length（分块传输）→ 只能显示已下载量，不编造百分比。
        progressText.value = t("settings.updateDownloadingUnknown", {
          mb: (p.downloaded / 1048576).toFixed(1),
        });
      }
    });
    // 走到这里只有两种情况：① Linux 装完（随后进程重启）② Windows 安装器拉起失败。
    // 后者在 Rust 侧已转成 Err，正常不会到这里；若真到了，说明安装器静默失败，
    // 给用户一句「重启后生效」比什么都不说安全。
    progressText.value = t("settings.updateRestarting");
  } catch (e: any) {
    log.error("应用内升级失败", e);
    installing.value = false;
    progressText.value = "";
    showAlert("warn", t("settings.updateFailed"), t("settings.updateFailedMsg", { err: e?.message || e }));
  }
}
</script>

<style scoped>
/* ============ v0.6.2-beta.19 卡片化样式 ============ */
.settings {
  display: flex;
  flex-direction: column;
  gap: 16px;
  max-width: 720px;
}

/* 页头：左侧品牌色横条 + 标题 */
.settings-header {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 4px 0 8px;
}
.settings-header h2 {
  font-size: 20px;
  font-weight: 700;
  color: var(--text);
  margin: 0;
  letter-spacing: 0.2px;
}
.header-bar {
  width: 4px;
  height: 22px;
  border-radius: 2px;
  background: var(--accent, #ff7e27);
}

/* 卡片本体 */
.setting-card {
  background: var(--card);
  border: 1px solid var(--border);
  border-radius: 14px;
  padding: 16px 18px;
  transition: box-shadow 0.18s ease, border-color 0.18s ease;
}
.setting-card:hover {
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.04);
}

/* 返回按钮样式统一走全局 .subpage-back（src/style.css，v1.3.0） */
.subpage-head {
  flex-wrap: wrap;
}
.rule-scroll {
  max-height: 46vh;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-right: 4px;
}

/* 卡片头：图标 + 标题/副标题 */
.card-head {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 14px;
}
.head-icon {
  width: 40px;
  height: 40px;
  flex-shrink: 0;
  border-radius: 11px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #fff;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.06);
}
.icon-orange { background: linear-gradient(135deg, #ff8a3d, #ff7e27); }
.icon-blue   { background: linear-gradient(135deg, #5a9cff, #3b82f6); }
.icon-green  { background: linear-gradient(135deg, #4cd998, #34c759); }
.icon-red    { background: linear-gradient(135deg, #ff6b6b, #ef4444); }
.icon-pink   { background: linear-gradient(135deg, #ff8db3, #ff6b9d); }

.head-text { min-width: 0; }
.head-text h3 {
  font-size: 15px;
  font-weight: 600;
  margin: 0;
  color: var(--text);
  line-height: 1.3;
}
.head-text p {
  font-size: 12.5px;
  color: var(--text-dim, #86868b);
  margin: 2px 0 0;
  line-height: 1.45;
}

/* 卡片 body */
.card-body { padding: 2px 0 0; }

/* 表单行 */
.form-row { margin-bottom: 14px; }
.form-row:last-of-type { margin-bottom: 8px; }
.form-row > label {
  display: block;
  font-size: 13px;
  color: var(--text-dim, #86868b);
  margin-bottom: 6px;
  font-weight: 500;
}
.form-row.row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.form-row.row > label { margin-bottom: 0; }
.field-hint {
  font-size: 12px;
  color: var(--text-dim, #86868b);
  margin: 6px 0 0;
  line-height: 1.5;
}

/* 快捷键录制控件（v0.8.0 修订） */
.hotkey-row {
  display: flex;
  align-items: center;
  gap: 8px;
}
.hotkey-btn {
  min-width: 148px;
  padding: 8px 14px;
  border: 1px dashed var(--border);
  border-radius: 8px;
  background: var(--bg, #f5f5f7);
  color: var(--text);
  font-size: 13px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  cursor: pointer;
  transition: border-color 0.15s, background 0.15s, color 0.15s;
}
.hotkey-btn:hover:not(:disabled) {
  border-color: #2f6bff;
}
.hotkey-btn.recording {
  border-style: solid;
  border-color: #2f6bff;
  background: rgba(47, 107, 255, 0.12);
  color: #2f6bff;
}
.hotkey-btn.invalid {
  border-color: #ef4444;
  color: #ef4444;
}
.hotkey-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
.field-hint--error {
  color: #ef4444;
}

/* 文本输入 */
.text-input {
  width: 100%;
  max-width: 320px;
  padding: 8px 12px;
  border: 1px solid var(--border);
  border-radius: 8px;
  font-size: 14px;
  background: var(--bg, #f5f5f7);
  color: var(--text);
  transition: border-color 0.15s, background 0.15s;
}
.text-input:focus {
  outline: none;
  border-color: var(--accent, #ff7e27);
  background: var(--card);
  box-shadow: 0 0 0 3px rgba(255, 126, 39, 0.12);
}
.text-input.narrow { max-width: 160px; }

/* v1.3.0（P7-C）：使用提醒规则行（类型 / 目标应用 / 分钟 / 休息重置 / 启用 / 删除） */
.reminder-rule {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  margin-bottom: 8px;
}
.reminder-rule .text-input { width: auto; }
.reminder-rule .rm-kind { min-width: 150px; }
.reminder-rule .rm-app { min-width: 150px; max-width: 200px; }
.reminder-rule .rm-minutes { width: 78px; min-width: 0; }
.reminder-rule .rm-minutes-wrap {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.reminder-rule .rm-unit {
  color: var(--muted);
  font-size: 13px;
}

/* v1.3.0（P7-B）：窗口标题脱敏规则行（匹配方式 / 匹配值 / 处理方式 / 启用 / 删除） */
.title-mask-rule {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  margin-bottom: 8px;
}
.title-mask-rule .text-input { width: auto; }
.title-mask-rule .tm-match { min-width: 104px; }
.title-mask-rule .tm-pattern { flex: 1; min-width: 160px; max-width: 320px; }
.title-mask-rule .tm-action { min-width: 140px; }

/* 胶囊式单选（语言） */
.radio-pills {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
}
.radio-pill {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 7px 14px;
  border: 1.5px solid var(--border);
  border-radius: 999px;
  font-size: 13px;
  color: var(--text);
  background: var(--bg, #f5f5f7);
  cursor: pointer;
  user-select: none;
  -webkit-user-select: none;
  transition: border-color 0.15s, background 0.15s, color 0.15s;
}
.radio-pill:hover { border-color: rgba(255, 126, 39, 0.45); }
.radio-pill.active {
  border-color: var(--accent, #ff7e27);
  background: rgba(255, 126, 39, 0.08);
  color: var(--accent, #ff7e27);
  font-weight: 500;
}
.radio-pill input { display: none; }
.radio-dot {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 1.5px solid var(--border);
  background: var(--card);
  position: relative;
  flex-shrink: 0;
  transition: border-color 0.15s, background 0.15s;
}
.radio-pill.active .radio-dot {
  border-color: var(--accent, #ff7e27);
  background: var(--accent, #ff7e27);
}
.radio-pill.active .radio-dot::after {
  content: '';
  position: absolute;
  inset: 3px;
  background: #fff;
  border-radius: 50%;
}

/* 卡片底部操作 */
.card-actions {
  display: flex;
  justify-content: flex-end;
  margin-top: 8px;
  padding-top: 12px;
  border-top: 1px dashed rgba(0, 0, 0, 0.06);
}

/* 主按钮（实心品牌色） */
.primary-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border: none;
  background: var(--accent, #ff7e27);
  color: #fff;
  padding: 8px 18px;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: background 0.15s, transform 0.05s;
}
.primary-btn:hover { background: #f56f1a; }
.primary-btn:active { transform: scale(0.97); }
.primary-btn:disabled { opacity: 0.5; cursor: not-allowed; }
.primary-btn.outline {
  background: transparent;
  color: var(--accent, #ff7e27);
  border: 1px solid var(--accent, #ff7e27);
}
.primary-btn.outline:hover { background: rgba(255, 126, 39, 0.08); }

/* Ghost 按钮（次要操作） */
.ghost-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border: 1px solid var(--border);
  background: var(--bg, #f5f5f7);
  color: var(--text);
  padding: 7px 14px;
  border-radius: 8px;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s;
}
.ghost-btn:hover {
  border-color: var(--accent, #ff7e27);
  color: var(--accent, #ff7e27);
  background: rgba(255, 126, 39, 0.05);
}
.ghost-btn:active { transform: scale(0.97); }
.ghost-btn.danger:hover {
  border-color: #ef4444;
  color: #ef4444;
  background: rgba(239, 68, 68, 0.05);
}

/* 危险按钮 */
.danger-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border: 1px solid rgba(239, 68, 68, 0.4);
  background: rgba(239, 68, 68, 0.04);
  color: #ef4444;
  padding: 7px 14px;
  border-radius: 8px;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s;
}
.danger-btn:hover {
  background: rgba(239, 68, 68, 0.1);
  border-color: #ef4444;
}
.danger-btn:active { transform: scale(0.97); }
.danger-hint {
  font-size: 12px;
  color: #ef4444;
  margin: 8px 0 0;
  line-height: 1.5;
  opacity: 0.8;
}

/* 按钮行 */
.btn-row {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  margin-top: 4px;
}
.btn-row-end { justify-content: flex-end; }

/* 自动备份：路径选择行 + 上次备份行 */
.path-row {
  display: flex;
  gap: 8px;
  align-items: center;
}
.path-row .text-input { flex: 1; max-width: none; }
.path-row .ghost-btn { flex-shrink: 0; }
.form-row.row.between { justify-content: space-between; }
.last-backup {
  font-size: 12.5px;
  color: var(--text-dim, #86868b);
}
.last-backup b { color: var(--text); font-weight: 600; }

/* 设备 ID 条 */
.id-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}
.id-mono {
  flex: 1;
  min-width: 200px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  padding: 8px 12px;
  background: var(--bg, #f5f5f7);
  border: 1px solid var(--border);
  border-radius: 8px;
  color: var(--text);
  word-break: break-all;
}
.id-actions { display: flex; gap: 6px; flex-shrink: 0; }

/* 子区（缩进 + 顶部虚线） */
.sub-zone {
  margin-top: 16px;
  padding-top: 12px;
  border-top: 1px dashed rgba(0, 0, 0, 0.08);
}
.sub-zone.disabled {
  opacity: 0.45;
  pointer-events: none;
}
.network-public-ip-row {
  margin-top: 14px;
  padding-top: 12px;
  border-top: 1px solid var(--border);
}
.network-public-ip-hint {
  /* 第三方服务与公网 IP 提示必须始终可读，不能随开关状态淡化。 */
  color: var(--text-dim, #86868b);
}
/* v0.7.6：状态栏子项复选框（基础原生 checkbox + 大点击区） */
.check-input {
  width: 18px;
  height: 18px;
  cursor: pointer;
  accent-color: #3b82f6;
}
.check-input:disabled {
  cursor: not-allowed;
}
/* v0.7.6：非 macOS 平台内存项禁用态（配合后端 MEMORY_SUPPORTED） */
.op-muted {
  opacity: 0.5;
}
.op-muted .check-input {
  cursor: not-allowed;
}
.platform-note {
  margin-left: 6px;
  font-size: 11px;
  color: var(--text-dim, #86868b);
  font-weight: 400;
}
.sub-zone h4 {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  font-weight: 600;
  margin: 0 0 6px;
  color: var(--text);
}

/* 关于区（meta 行） */
.about-list { display: flex; flex-direction: column; gap: 0; }
.meta-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 0;
  font-size: 13px;
  border-bottom: 1px solid var(--border);
}
.meta-row:last-child { border-bottom: none; }
.meta-label { color: var(--text-dim, #86868b); }
.meta-value { color: var(--text); font-weight: 500; }
.meta-value.mono {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12.5px;
}

/* 危险区卡片 */
.danger-card {
  border-color: rgba(239, 68, 68, 0.25);
  background: linear-gradient(to bottom, var(--card), rgba(239, 68, 68, 0.02));
}

/* Toggle Switch（iOS 风） */
.toggle-switch {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
  user-select: none;
  -webkit-user-select: none;
  flex-shrink: 0;
  white-space: nowrap;
}
.toggle-switch input {
  opacity: 0;
  width: 0;
  height: 0;
  position: absolute;
}
.toggle-slider {
  display: inline-block; /* span 默认 inline 会让 width/height 失效，必须显式声明 */
  position: relative;
  width: 44px;
  height: 24px;
  flex-shrink: 0;
  background: #d1d1d6;
  border-radius: 12px;
  transition: background 0.25s ease;
  vertical-align: middle;
}
.toggle-slider::after {
  content: '';
  position: absolute;
  top: 2px;
  left: 2px;
  width: 20px;
  height: 20px;
  background: #fff;
  border-radius: 50%;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
  transition: transform 0.25s ease;
}
.toggle-switch.on .toggle-slider { background: var(--accent, #ff7e27); }
.toggle-switch.on .toggle-slider::after { transform: translateX(20px); }
.toggle-state {
  font-size: 12.5px;
  color: var(--text-dim, #86868b);
  font-weight: 500;
}
.toggle-switch.on .toggle-state { color: var(--accent, #ff7e27); }

/* 更新结果行 */
.outdated { color: var(--accent, #FF7E27) !important; }
.link-btn {
  margin-left: 8px;
  background: none;
  border: 1px solid var(--accent, #FF7E27);
  color: var(--accent, #FF7E27);
  padding: 2px 10px;
  border-radius: 6px;
  font-size: 12px;
  cursor: pointer;
}
.link-btn:hover { background: var(--accent, #FF7E27); color: #fff; }

/* 按设备清理弹窗内设备列表 */
.device-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 360px;
  overflow: auto;
  padding: 4px 2px;
}
.device-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 8px 10px;
  border: 1px solid var(--border);
  border-radius: 8px;
  cursor: pointer;
  transition: border-color 0.15s, background 0.15s;
}
.device-row:hover { background: var(--bg-soft, rgba(0, 0, 0, 0.03)); }
.device-row.checked {
  border-color: var(--accent, #FF7E27);
  background: rgba(255, 126, 39, 0.06);
}
.device-row input[type="checkbox"] { margin-top: 4px; cursor: pointer; }
.device-info { flex: 1; min-width: 0; }
.device-name {
  font-weight: 600;
  font-size: 13px;
  display: flex;
  align-items: center;
  gap: 8px;
}
.device-meta {
  font-size: 11px;
  color: var(--text-dim);
  margin-top: 4px;
  display: flex;
  gap: 4px;
  flex-wrap: wrap;
}
.self-tag {
  font-size: 10px;
  padding: 1px 6px;
  border-radius: 8px;
  background: var(--accent, #FF7E27);
  color: #fff;
}
.default-tag {
  font-size: 10px;
  padding: 1px 6px;
  border-radius: 8px;
  background: rgba(192, 57, 43, 0.12);
  color: #c0392b;
}
.empty {
  text-align: center;
  color: var(--text-dim);
  padding: 24px 0;
}

/* ===== v0.8.0：屏幕截图卡片 ===== */
.zone-title {
  margin: 14px 0 6px;
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
}

/* ============ v1.2.10：权限中心卡片 ============ */
/* 刷新按钮推到卡片头右端 —— 它是「查询」不是「操作」，不和下面的授权按钮抢视觉位。 */
.perm-refresh {
  margin-left: auto;
  flex-shrink: 0;
  padding: 5px 10px;
  font-size: 12px;
}
.perm-row + .perm-row {
  margin-top: 14px;
  padding-top: 12px;
  border-top: 1px dashed rgba(0, 0, 0, 0.08);
}
.perm-main {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}
.perm-label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text);
}
.perm-badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 8px;
  border-radius: 999px;
  font-size: 12px;
  font-weight: 500;
  line-height: 1.5;
}
/* 颜色走 style.css 的语义变量，深浅色模式自动跟随（不硬编码绿/红） */
.perm-badge.ok {
  color: var(--success);
  background: rgba(52, 199, 89, 0.1);
}
.perm-badge.bad {
  color: var(--danger);
  background: rgba(255, 59, 48, 0.09);
}
.perm-badge.pending {
  color: var(--text-dim, #86868b);
  background: rgba(0, 0, 0, 0.04);
}
.perm-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: currentColor;
  flex-shrink: 0;
}
.perm-actions {
  margin-left: auto;
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}
.perm-hint-warn {
  color: var(--danger);
  opacity: 0.85;
  margin-top: 10px;
}
.perm-hint-nomac {
  margin-top: 0;
}
.dir-row {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  flex: 1;
  justify-content: flex-end;
}
.path-text {
  max-width: 300px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12px;
  color: var(--muted);
}
.range-input {
  width: 180px;
  accent-color: var(--accent);
}
/* ===== v0.9.0：取字引擎选择（胶囊式卡片，与语言选择同风格） ===== */
.engine-picker {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
  margin-top: 6px;
}
.engine-opt {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 9px 11px;
  border: 1px solid var(--border);
  border-radius: 10px;
  background: var(--card);
  cursor: pointer;
  transition: border-color 0.15s, background 0.15s;
}
.engine-opt:hover:not(.off) {
  border-color: var(--accent);
}
.engine-opt.on {
  border-color: var(--accent);
  background: var(--accent-soft, var(--seg-bg));
}
/* 资源缺失：置灰不可选（禁用态要让用户一眼看出「不是我不想给，是这儿没有」） */
.engine-opt.off {
  opacity: 0.5;
  cursor: not-allowed;
}
.engine-opt input {
  display: none;
}
.engine-opt b {
  font-size: 13px;
  font-weight: 600;
  color: var(--text);
}
.engine-opt span {
  font-size: 11px;
  line-height: 1.45;
  color: var(--muted);
}
.shot-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
  gap: 12px;
  margin-top: 8px;
}
.shot-item {
  /* v0.9.7 修复：勾选框 .shot-check 是 absolute 定位，锚点必须是卡片自身。
     原实现漏了这行 → 勾选框全部脱锚到页面左上角叠成一团，
     卡片上「看起来该点的位置」什么都没有 → 单选点不动、只有全选能用。 */
  position: relative;
  margin: 0;
  border: 1px solid var(--border);
  border-radius: 10px;
  overflow: hidden;
  background: var(--card);
}
.shot-img {
  display: block;
  width: 100%;
  height: 108px;
  object-fit: cover;
  background: var(--seg-bg);
}
.shot-img--empty {
  background: repeating-linear-gradient(
    45deg,
    var(--seg-bg),
    var(--seg-bg) 8px,
    var(--border) 8px,
    var(--border) 16px
  );
}
.shot-cap {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px 10px;
}
.shot-meta {
  font-size: 11px;
  color: var(--muted);
}
.shot-date {
  color: var(--text-dim);
}
.shot-actions {
  display: flex;
  gap: 6px;
  margin-top: 2px;
}
.shot-actions .ghost-btn,
.shot-actions .danger-btn {
  padding: 2px 8px;
  font-size: 11px;
}
/* v0.9.1：截图历史多选工具栏与勾选框 */
.shot-toolbar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 8px;
}
.shot-sel-count {
  font-size: 12px;
  color: var(--muted);
}
.shot-item.selected {
  border-color: var(--accent);
  box-shadow: 0 0 0 2px var(--accent) inset;
}
/* v0.9.7：多选模式下整卡可点（点图片任意位置 = 切换勾选），光标给提示 */
.shot-item.selectable {
  cursor: pointer;
}
.shot-check {
  position: absolute;
  top: 6px;
  left: 6px;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  background: rgba(0, 0, 0, 0.45);
  border-radius: 6px;
  cursor: pointer;
}
.shot-check input {
  width: 15px;
  height: 15px;
  cursor: pointer;
}
</style>
