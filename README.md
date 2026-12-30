# sudoum-moadiv

배당을 내 PC에서만 관리하는 데스크톱 앱이다. Wealthfolio 배당 애드온을 대체하려고 만든다. Tauri v2와 Rust, React와 TypeScript를 쓴다.

**아직 실행할 앱이 없다.** 지금은 작업 규칙과 기본 설정만 있다. 작업 규칙은 [AGENTS.md](AGENTS.md)에 있다.

## 필요한 도구

| 도구 | 버전 | 고정한 파일 |
| --- | --- | --- |
| Node.js | 26.15.1 | `.nvmrc` |
| Rust | 1.99.1 (rustfmt, clippy 포함) | `rust-toolchain.toml` |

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
