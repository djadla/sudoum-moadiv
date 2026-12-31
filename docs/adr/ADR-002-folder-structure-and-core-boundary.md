# ADR-002. 폴더를 셋으로 나누고 core를 독립시킨다

- 상태: 확정
- 결정일: 2026-12-31
- 결정자: djadla

## 맥락

배당 계산과 가져오기는 틀리면 안 되므로 창을 띄우지 않고 테스트할 수 있어야 한다. 화면이나 Tauri가 바뀌어도 이 규칙은 그대로여야 한다.

## 결정

| 폴더 | 역할 | 알아도 되는 것 |
| --- | --- | --- |
| `apps/frontend` | React 화면 | `apps/tauri`의 명령 이름과 생성된 타입 |
| `apps/tauri` | 창, 화면이 부르는 명령, 오류 변환 | `moadiv-core` |
| `crates/core` | 배당 규칙, 가져오기, 저장 | 없음 |

- core는 Tauri와 화면을 모른다. `moadiv-core`의 의존성에 `tauri`를 넣지 않으므로 core에서 `tauri`를 쓰면 컴파일되지 않는다.
- SQLite와 Diesel은 core의 `store`에서만 쓴다. Diesel 타입을 `store` 밖으로 내보내지 않는다.
- 화면에 넘기는 타입은 `apps/tauri`에 둔다. ts-rs로 TypeScript 타입을 만들어 커밋한다.
- `apps/desktop`이나 `apps/server` 폴더는 두지 않는다.

기능이 생기면 아래 자리에 만든다. 빈 폴더와 빈 모듈을 미리 만들지 않는다.

- 화면: `src/features`(기능별 화면), `src/components`(함께 쓰는 부품)
- Tauri: `src/state.rs`(명령이 함께 쓰는 DB 연결 등)
- core: `dividend`, `import`, `account.rs`, `money.rs`, `migrations/`

`import`는 Rust 예약어가 아니어서 모듈 이름으로 쓸 수 있다.

## 버린 대안

- **한 크레이트에 모두 넣기**: 파일은 줄지만 경계를 컴파일러가 막아 주지 못한다.
- **core를 배당, 가져오기, 저장 크레이트로 더 나누기**: 지금 규모에는 설정만 늘어난다. 빌드가 느려지거나 따로 쓸 일이 생기면 다시 본다.
- **저장소를 별도 크레이트로 빼고 core에는 인터페이스만 두기**: DB를 바꿀 계획이 없어 간접 단계만 늘어난다.

## 결과

- 배당 규칙을 창 없이 `cargo test`로 확인할 수 있다.
- 값 하나를 화면까지 보내려면 core와 명령, 화면을 모두 고쳐야 한다.
- `store` 안에서만 Diesel을 쓰는 규칙은 컴파일러가 막지 못하므로 리뷰에서 확인한다.
