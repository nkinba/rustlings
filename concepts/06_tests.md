# Tests

Rust의 내장 테스트 프레임워크 사용법입니다.

## 기본 테스트 구조
> 관련 문제: `exercises/17_tests/tests1.rs`

```rust
fn is_even(n: i64) -> bool {
    n % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;  // 부모 모듈에서 가져오기

    #[test]
    fn test_is_even() {
        assert!(is_even(4));
        assert!(!is_even(5));
    }
}
```

### 모듈 구조

`mod tests`는 **별도의 자식 모듈**입니다:

```
파일 (루트 모듈)
├── is_even()
├── main()
└── mod tests (자식 모듈)
    └── test_is_even()
```

부모 모듈 항목에 접근하려면 `use super::*` 필요.

## assert 매크로들

```rust
// assert!: bool 표현식 검증
assert!(condition);
assert!(condition, "실패 메시지");
assert!(condition, "값: {}", value);

// assert_eq!: 같음 검증
assert_eq!(actual, expected);
assert_eq!(actual, expected, "메시지");

// assert_ne!: 다름 검증
assert_ne!(actual, unexpected);
```

### 주의: assert! 사용법

```rust
// ✗ 잘못된 사용
assert!("{}", is_even(5), "{}", false);  // 첫 인자가 문자열!

// ✓ 올바른 사용
assert!(is_even(4));        // bool 표현식
assert!(!is_even(5));       // ! 로 반전
assert!(is_even(4), "4는 짝수여야 함");  // 메시지 추가
```

## panic 테스트
> 관련 문제: `exercises/17_tests/tests3.rs`

`#[should_panic]`으로 panic이 발생해야 통과하는 테스트 작성:

```rust
#[test]
#[should_panic]
fn test_negative_width() {
    Rectangle::new(-10, 10);  // panic 발생 → 테스트 통과
}
```

| 상황 | 테스트 결과 |
|------|------------|
| panic 발생 | 통과 |
| panic 안 발생 | 실패 |

### 특정 panic 메시지 확인

```rust
#[test]
#[should_panic(expected = "must be positive")]
fn test_panic_message() {
    Rectangle::new(-10, 10);
    // panic 메시지에 "must be positive" 포함되어야 통과
}
```

## Result를 반환하는 테스트

```rust
#[test]
fn test_with_result() -> Result<(), String> {
    if 2 + 2 == 4 {
        Ok(())
    } else {
        Err(String::from("수학이 고장남"))
    }
}
```

`?` 연산자 사용 가능:

```rust
#[test]
fn test_parsing() -> Result<(), ParseIntError> {
    let n: i32 = "42".parse()?;
    assert_eq!(n, 42);
    Ok(())
}
```

## 테스트 실행

```bash
# 모든 테스트 실행
cargo test

# 특정 바이너리 테스트
cargo test --bin tests1

# 특정 테스트 함수만
cargo test test_name

# 이름에 "parse" 포함된 테스트
cargo test parse

# 출력 표시
cargo test -- --nocapture

# 병렬 실행 비활성화
cargo test -- --test-threads=1
```

## 테스트 속성들

```rust
#[test]
fn normal_test() { }

#[test]
#[ignore]  // 기본적으로 스킵
fn slow_test() { }

#[test]
#[should_panic]
fn panic_test() { }

#[test]
#[should_panic(expected = "메시지")]
fn panic_with_message() { }
```

무시된 테스트 실행:

```bash
cargo test -- --ignored        # 무시된 것만
cargo test -- --include-ignored  # 모두 실행
```

## 테스트 조직화

```rust
// 단위 테스트: 같은 파일에
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_function_test() { }
}

// 통합 테스트: tests/ 디렉토리에
// tests/integration_test.rs
use my_crate;

#[test]
fn external_test() {
    assert!(my_crate::public_function());
}
```

```
my_project/
├── src/
│   └── lib.rs
└── tests/
    └── integration_test.rs  # 통합 테스트
```
