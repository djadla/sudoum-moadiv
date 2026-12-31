# sudoum-moadiv

배당을 내 PC에서만 관리하는 데스크톱 앱이다. Wealthfolio 배당 애드온을 대체하려고 만든다. Tauri v2와 Rust, React와 TypeScript를 쓴다.

**아직 배당 기능이 없다.** 지금은 앱 이름과 버전만 보이는 빈 창이 뜬다. 작업 규칙은 [AGENTS.md](AGENTS.md), 설계 문서는 [docs/](docs/README.md)에 있다.

## 필요한 도구

| 도구 | 버전 | 고정한 파일 |
| --- | --- | --- |
| Node.js | 26.15.1 | `.nvmrc` |
| pnpm | 12.30.1 | `package.json`의 `packageManager` |
| Rust | 1.99.1 (rustfmt, clippy 포함) | `rust-toolchain.toml` |

macOS에서는 Xcode Command Line Tools도 필요하다. 지금까지 macOS(Apple Silicon)에서만 실행해 봤다.

## 실행과 검사

저장소 루트에서 실행한다. 처음 한 번은 `pnpm install`로 화면 의존성을 설치한다. Rust 의존성은 처음 빌드할 때 받는다.

| 명령 | 하는 일 |
| --- | --- |
| `pnpm dev` | 앱을 개발 모드로 실행한다 |
| `pnpm check` | 아래 두 검사를 모두 실행한다 |
| `pnpm check:web` | 화면 타입 검사, oxlint, 형식 검사, 테스트, 빌드 |
| `pnpm check:rust` | `cargo fmt` 검사, clippy(경고도 실패), 테스트 |
| `pnpm test` | 화면과 Rust 테스트만 실행한다 |
| `pnpm format` | 화면 코드와 JSON 형식을 맞춘다. Rust는 `cargo fmt --all` |
| `pnpm types:generate` | Rust 타입에서 화면 타입을 다시 만든다 |
| `pnpm types:check` | 커밋된 화면 타입이 최신인지 확인한다. `cargo test`에도 들어 있다 |

## 폴더 구조

```text
apps/frontend/   React 화면
  src/api/       Rust 명령 호출. generated/는 자동으로 만든 타입
apps/tauri/      앱 창과 화면이 부르는 명령
  capabilities/  화면에 허용한 명령
crates/core/     배당 규칙과 저장소 (패키지 이름 moadiv-core)
docs/            설계 문서
```

의존은 `apps/frontend` → `apps/tauri` → `crates/core` 한 방향이다. core는 Tauri와 화면을 모른다. 이유는 [ADR-002](docs/adr/ADR-002-folder-structure-and-core-boundary.md)에 있다.

## 커밋 전 검사 켜기

새로 clone할 때마다 저장소 안에서 한 번 실행한다. 이 저장소에만 적용된다.

```sh
git config --local core.hooksPath .githooks
```

확인했을 때 `.githooks`가 나오면 켜진 것이다.

```sh
git config --local core.hooksPath
```

스테이징한 변경에서 아래를 찾으면 커밋을 막고 파일과 줄 번호만 보여 준다. 찾은 값은 출력하지 않는다.

- `.env` 계열 파일(`.env.example`은 허용), 개인키, API 키 모양
- 하이픈으로 나뉜 10~14자리 숫자(계좌번호 모양). `0000`으로 시작하는 가상 값은 허용한다
- DB 파일, 카카오톡 내보내기 이름의 파일, `local/` 아래 파일

모양으로만 찾으므로 하이픈이 없거나 10자리보다 짧은 계좌번호, 압축 파일이나 엑셀 파일 안의 값은 잡지 못한다. 전화번호처럼 모양이 비슷한 값은 막힐 수 있다. 검사를 통과해도 커밋할 내용은 직접 확인한다.

## 라이선스

Copyright (C) 2026 djadla

코드 전체에 GNU Affero General Public License v3.0(`AGPL-3.0-only`)을 적용한다. 전문은 [LICENSE](LICENSE)에 있다.
