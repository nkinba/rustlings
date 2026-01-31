# Claude Code Guidelines for Rustlings Study

## Project Structure

```
rustlings/
├── exercises/          # Rustlings 연습문제
├── concepts/           # 학습 개념 문서
│   ├── 01_options.md
│   ├── 02_error_handling.md
│   ├── 03_generics.md
│   ├── 04_traits.md
│   ├── 05_lifetimes.md
│   ├── 06_tests.md
│   ├── 07_iterators.md
│   ├── 08_types_and_memory.md
│   ├── 09_smart_pointers.md
│   ├── 10_pattern_matching.md
│   ├── 11_rust_conventions.md
│   ├── 12_cargo_project.md
│   ├── 13_numeric_methods.md
│   ├── 14_threads.md
│   ├── 15_macros.md
│   ├── 16_type_conversions.md
│   └── 17_hashmap_entry.md
└── CLAUDE.md           # 이 파일
```

## Documentation Guidelines

### When to Update Documentation

새로운 개념을 배우거나 질문에 답변할 때마다 `concepts/` 문서를 업데이트합니다:

1. **새로운 토픽**: 기존 문서에 섹션 추가 또는 새 문서 생성
2. **기존 토픽 보충**: 해당 문서에 내용 추가
3. **연관 문제 표시**: 어떤 rustlings 문제에서 다룬 개념인지 명시

### Document Format

각 문서는 다음 구조를 따릅니다:

```markdown
# Topic Title

## 개념명
> 관련 문제: `exercises/XX_topic/filename.rs`

설명...

### 코드 예시
\`\`\`rust
// 코드
\`\`\`

### 주의사항 / 팁
- 포인트 1
- 포인트 2
```

### Naming Convention

- 파일명: `NN_topic_name.md` (숫자 접두사로 순서 유지)
- 새 토픽 추가 시 다음 번호 사용
- 토픽명은 소문자, 언더스코어로 연결

## Code Style in Documentation

- 한국어로 설명 작성
- 코드 주석은 한국어 또는 영어 (일관성 유지)
- 비교 표는 마크다운 테이블 사용
- 중요 개념은 **굵게** 표시

## Topics Covered

현재 다룬 토픽 목록 (학습 진행에 따라 업데이트):

- [x] Options (`if let`, `while let`, `unwrap`, `expect`)
- [x] Error Handling (`Result`, `?`, `map_err`, `From`, `Box<dyn Error>`)
- [x] Generics (터보피쉬, 타입 특화 구현)
- [x] Traits (기본 구현, `Display`, `Debug`, `Deref`, `PartialEq`)
- [x] Lifetimes (`'a`, `'static`, 구조체 수명)
- [x] Tests (`assert!`, `assert_eq!`, `#[should_panic]`)
- [x] Iterators (`iter`, `iter_mut`, `into_iter`, `map`, `collect`)
- [x] Types & Memory (소유권, `String`/`&str`, `Vec`/슬라이스, fat pointer, 함수 전달, `+` 연산자, `PartialEq`)
- [x] Smart Pointers (`Box`, `Rc`, `Arc`, `Cow`, `move` 클로저)
- [x] Pattern Matching (match guard, 튜플 패턴, 와일드카드, 구조분해)
- [x] Rust Conventions (API 네이밍, Clippy, rustfmt, 관용적 패턴)
- [x] Cargo & Project (프로젝트 구조, `--bin`, 워크스페이스)
- [x] Numeric Methods (`checked_`, `saturating_`, `wrapping_`, `overflowing_`, 타입 변환)
- [x] Threads (`thread::spawn`, `JoinHandle`, `Arc<Mutex<T>>`, `mpsc` 채널, DST)
- [x] Macros (`#[macro_use]`, `#[macro_export]`, 매크로 가시성, 컴파일 순서)
- [x] Type Conversions (`From`, `TryFrom`, `FromStr`, `AsRef`, `AsMut`, 슬라이스 패턴 매칭)
- [x] HashMap Entry API (`entry`, `or_insert`, `or_insert_with`, `or_default`, lazy evaluation)
- [x] Closures (`Fn`, `FnMut`, `FnOnce`, 클로저 문법, 환경 캡처, 제로 코스트 추상화)

## Commands

```bash
# 특정 문제 테스트
cargo test --bin <exercise_name>

# 특정 문제 실행
cargo run --bin <exercise_name>

# Clippy 린트 검사
cargo clippy

# 코드 포맷팅
cargo fmt
```
