//! core가 밖으로 내보내는 오류.

/// 원인을 담는 타입. Diesel 타입이 store 밖으로 드러나지 않게 감싼다.
type Cause = Box<dyn std::error::Error + Send + Sync>;

/// 메시지는 화면에 그대로 보이므로 파일 경로나 원인의 내용을 넣지 않는다.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("데이터베이스를 열지 못했습니다.")]
    DatabaseOpen(#[source] Cause),
    #[error("데이터베이스에서 읽지 못했습니다.")]
    DatabaseQuery(#[source] Cause),
}
