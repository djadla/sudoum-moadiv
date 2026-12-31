//! 화면이 쓰는 TypeScript 타입을 만들고, 커밋된 파일이 최신인지 확인한다.
//! 화면에 새 타입을 넘기면 `files`에 추가하고 `pnpm types:generate`를 실행한다.

use std::{collections::BTreeMap, fs, path::PathBuf};

use ts_rs::{Config, TS};

use crate::{
    commands::app::AppInfo,
    error::{CommandError, ErrorCode},
};

fn config() -> Config {
    // 금액(i64)은 JSON 숫자로 전달되므로 bigint가 아니라 number로 만든다.
    Config::new().with_large_int("number")
}

fn directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../frontend/src/api/generated")
}

fn file<T: TS + 'static>() -> (String, String) {
    let config = config();
    let content = T::export_to_string(&config).expect("타입을 만들 수 있어야 한다");
    (format!("{}.ts", T::ident(&config)), content)
}

fn files() -> BTreeMap<String, String> {
    BTreeMap::from([
        file::<AppInfo>(),
        file::<CommandError>(),
        file::<ErrorCode>(),
    ])
}

fn committed_files() -> BTreeMap<String, String> {
    fs::read_dir(directory())
        .expect("생성 폴더가 있어야 한다")
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(path).unwrap())
        })
        .collect()
}

#[test]
fn 커밋된_화면_타입이_rust_타입과_같다() {
    assert!(
        committed_files() == files(),
        "화면 타입이 오래됐다. `pnpm types:generate`를 실행한 뒤 변경을 커밋한다."
    );
}

#[test]
fn i64는_number로_만든다() {
    #[derive(TS)]
    #[expect(dead_code, reason = "타입 모양만 확인한다")]
    struct Sample {
        amount_minor: i64,
    }

    assert_eq!(
        Sample::decl(&config()),
        "type Sample = { amount_minor: number, };"
    );
}

#[test]
#[ignore = "파일을 쓴다. pnpm types:generate로만 실행한다"]
fn 화면_타입을_다시_만든다() {
    let directory = directory();
    if directory.exists() {
        fs::remove_dir_all(&directory).unwrap();
    }
    fs::create_dir_all(&directory).unwrap();
    for (name, content) in files() {
        fs::write(directory.join(name), content).unwrap();
    }
}
