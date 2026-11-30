# ntop

Node.js / Next.js / Nuxt.js 서버 프로세스를 실시간으로 모니터링하고 관리하는 터미널 TUI 도구입니다.

Rust로 개발되어 빠른 실행과 최소한의 리소스 사용을 보장합니다.

![License](https://img.shields.io/badge/license-MIT-blue.svg)

## 주요 기능

- **실시간 프로세스 모니터링** - 설정 가능한 갱신 주기 (기본 3초)
- **룰 기반 프레임워크 감지** - Next.js, Nuxt.js, NestJS (파일시스템을 읽지 않으므로, 전역 실행된 MCP 서버나 CLI 툴이 무관한 프로젝트로 잘못 분류되지 않음)
- **프로세스 트리 뷰** - 부모-자식 관계를 접기/펼치기로 탐색, 노드 리프와 트리 부모 행을 색상으로 구분
- **분할 패널 TUI** - 프로세스 목록 + 탭형 상세 패널 (Info / Log / Net / Env)
- **즉시 검색 필터** - `/` 키 입력 후 매 키스트로크마다 필터 적용
- **스크롤 가능한 도움말 다이얼로그** - 긴 키 레퍼런스를 팝업 내부에서 스크롤
- **로그 스트리밍** - 감지된 로그 파일의 실시간 tail
- **네트워크 검사** - 프로세스별 리스닝 포트 및 활성 TCP 연결
- **환경변수 조회** - 민감 정보(PASSWORD, TOKEN 등) 자동 마스킹
- **정확한 메트릭** - 실측 CPU 사용률, macOS `phys_footprint` 기반 메모리(Activity Monitor와 일치)
- **다양한 시그널 지원** - SIGTERM, SIGKILL, SIGHUP, SIGINT, SIGUSR1, SIGUSR2
- **그레이스풀 셧다운** - SIGTERM 전송 후 타임아웃 시 SIGKILL 에스컬레이션
- **트리 Kill** - 부모 프로세스 + 모든 자식 프로세스 일괄 종료
- **다중 선택** - 여러 프로세스를 선택하여 일괄 종료
- **CLI 서브커맨드** - `list`, `kill`, `info`, `log` (JSON/CSV 출력 지원)
- **설정 파일** - `~/.config/ntop/config.toml` (TOML 형식)

## 설치

### 소스 빌드 (cargo)

```bash
cargo install --git https://github.com/greeun/ntop
```

### 릴리스 바이너리

[Releases](https://github.com/greeun/ntop/releases) 페이지에서 플랫폼별 바이너리를 다운로드하세요.

## 사용법

### TUI 모드 (기본)

```bash
ntop
```

인터랙티브 대시보드가 실행됩니다:

```
┌─────────────────────────────────────────────────────────────────┐
│ ntop v0.1.3  |  CPU: 12.3%  MEM: 4.2GB  |  Nodes: 7  | [H]elp│
├──────────────────────────┬──────────────────────────────────────┤
│  프로세스 목록            │  [Info] [Log] [Net] [Env]           │
│                          │                                      │
│  ▸ ● Next.js dev :3000  │  PID:       12345                    │
│    ├ next-server         │  Framework: Next.js                  │
│    └ next-router-worker  │  Port:      3000                     │
│  ▸ ● Express    :4000   │  CPU:       3.2%                     │
│    ● Node.js    :8080   │  Memory:    128.0 MB                 │
│                          │  Uptime:    2h 13m 5s                │
├──────────────────────────┴──────────────────────────────────────┤
│ [q] 종료 | [↑↓] 이동 | [Tab] 탭 전환 | [x] Kill | ...        │
└─────────────────────────────────────────────────────────────────┘
```

### 키 바인딩

| 키 | 동작 |
|----|------|
| `↑/↓` 또는 `j/k` | 프로세스 목록 이동 |
| `Enter` | 프로세스 트리 접기/펼치기 |
| `Tab` | 상세 탭 전환 (Info → Log → Net → Env) |
| `Space` | 다중 선택 토글 |
| `/` | 검색/필터 |
| `s` | 정렬 컬럼 변경 |
| `r` | 정렬 방향 반전 |
| `x` | 선택 프로세스 종료 |
| `K` | 프로세스 트리 전체 종료 |
| `S` | 시그널 선택 다이얼로그 |
| `q` / `Esc` | 종료 |

### CLI 모드

```bash
# Node.js 프로세스 목록
ntop list
ntop list --json
ntop list --format csv

# 프로세스 종료
ntop kill <PID>
ntop kill --tree <PID>            # 트리 전체 종료
ntop kill --signal SIGKILL <PID>  # 시그널 지정
ntop kill --all                   # 모든 Node 프로세스 종료
ntop kill --no-confirm <PID>      # 확인 없이 종료

# 상세 정보 조회
ntop info <PID>

# 로그 스트리밍
ntop log <PID>

# 설정 파일 경로 확인
ntop config
```

### 출력 예시: `ntop list`

```
PID      NAME                 FRAMEWORK    PORT       CPU      MEM        UPTIME
--------------------------------------------------------------------------------
12345    node                 Next.js      3000       3.2%     128.0 MB   2h 13m
12390    node                 Express      4000       1.1%     64.0 MB    5h 2m
12401    node                 Node.js      8080       0.3%     32.0 MB    12m
```

## 설정

설정 파일 경로: `~/.config/ntop/config.toml`

```toml
[general]
refresh_interval = 3          # 갱신 주기 (초)
default_signal = "SIGTERM"    # 기본 시그널
graceful_timeout = 10         # 그레이스풀 셧다운 타임아웃 (초)
confirm_before_kill = true    # Kill 전 확인 여부

[display]
show_tree = true              # 프로세스 트리 표시
color_theme = "auto"          # auto | dark | light
mask_env_values = true        # 민감 환경변수 값 마스킹

[filter]
include_bun = false           # bun 런타임 포함
include_tsx = false            # tsx 런타임 포함
include_ts_node = false        # ts-node 런타임 포함
```

## 지원 프레임워크

감지는 **프로세스 로컬 정보만** 사용합니다 — 프로세스명과 커맨드 라인 기반.
`package.json`은 의도적으로 읽지 않으므로, 전역 실행된 프로세스(`npx`로 띄운
MCP 서버, CLI 도구 등)가 무관한 프로젝트의 cwd를 상속받아 잘못 분류되는 일이
없습니다.

| 프레임워크 | 감지 시그널 (하나라도 매치되면 적용) |
|------------|---------------------------------------|
| Next.js | 프로세스명 `next-server`, `next-router-worker`, `next-router-page-worker`; 커맨드에 `node_modules/.bin/next` 포함 |
| Nuxt.js | 프로세스명 `nuxt`, `nuxi`; 커맨드에 `node_modules/.bin/nuxt` 포함 |
| NestJS  | 커맨드에 `node_modules/.bin/nest` 포함 |

새 프레임워크는 `src/process/framework_rules.rs`에 한 줄 추가만으로 지원
가능합니다 — 다른 코드 수정은 불필요. 위에 매치되지 않는 프로세스는 모두
`Generic` Node.js 프로세스로 표시됩니다.

## 시스템 요구사항

- macOS 또는 Linux
- Rust 1.70+ (소스 빌드 시)

## 테스트

```bash
cargo test
```

프레임워크 감지, 프로세스 트리 구성, 시그널 처리, 네트워크 주소 파싱,
로그 스트리밍, CLI 디스패치를 모두 커버합니다.

## 라이선스

MIT
