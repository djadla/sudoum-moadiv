//! core 오류를 화면에 전달하는 모양 `{code, message}`로 바꾼다.

use moadiv_core::error::CoreError;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    DatabaseOpen,
    DatabaseQuery,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CommandError {
    pub code: ErrorCode,
    pub message: String,
}

impl From<CoreError> for CommandError {
    fn from(error: CoreError) -> Self {
        let code = match &error {
            CoreError::DatabaseOpen(_) => ErrorCode::DatabaseOpen,
            CoreError::DatabaseQuery(_) => ErrorCode::DatabaseQuery,
        };
        // 원인(source)에는 경로 같은 내부 정보가 있을 수 있어 메시지만 넘긴다.
        Self {
            code,
            message: error.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_오류는_코드와_메시지만_화면에_전달한다() {
        let error = CoreError::DatabaseOpen("내부 원인".into());

        let json = serde_json::to_value(CommandError::from(error)).unwrap();

        assert_eq!(
            json,
            serde_json::json!({
                "code": "DATABASE_OPEN",
                "message": "데이터베이스를 열지 못했습니다."
            })
        );
    }
}
