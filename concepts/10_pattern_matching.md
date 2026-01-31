# Pattern Matching

Rust의 `match`와 패턴 매칭 심화.

## match 기본
> 관련 문제: `exercises/12_options/options1.rs`, `exercises/13_error_handling/errors4.rs`

```rust
match value {
    0 => println!("zero"),
    1..=9 => println!("single digit"),
    _ => println!("other"),
}
```

## 튜플 패턴
> 관련 문제: `exercises/18_iterators/iterators3.rs`

여러 값을 동시에 매칭:

```rust
fn divide(a: i64, b: i64) -> Result<i64, DivisionError> {
    match (a, b) {
        (_, 0) => Err(DivisionError::DivideByZero),
        (i64::MIN, -1) => Err(DivisionError::IntegerOverflow),
        _ if a % b != 0 => Err(DivisionError::NotDivisible),
        _ => Ok(a / b),
    }
}
```

## match 가드 (if 조건)
> 관련 문제: `exercises/18_iterators/iterators3.rs`

패턴 뒤에 `if` 조건을 추가:

```rust
match value {
    x if x > 0 => println!("양수"),
    0 => println!("영"),
    _ => println!("음수"),
}
```

### 가드 실패 시 다음 arm으로

```rust
match a.checked_div(b) {
    None if b == 0 => Err(DivisionError::DivideByZero),
    None => Err(DivisionError::IntegerOverflow),  // 나머지 None
    Some(result) if a % b != 0 => Err(DivisionError::NotDivisible),
    Some(result) => Ok(result),                    // 나머지 Some
}
```

가드가 `false`이면 해당 arm을 건너뛰고 **다음 arm을 시도**합니다.

### 순서가 중요한 경우

**같은 패턴** 내에서 가드가 있을 때:

```rust
// ✓ 올바른 순서 - 구체적인 것 먼저
None if b == 0 => ...,   // 특정 None
None => ...,             // 나머지 None

// ✗ 잘못된 순서
None => ...,             // 모든 None이 여기서 매칭!
None if b == 0 => ...,   // 도달 불가 (dead code)
```

**다른 패턴** 간에는 순서 무관:

```rust
// Some과 None은 다른 패턴이므로 순서 바꿔도 동일
Some(result) => Ok(result),
None => Err(error),

// 위와 아래 동일
None => Err(error),
Some(result) => Ok(result),
```

## 와일드카드 패턴
> 관련 문제: `exercises/13_error_handling/errors2.rs`

```rust
match result {
    Ok(value) => Ok(value * 2),
    Err(error) => Err(error),
}

// 와일드카드로 간소화
match result {
    Ok(value) => Ok(value * 2),
    err => err,  // Err 전체를 그대로 반환
}
```

## 중첩 패턴
> 관련 문제: `exercises/12_options/options2.rs`

```rust
// Vec<Option<i8>>에서 pop()하면 Option<Option<i8>>
while let Some(Some(value)) = optional_integers.pop() {
    println!("{}", value);
}
```

## 구조분해 패턴

```rust
// 튜플
let (x, _) = (1, 2);  // y는 필요 없음

// 구조체
let Point { x, y: _ } = point;

// enum
match msg {
    Message::Quit => println!("quit"),
    Message::Move { x, y } => println!("{x}, {y}"),
    Message::Write(text) => println!("{text}"),
}
```

## let-else 패턴
> Rust 1.65+

`let`과 `else`를 결합하여 패턴 매칭 실패 시 조기 반환:

### 기본 사용법

```rust
// Before: match로 길어짐
let name = match parts.first() {
    Some(n) => n,
    None => return Err(Error::NoName),
};

// After: let-else로 간결하게
let Some(name) = parts.first() else {
    return Err(Error::NoName);
};
```

### 다양한 패턴과 함께

```rust
// Option
let Some(value) = optional else {
    return None;
};

// Result
let Ok(data) = result else {
    return Err(MyError::Failed);
};

// 슬라이스 패턴 (정확히 2개일 때만 매칭)
let [name, age] = parts.as_slice() else {
    return Err(ParseError::BadLen);
};
```

### Irrefutable vs Refutable 패턴

`let`은 **항상 성공하는 패턴(irrefutable)**만 허용:

```rust
// ❌ 실패할 수 있는 패턴 - 컴파일 에러
let [a, b] = vec.as_slice();  // 에러: 길이가 2가 아니면?
let Some(x) = option;          // 에러: None이면?

// ✅ let-else 사용
let [a, b] = vec.as_slice() else { return; };
let Some(x) = option else { return; };

// ✅ if let 사용
if let [a, b] = vec.as_slice() { ... }
if let Some(x) = option { ... }

// ✅ match 사용
match vec.as_slice() {
    [a, b] => { ... }
    _ => { ... }
}
```

### else 블록 규칙

`else` 블록은 반드시 **발산(diverge)**해야 함:

```rust
// ✅ return
let Some(x) = opt else {
    return;
};

// ✅ panic!
let Some(x) = opt else {
    panic!("expected Some");
};

// ✅ continue (루프 안에서)
for item in items {
    let Some(x) = item else {
        continue;
    };
}

// ✅ break (루프 안에서)
let Some(x) = opt else {
    break;
};

// ❌ 컴파일 에러 - 발산하지 않음
let Some(x) = opt else {
    println!("no value");  // 에러: else 블록이 끝나면 안 됨
};
```
