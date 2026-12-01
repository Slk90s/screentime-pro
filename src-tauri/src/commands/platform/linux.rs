//! Linux 实现：reveal 退化为「打开所在目录」（无跨 DE 的选中文件标准）；
//! 权限三件套给安全兜底（TCC 是 macOS 概念）；WebView2 是 Windows 概念，给兜底。
//!
//! 修改历史：
//!   - 2026-09-24 @v0.9.7: 重构 - 收口 Linux 文件打开、权限兜底与 WebView2 兼容实现。

use super::{OsOpenBackend, PermissionBackend, Webview2Backend};

use crate::commands::Webview2Status;
use crate::db::PermissionStatus;

pub(crate) struct Backend;

impl OsOpenBackend for Backend {
    fn reveal(path: &str) -> Result<(), String> {
        let dir = std::path::Path::new(path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        crate::proc::hidden("xdg-open")
            .arg(dir)
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn open_url(url: &str) -> Result<(), String> {
        crate::proc::hidden("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("打开 URL 失败：{}", e))?;
        Ok(())
    }
}

impl PermissionBackend for Backend {
    fn check_permissions() -> PermissionStatus {
        PermissionStatus {
            accessibility: true,
            screen_capture: true,
            // X11 没有 TCC 这一层授权，输入监听恒「不适用」；前端只在 macOS 渲染该行。
            input_monitoring: false,
        }
    }

    fn open_privacy_settings(_pane: Option<String>) {}

    fn reset_permission(_pane: Option<String>) -> Result<String, String> {
        Err("仅 macOS 需要 TCC 授权（屏幕录制 / 辅助功能）".to_string())
    }
}

impl Webview2Backend for Backend {
    fn check(_app: &tauri::AppHandle) -> Webview2Status {
        Webview2Status {
            os: std::env::consts::OS.to_string(),
            available: true,
            version: "n/a".to_string(),
            hint: String::new(),
        }
    }

    fn read_version() -> Option<String> {
        None
    }

    fn open_download() -> Result<(), String> {
        // Linux 不需要 WebView2，保持接口一致
        Ok(())
    }
}
