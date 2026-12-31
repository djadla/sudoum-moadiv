//! SQLite 저장소. Diesel은 이 모듈에서만 쓴다.

use diesel::prelude::*;

use crate::error::CoreError;

pub struct Store {
    connection: SqliteConnection,
}

impl Store {
    /// `location`은 DB 파일 경로다. `:memory:`를 넣으면 메모리에만 만든다.
    pub fn open(location: &str) -> Result<Self, CoreError> {
        let connection = SqliteConnection::establish(location)
            .map_err(|cause| CoreError::DatabaseOpen(Box::new(cause)))?;
        Ok(Self { connection })
    }

    /// DB가 질의에 답하는지 확인한다.
    pub fn check(&mut self) -> Result<(), CoreError> {
        diesel::sql_query("SELECT 1")
            .execute(&mut self.connection)
            .map(|_| ())
            .map_err(|cause| CoreError::DatabaseQuery(Box::new(cause)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 메모리_데이터베이스에_연결해_질의한다() {
        let mut store = Store::open(":memory:").expect("메모리 DB를 열 수 있어야 한다");

        store.check().expect("질의에 답해야 한다");

        let answer = diesel::select(diesel::dsl::sql::<diesel::sql_types::Integer>("1 + 1"))
            .get_result::<i32>(&mut store.connection)
            .expect("값을 읽을 수 있어야 한다");
        assert_eq!(answer, 2);
    }

    #[test]
    fn 열_수_없는_위치면_오류를_돌려주고_메시지에_경로를_넣지_않는다() {
        let location = "/없는-폴더/moadiv-test";

        let error = Store::open(location).err().expect("열리면 안 된다");

        assert!(matches!(error, CoreError::DatabaseOpen(_)));
        assert!(!error.to_string().contains(location));
    }
}
