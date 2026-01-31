# Rust Conventions

Rust 커뮤니티의 관용적(idiomatic) 코드 작성법.

## API 네이밍 컨벤션

공식 가이드라인: [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)

### 메서드 접두사

| 접두사 | 의미 | 비용 | 예시 |
|--------|------|------|------|
| `new` | 생성자 | - | `Vec::new()` |
| `as_` | 참조 변환 (비용 없음) | O(1) | `as_str()`, `as_ref()` |
| `to_` | 새 값 생성 (비용 있음) | 복사 | `to_string()`, `to_uppercase()` |
| `into_` | 소유권 이동 변환 | 이동 | `into_inner()`, `into_iter()` |
| `from_` | 다른 타입에서 생성 | 다양 | `String::from()` |
| `is_` | bool 반환 | O(1) | `is_empty()`, `is_some()` |
| `has_` | bool 반환 | O(1) | `has_key()` |
| `get` | Option 반환 getter | O(1) | `get(index)` |

### 이터레이터 메서드

```rust
fn iter(&self) -> Iter<'_, T>         // &T 이터레이터
fn iter_mut(&mut self) -> IterMut<'_, T>  // &mut T 이터레이터
fn into_iter(self) -> IntoIter<T>     // T 이터레이터 (소유권)
```

## Clippy

자동으로 비관용적 코드를 경고하는 린터:

```bash
cargo clippy
```

```rust
// Clippy 경고 예시
if x.is_some() { x.unwrap() }  // 비관용적

if let Some(v) = x { v }       // Clippy 권장
```

## rustfmt

코드 포맷팅 자동화:

```bash
cargo fmt
```

## 이터레이터 선호

```rust
// 비관용적: 명령형 루프
let mut sum = 0;
for i in &v {
    sum += i;
}

// 관용적: 이터레이터 체이닝
let sum: i32 = v.iter().sum();
```

## 패턴 매칭 활용

```rust
// 비관용적
if option.is_some() {
    let val = option.unwrap();
    use_val(val);
}

// 관용적
if let Some(val) = option {
    use_val(val);
}
```

## 에러 처리

```rust
// 비관용적: 중첩 match
match file.read() {
    Ok(data) => match parse(data) {
        Ok(result) => Ok(result),
        Err(e) => Err(e),
    },
    Err(e) => Err(e),
}

// 관용적: ? 연산자
let data = file.read()?;
let result = parse(data)?;
Ok(result)
```

## 소유권 의도 표현

```rust
fn consume(self)       // "이 객체를 소비합니다"
fn borrow(&self)       // "잠깐 빌려봅니다"
fn modify(&mut self)   // "수정하겠습니다"
```

## return vs 표현식 반환

Rust에서 값을 반환하는 두 가지 방법:

### 표현식 반환 (세미콜론 없이)

**함수의 마지막 표현식**이면 자동으로 반환:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b  // ✅ 마지막 표현식 → 반환됨
}

fn example() -> i32 {
    let x = 5;
    x + 1  // ✅ 마지막 표현식 → 반환됨
}
```

### return 키워드 (조기 반환)

함수 **중간에서** 빠져나가려면 `return` 필수:

```rust
fn check(x: i32) -> i32 {
    if x < 0 {
        return 0;  // ✅ 조기 반환
    }
    x * 2  // 마지막 표현식
}
```

### 흔한 실수

```rust
fn wrong(x: i32) -> i32 {
    if x < 0 {
        0  // ❌ if 블록의 값일 뿐, 함수 반환 아님!
    }
    x * 2  // 이 줄이 항상 실행됨
}
```

`if` 블록 안의 `0`은 **if 표현식의 값**이지, 함수의 반환값이 아닙니다.
실행 흐름이 계속되어 `x * 2`가 반환됩니다.

### 규칙 요약

| 상황 | 사용법 |
|------|--------|
| 함수 마지막에서 반환 | 세미콜론 없이 표현식 |
| 함수 중간에서 반환 (조기 반환) | `return` 필수 |
| if 전체가 마지막 표현식 | `return` 없이 가능 |

```rust
// if 전체가 마지막 표현식일 때
fn classify(x: i32) -> &'static str {
    if x > 0 {
        "positive"
    } else if x < 0 {
        "negative"
    } else {
        "zero"
    }  // if 전체가 반환됨
}
```
