use serde::Serialize;

use crate::error::CommandError;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct AppInfo {
    pub version: String,
}

/// 지금은 실패하지 않지만, 모든 명령은 같은 오류 타입을 돌려준다.
#[tauri::command]
pub fn get_app_info(app: tauri::AppHandle) -> Result<AppInfo, CommandError> {
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
    })
}
