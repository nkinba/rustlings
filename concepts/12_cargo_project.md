# Cargo & Project Structure

Rust의 빌드 시스템 및 패키지 매니저인 Cargo 사용법.

## 기본 프로젝트 구조

```
my_project/
├── Cargo.toml        # 패키지 설정
├── src/
│   ├── main.rs       # 기본 바이너리 (cargo run)
│   └── lib.rs        # 라이브러리
└── tests/
    └── integration.rs  # 통합 테스트
```

## 여러 바이너리

### 방법 1: src/bin/ 디렉토리 (관례)

```
src/
├── main.rs           # cargo run
└── bin/
    ├── server.rs     # cargo run --bin server
    └── client.rs     # cargo run --bin client
```

`src/bin/` 안의 파일은 자동으로 바이너리로 인식됩니다.

### 방법 2: Cargo.toml에 명시 (아무 경로 가능)

```toml
[[bin]]
name = "arc1"
path = "exercises/19_smart_pointers/arc1.rs"
```

이 rustlings 프로젝트가 이 방식을 사용합니다.

## 실행 명령어

```bash
# 기본 바이너리 (src/main.rs)
cargo run

# 특정 바이너리
cargo run --bin arc1

# 테스트
cargo test --bin arc1

# 모든 테스트
cargo test
```

### --package는 언제 필요?

**워크스페이스** (여러 패키지가 있는 프로젝트)에서만:

```
my_workspace/
├── Cargo.toml         # [workspace] 정의
├── crate_a/
│   └── Cargo.toml     # [package] name = "crate_a"
└── crate_b/
    └── Cargo.toml     # [package] name = "crate_b"

# 워크스페이스에서 특정 패키지 실행
cargo run --package crate_a --bin something
```

단일 패키지에서는 `--package` 불필요.

## 단일 패키지 vs 워크스페이스

| 구분 | 단일 패키지 | 워크스페이스 |
|------|-----------|-------------|
| `Cargo.toml` | `[package]` 하나 | `[workspace]` + 여러 `[package]` |
| `--package` | 불필요 | 필요할 수 있음 |
| 용도 | 일반 프로젝트 | 대규모 프로젝트 |

### 이 rustlings 프로젝트

```toml
[package]
name = "exercises"   # 패키지 1개

bin = [
  { name = "arc1", path = "exercises/19_smart_pointers/arc1.rs" },
  { name = "arc1_sol", path = "solutions/19_smart_pointers/arc1.rs" },
  ...
]
# 단일 패키지, 바이너리 190개
```

`exercises/`와 `solutions/`는 별도 패키지가 아니라, 같은 패키지 안의 바이너리 목록입니다.
