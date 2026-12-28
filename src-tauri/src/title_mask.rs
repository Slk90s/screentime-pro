//! 窗口标题脱敏规则（v1.3.0 · P7-M3 / P7-B，纯逻辑 + 配置读写）
//!
//! ## 口径（用户已确认）
//! - **只对新数据生效**：开启后新采集写入的会话标题、实时对外返回的标题、今后导入的标题
//!   按规则处理；**已有历史记录保持原样**，不提供回填 / 重扫 / 一键重写历史的命令与入口。
//! - **先分类、后脱敏**：`classifier::classify_app` 在采集侧仍用原始标题算分类，
//!   本模块只作用在「落库 / 实时返回 / 导入落库」三个出口。
//! - 配置存 `settings` 表键 `title_mask_config`（JSON），缺省关闭 + 空规则 →
//!   老库升级零行为变化，无 DDL 变更。
//!
//! ## 匹配语义（对齐 `classifier.rs`）
//! - `contains` / `equals` / `prefix` / `suffix`：两侧小写后比较（忽略大小写）；
//! - `regex`：`RegexBuilder::case_insensitive(true)`，非法正则运行期视为不命中并 warn 一次。
//!
//! ## 处理方式
//! - `hide`：整段替换为 [`MASK_PLACEHOLDER`]；
//! - `redact`：把命中片段替换为 `***`；
//! - 多条规则按顺序评估，**第一条命中即生效**；`enabled=false` 的规则跳过。
//!
//! 修改历史：
//!   - 2026-12-28 @v1.3.0: 修复 - 审查 G6：`redact` 的切片全部加 `is_char_boundary` 校验——
//!     大小写映射改变字节数且增减抵消时（如 pattern=`İ` + 标题 `İẞ`），原实现会在
//!     非字符边界切片 panic，进而静默终止采样循环；非法切点统一退化为整串替换。
//!   - 2026-12-26 @v1.3.0: 新增 - P7-B 窗口标题脱敏：规则结构 / 校验 / 脱敏 / 导入包批量脱敏 +
//!     两条 IPC（`title_mask_get_config` / `title_mask_set_config`）+ 单测。

use crate::db::{AppDb, ExportBundle};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// `settings` 表里的配置键名。
pub const SETTINGS_KEY: &str = "title_mask_config";
/// `hide` 动作的整段占位（数据值，不随界面语言变化）。
pub const MASK_PLACEHOLDER: &str = "（已脱敏）";
/// `redact` 动作的命中片段占位。
pub const REDACT_TOKEN: &str = "***";
/// 合法匹配方式（与 `classifier.rs` 的 match_type 对齐）。
pub const MATCH_TYPES: [&str; 5] = ["contains", "equals", "prefix", "suffix", "regex"];
/// 合法处理方式。
pub const ACTIONS: [&str; 2] = ["hide", "redact"];

/// 标题脱敏总配置。缺省 = 关闭 + 空规则（升级零行为变化）。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TitleMaskConfig {
    pub enabled: bool,
    pub rules: Vec<TitleMaskRule>,
}

/// 单条脱敏规则。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TitleMaskRule {
    /// 前端生成的唯一 id（后端不解析，仅透传与回显）
    pub id: String,
    /// 匹配方式：contains | equals | prefix | suffix | regex
    pub match_type: String,
    /// 匹配值（运行期要求非空；校验在 `validate`）
    pub pattern: String,
    /// 处理方式：hide（整段隐藏）| redact（命中片段替换为 ***）
    pub action: String,
    /// 是否启用
    pub enabled: bool,
}

impl Default for TitleMaskRule {
    fn default() -> Self {
        Self {
            id: String::new(),
            match_type: "contains".to_string(),
            pattern: String::new(),
            action: "hide".to_string(),
            enabled: true,
        }
    }
}

impl TitleMaskConfig {
    /// 启动时从 `settings` 读取；缺键 → 默认（关闭）；解析失败 → warn 并回退默认。
    pub fn load(db: &AppDb) -> Self {
        let Some(raw) = db.get_setting(SETTINGS_KEY) else {
            return Self::default();
        };
        match serde_json::from_str(&raw) {
            Ok(cfg) => cfg,
            Err(err) => {
                tracing::warn!(error = %err, "标题脱敏配置解析失败，回退为关闭");
                Self::default()
            }
        }
    }

    /// 写入 `settings`（JSON 文本）。
    pub fn save(&self, db: &AppDb) -> Result<(), String> {
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        db.set_setting(SETTINGS_KEY, &json).map_err(|e| e.to_string())
    }
}

/// 取当前生效配置的副本（写库 / 实时返回 / 导入三处出口共用）。
pub fn current(state: &crate::AppState) -> TitleMaskConfig {
    state
        .title_mask
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// 保存前校验：空匹配值、非法 match_type / action、非法 regex → 带规则序号的错误说明。
pub fn validate(cfg: &TitleMaskConfig) -> Result<(), String> {
    for (index, rule) in cfg.rules.iter().enumerate() {
        let no = index + 1;
        if rule.pattern.trim().is_empty() {
            return Err(format!("第 {no} 条脱敏规则：匹配值不能为空"));
        }
        if !MATCH_TYPES.contains(&rule.match_type.as_str()) {
            return Err(format!(
                "第 {no} 条脱敏规则：不支持的匹配方式「{}」",
                rule.match_type
            ));
        }
        if !ACTIONS.contains(&rule.action.as_str()) {
            return Err(format!(
                "第 {no} 条脱敏规则：不支持的处理方式「{}」",
                rule.action
            ));
        }
        if rule.match_type == "regex" {
            if let Err(err) = regex::RegexBuilder::new(&rule.pattern)
                .case_insensitive(true)
                .build()
            {
                return Err(format!("第 {no} 条脱敏规则：正则表达式无效（{err}）"));
            }
        }
    }
    Ok(())
}

/// 构造大小写不敏感的正则；非法模式只 `warn` 一次并视为不命中（不 panic）。
fn build_regex(rule: &TitleMaskRule) -> Option<regex::Regex> {
    match regex::RegexBuilder::new(&rule.pattern)
        .case_insensitive(true)
        .build()
    {
        Ok(re) => Some(re),
        Err(err) => {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| {
                tracing::warn!(error = %err, "标题脱敏规则的正则无效，运行期按不命中处理");
            });
            None
        }
    }
}

/// 单条规则是否命中（忽略大小写，语义对齐 `classifier::rule_matches`）。
fn rule_hits(rule: &TitleMaskRule, text: &str) -> bool {
    let lower_text = text.to_lowercase();
    let pattern_lower = rule.pattern.to_lowercase();
    match rule.match_type.as_str() {
        "equals" => lower_text == pattern_lower,
        "prefix" => lower_text.starts_with(&pattern_lower),
        "suffix" => lower_text.ends_with(&pattern_lower),
        "regex" => build_regex(rule).is_some_and(|re| re.is_match(text)),
        _ => lower_text.contains(&pattern_lower),
    }
}

/// `redact`：把命中片段替换为 `***`（不重叠）。
///
/// ⚠️ v1.3.0 修复（审查 G6）：`to_lowercase` 会改变个别字符的字节数——
/// `İ`（U+0130，2 字节）小写成 `i` + U+0307（3 字节），`ẞ`（U+1E9E，3 字节）小写成
/// `ß`（U+00DF，2 字节）。只比较总字节长度相等（`aligned`）**不能**保证小写串的下标
/// 落在原串的字符边界上：长度增减互相抵消的组合（如规则 pattern=`İ` + 标题 `İẞ`，
/// 两侧都是 5 字节）会让 `&text[3..]` 切进 `ẞ`（字节 2..5）中间，直接 panic——
/// 而调用点在采样落库任务里，panic 会静默终止整个采样循环（tracking 仍为 true，
/// 界面假死）。因此**所有切片前必须做 `is_char_boundary` 校验**，任一切点非法一律
/// 退化为整串替换（宁可多脱敏也不留原文残片，更不能 panic）。
fn redact_text(rule: &TitleMaskRule, text: &str) -> String {
    let text_lower = text.to_lowercase();
    let pattern_lower = rule.pattern.to_lowercase();
    let aligned = text_lower.len() == text.len();
    match rule.match_type.as_str() {
        "equals" => REDACT_TOKEN.to_string(),
        "prefix" => {
            if !text_lower.starts_with(&pattern_lower) {
                return text.to_string();
            }
            let idx = pattern_lower.len();
            if aligned && text.is_char_boundary(idx) {
                format!("{REDACT_TOKEN}{}", &text[idx..])
            } else {
                REDACT_TOKEN.to_string()
            }
        }
        "suffix" => {
            if !text_lower.ends_with(&pattern_lower) {
                return text.to_string();
            }
            let idx = text.len() - pattern_lower.len();
            if aligned && text.is_char_boundary(idx) {
                let head = &text[..idx];
                format!("{head}{REDACT_TOKEN}")
            } else {
                REDACT_TOKEN.to_string()
            }
        }
        "regex" => match build_regex(rule) {
            Some(re) => re.replace_all(text, REDACT_TOKEN).into_owned(),
            None => text.to_string(),
        },
        _ => {
            // contains（默认口径）
            if !text_lower.contains(&pattern_lower) {
                return text.to_string();
            }
            if !aligned {
                return REDACT_TOKEN.to_string();
            }
            let mut out = String::with_capacity(text.len());
            let mut cursor = 0usize;
            for (idx, _) in text_lower.match_indices(&pattern_lower) {
                if idx < cursor {
                    continue; // 跳过与上一次替换重叠的命中
                }
                // 命中区间在原串上必须落在字符边界内；非法即整串替换兜底（fail-closed）
                let end = idx + pattern_lower.len();
                if !text.is_char_boundary(idx) || !text.is_char_boundary(end) {
                    return REDACT_TOKEN.to_string();
                }
                out.push_str(&text[cursor..idx]);
                out.push_str(REDACT_TOKEN);
                cursor = end;
            }
            out.push_str(&text[cursor..]);
            out
        }
    }
}

/// 对单个标题执行脱敏。
///
/// - 配置关闭 / `title` 为 `None` / 空串 → 原样返回；
/// - 已是 [`MASK_PLACEHOLDER`] → 原样返回（`hide` 幂等）；
/// - 逐条评估启用的规则，第一条命中即生效；无命中返回原文。
pub fn mask_title(cfg: &TitleMaskConfig, title: Option<&str>) -> Option<String> {
    let raw = title?;
    if !cfg.enabled || raw.is_empty() || raw == MASK_PLACEHOLDER {
        return Some(raw.to_string());
    }
    for rule in cfg.rules.iter().filter(|rule| rule.enabled) {
        // 运行期兜底：空匹配值不参与（否则 contains("") 会命中一切）
        if rule.pattern.trim().is_empty() {
            continue;
        }
        if !rule_hits(rule, raw) {
            continue;
        }
        return Some(match rule.action.as_str() {
            "redact" => redact_text(rule, raw),
            // hide 与未知动作：一律整段隐藏（fail-closed，避免配置脏值导致原文外泄）
            _ => MASK_PLACEHOLDER.to_string(),
        });
    }
    Some(raw.to_string())
}

/// 导入路径：对导出包内全部会话标题就地脱敏（不改动 apps / devices / key_usage）。
pub fn mask_bundle_sessions(bundle: &mut ExportBundle, cfg: &TitleMaskConfig) {
    if !cfg.enabled {
        return;
    }
    for session in &mut bundle.sessions {
        session.window_title = mask_title(cfg, session.window_title.as_deref());
    }
}

// ===== IPC 命令（v1.3.0 · P7-B，+2）=====

/// 读取当前标题脱敏配置（读内存缓存，不查库）。
#[tauri::command]
pub fn title_mask_get_config(state: tauri::State<'_, Arc<crate::AppState>>) -> TitleMaskConfig {
    current(&state)
}

/// 保存标题脱敏配置：先校验，再落 `settings`，最后更新缓存。
#[tauri::command]
pub fn title_mask_set_config(
    state: tauri::State<'_, Arc<crate::AppState>>,
    config: TitleMaskConfig,
) -> Result<(), String> {
    validate(&config)?;
    config.save(&state.db)?;
    *state.title_mask.write().unwrap_or_else(|e| e.into_inner()) = config;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::ExportSession;

    fn rule(match_type: &str, pattern: &str, action: &str, enabled: bool) -> TitleMaskRule {
        TitleMaskRule {
            id: format!("r-{match_type}-{pattern}"),
            match_type: match_type.to_string(),
            pattern: pattern.to_string(),
            action: action.to_string(),
            enabled,
        }
    }

    fn cfg(rules: Vec<TitleMaskRule>) -> TitleMaskConfig {
        TitleMaskConfig {
            enabled: true,
            rules,
        }
    }

    fn masked(cfg: &TitleMaskConfig, title: &str) -> String {
        mask_title(cfg, Some(title)).expect("Some 输入必须返回 Some")
    }

    #[test]
    fn redact_case_length_changing_chars_never_panic() {
        // v1.3.0（审查 G6）回归：İ(U+0130 2B)→小写 i+U+0307(3B)、ẞ(U+1E9E 3B)→ß(2B)。
        // 长度增减互相抵消时 aligned=true，但小写串的下标落在原串非字符边界上——
        // 修复前 &text[3..] 切进 ẞ（字节 2..5）内部，确定性 panic。
        // prefix：原串 İẞ = 2+3=5B，小写 i·ß = 3+2=5B，aligned 成立且命中。
        let c = cfg(vec![rule("prefix", "İ", "redact", true)]);
        assert_eq!(masked(&c, "İ\u{1E9E}"), REDACT_TOKEN, "切点非法必须整串替换");
        // suffix：pattern ẞ 小写 ß(2B)，切点 text.len()-2=3 落在 İẞ 的 ẞ 中间
        let c = cfg(vec![rule("suffix", "ẞ", "redact", true)]);
        assert_eq!(masked(&c, "İ\u{1E9E}"), REDACT_TOKEN);
        // contains：pattern ß 配标题 ẞİx（两侧均 6B，aligned 成立，命中区间跨界）
        let c = cfg(vec![rule("contains", "ß", "redact", true)]);
        assert_eq!(masked(&c, "\u{1E9E}İx"), REDACT_TOKEN);
        // 常规 ASCII 路径不受影响：仍按片段替换
        let c = cfg(vec![rule("prefix", "secret", "redact", true)]);
        assert_eq!(masked(&c, "Secret: hello"), "***: hello");
        let c = cfg(vec![rule("contains", "world", "redact", true)]);
        assert_eq!(masked(&c, "hello world!"), "hello ***!");
    }

    #[test]
    fn disabled_config_returns_title_unchanged() {
        let mut c = cfg(vec![rule("contains", "secret", "hide", true)]);
        c.enabled = false;
        assert_eq!(masked(&c, "my Secret chat"), "my Secret chat");
        // 关闭时 None 仍为 None、空串仍为空串
        assert_eq!(mask_title(&c, None), None);
        assert_eq!(mask_title(&c, Some("")), Some(String::new()));
    }

    #[test]
    fn none_and_empty_title_stay_as_is_even_when_enabled() {
        let c = cfg(vec![rule("contains", "secret", "hide", true)]);
        assert_eq!(mask_title(&c, None), None);
        assert_eq!(mask_title(&c, Some("")), Some(String::new()));
        // 无规则 / 无命中：原样
        assert_eq!(masked(&c, "普通窗口"), "普通窗口");
        assert_eq!(masked(&TitleMaskConfig { enabled: true, rules: vec![] }, "普通窗口"), "普通窗口");
    }

    #[test]
    fn hide_supports_all_match_types_case_insensitive_and_chinese() {
        // contains：大小写混合 + 英文
        let c = cfg(vec![rule("contains", "SECRET", "hide", true)]);
        assert_eq!(masked(&c, "My secret chat"), MASK_PLACEHOLDER);
        // equals：中文整串相等
        let c = cfg(vec![rule("equals", "登录 - 微信", "hide", true)]);
        assert_eq!(masked(&c, "登录 - 微信"), MASK_PLACEHOLDER);
        assert_eq!(masked(&c, "登录 - 微信（2）"), "登录 - 微信（2）");
        // prefix：忽略大小写
        let c = cfg(vec![rule("prefix", "Confidential", "hide", true)]);
        assert_eq!(masked(&c, "confidential report.pdf"), MASK_PLACEHOLDER);
        assert_eq!(masked(&c, "report confidential"), "report confidential");
        // suffix：忽略大小写
        let c = cfg(vec![rule("suffix", ".pdf", "hide", true)]);
        assert_eq!(masked(&c, "合同.PDF"), MASK_PLACEHOLDER);
        // regex：大小写不敏感 + 中文
        let c = cfg(vec![rule("regex", "密码|token", "hide", true)]);
        assert_eq!(masked(&c, "修改密码 - 设置"), MASK_PLACEHOLDER);
        assert_eq!(masked(&c, "输入 TOKEN"), MASK_PLACEHOLDER);
        assert_eq!(masked(&c, "普通窗口"), "普通窗口");
    }

    #[test]
    fn redact_replaces_only_matched_fragments() {
        let c = cfg(vec![rule("contains", "secret", "redact", true)]);
        assert_eq!(masked(&c, "chat with Secret agent"), "chat with *** agent");
        assert_eq!(masked(&c, "secret and SECRET"), "*** and ***");
        let c = cfg(vec![rule("equals", "private", "redact", true)]);
        assert_eq!(masked(&c, "PRIVATE"), REDACT_TOKEN);
        let c = cfg(vec![rule("prefix", "Token:", "redact", true)]);
        assert_eq!(masked(&c, "token: abc123"), "*** abc123");
        let c = cfg(vec![rule("suffix", ".pdf", "redact", true)]);
        assert_eq!(masked(&c, "report.PDF"), "report***");
        let c = cfg(vec![rule("regex", r"\d{6,}", "redact", true)]);
        assert_eq!(masked(&c, "尾号 123456 ok"), "尾号 *** ok");
    }

    #[test]
    fn first_matching_rule_wins_and_disabled_rule_is_skipped() {
        // 第一条命中即生效：先 redact 后 hide → 取 redact
        let c = cfg(vec![
            rule("contains", "secret", "redact", true),
            rule("contains", "secret", "hide", true),
        ]);
        assert_eq!(masked(&c, "my secret note"), "my *** note");
        // 顺序反过来 → 取 hide
        let c = cfg(vec![
            rule("contains", "secret", "hide", true),
            rule("contains", "secret", "redact", true),
        ]);
        assert_eq!(masked(&c, "my secret note"), MASK_PLACEHOLDER);
        // 停用的规则不参与，落到下一条启用规则
        let c = cfg(vec![
            rule("contains", "secret", "hide", false),
            rule("contains", "chat", "hide", true),
        ]);
        assert_eq!(masked(&c, "secret chat"), MASK_PLACEHOLDER);
        // 只有停用规则 → 原文返回
        let c = cfg(vec![rule("contains", "secret", "hide", false)]);
        assert_eq!(masked(&c, "secret chat"), "secret chat");
    }

    #[test]
    fn invalid_regex_never_matches_and_never_panics() {
        let c = cfg(vec![
            rule("regex", "[invalid(", "hide", true),
            rule("contains", "bank", "hide", true),
        ]);
        // 非法 regex 视为不命中，继续评估后续规则
        assert_eq!(masked(&c, "my bank account"), MASK_PLACEHOLDER);
        assert_eq!(masked(&c, "ordinary title"), "ordinary title");
    }

    #[test]
    fn masking_is_idempotent() {
        // hide：占位符再处理仍为占位符
        let c = cfg(vec![rule("contains", "secret", "hide", true)]);
        let once = masked(&c, "my secret");
        assert_eq!(once, MASK_PLACEHOLDER);
        assert_eq!(masked(&c, &once), MASK_PLACEHOLDER);
        // redact：已替换为 *** 后再处理不再变化
        let c = cfg(vec![rule("contains", "secret", "redact", true)]);
        let once = masked(&c, "chat with secret agent");
        assert_eq!(once, "chat with *** agent");
        assert_eq!(masked(&c, &once), once);
    }

    #[test]
    fn empty_pattern_is_skipped_at_runtime() {
        // 即便绕过 validate 传进来空 pattern，contains("") 也不能命中一切
        let c = cfg(vec![rule("contains", "", "hide", true)]);
        assert_eq!(masked(&c, "普通窗口"), "普通窗口");
    }

    #[test]
    fn validate_reports_rule_index_and_rejects_bad_fields() {
        // 合法配置（含 regex）通过
        let ok = cfg(vec![
            rule("contains", "secret", "hide", true),
            rule("regex", "^chat\\s+\\d+", "redact", true),
        ]);
        assert!(validate(&ok).is_ok());
        // 空 / 纯空白 pattern
        let err = validate(&cfg(vec![
            rule("contains", "ok", "hide", true),
            rule("contains", "   ", "hide", true),
        ]))
        .expect_err("空匹配值必须拒绝");
        assert!(err.contains("第 2 条"), "错误应带规则序号: {err}");
        // 非法 match_type
        let err = validate(&cfg(vec![rule("fuzzy", "x", "hide", true)]))
            .expect_err("非法匹配方式必须拒绝");
        assert!(err.contains("匹配方式"));
        // 非法 action
        let err = validate(&cfg(vec![rule("contains", "x", "drop", true)]))
            .expect_err("非法处理方式必须拒绝");
        assert!(err.contains("处理方式"));
        // 非法 regex
        let err = validate(&cfg(vec![rule("regex", "[bad(", "hide", true)]))
            .expect_err("非法正则必须拒绝");
        assert!(err.contains("正则表达式无效"), "错误应说明正则无效: {err}");
    }

    #[test]
    fn mask_bundle_sessions_masks_only_matching_titles() {
        fn sample_bundle() -> ExportBundle {
            let session = |process: &str, title: Option<&str>| ExportSession {
                app_process: process.into(),
                app_platform: "windows".into(),
                start_at: "2026-12-26T09:00:00+08:00".into(),
                end_at: "2026-12-26T09:10:00+08:00".into(),
                duration_seconds: 600,
                date: "2026-12-26".into(),
                window_title: title.map(str::to_string),
                device: "dev-a".into(),
            };
            ExportBundle {
                version: 2,
                exported_at: "2026-12-26T00:00:00+08:00".to_string(),
                devices: std::collections::HashMap::new(),
                apps: Vec::new(),
                sessions: vec![
                    session("Chrome", Some("登录 - 微信")),
                    session("Code", Some("main.rs")),
                    session("Finder", None),
                ],
                key_usage: Vec::new(),
            }
        }
        let mut bundle = sample_bundle();
        let c = cfg(vec![rule("equals", "登录 - 微信", "hide", true)]);
        mask_bundle_sessions(&mut bundle, &c);
        assert_eq!(bundle.sessions[0].window_title.as_deref(), Some(MASK_PLACEHOLDER));
        assert_eq!(bundle.sessions[1].window_title.as_deref(), Some("main.rs"));
        assert_eq!(bundle.sessions[2].window_title, None);
        // 关闭时整体不动
        let mut off = sample_bundle();
        mask_bundle_sessions(&mut off, &TitleMaskConfig::default());
        assert_eq!(off.sessions[0].window_title.as_deref(), Some("登录 - 微信"));
        assert_eq!(off.sessions[1].window_title.as_deref(), Some("main.rs"));
        assert_eq!(off.sessions[2].window_title, None);
    }

    #[test]
    fn config_json_defaults_and_roundtrip() {
        // 旧配置 / 缺字段 → serde 默认（关闭 + 空规则）
        let parsed: TitleMaskConfig = serde_json::from_str("{}").expect("空对象应可解析");
        assert!(!parsed.enabled);
        assert!(parsed.rules.is_empty());
        // 规则缺字段时用 Default 兜底
        let parsed: TitleMaskConfig = serde_json::from_str(r#"{"rules":[{"pattern":"secret"}]}"#)
            .expect("缺字段规则应可解析");
        assert_eq!(parsed.rules[0].match_type, "contains");
        assert_eq!(parsed.rules[0].action, "hide");
        assert!(parsed.rules[0].enabled);
        // 序列化往返一致
        let original = cfg(vec![rule("regex", "密码", "redact", true)]);
        let json = serde_json::to_string(&original).expect("序列化");
        let back: TitleMaskConfig = serde_json::from_str(&json).expect("反序列化");
        assert_eq!(back.enabled, original.enabled);
        assert_eq!(back.rules.len(), 1);
        assert_eq!(back.rules[0].pattern, "密码");
        assert_eq!(back.rules[0].action, "redact");
    }

    #[test]
    fn settings_roundtrip_and_missing_key_defaults_to_disabled() {
        let dir = std::env::temp_dir().join(format!(
            "screentime-title-mask-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let db = AppDb::open(&dir).expect("创建临时库");
        // 缺键 → 默认关闭
        let loaded = TitleMaskConfig::load(&db);
        assert!(!loaded.enabled);
        assert!(loaded.rules.is_empty());
        // 保存 → 重新读取一致
        let saved = cfg(vec![rule("contains", "secret", "hide", true)]);
        saved.save(&db).expect("写入配置");
        let loaded = TitleMaskConfig::load(&db);
        assert!(loaded.enabled);
        assert_eq!(loaded.rules.len(), 1);
        assert_eq!(loaded.rules[0].pattern, "secret");
        assert_eq!(loaded.rules[0].action, "hide");
        // 脏 JSON → 回退默认（关闭），不 panic
        db.set_setting(SETTINGS_KEY, "{not json").expect("写入脏值");
        let loaded = TitleMaskConfig::load(&db);
        assert!(!loaded.enabled);
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
