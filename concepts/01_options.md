# Options

Rust에서 `Option<T>`는 값이 있거나 없을 수 있는 상황을 표현합니다. `null`/`nil` 대신 사용하여 컴파일 타임에 안전성을 보장합니다.

## Option 기본 구조

```rust
enum Option<T> {
    Some(T),  // 값이 있음
    None,     // 값이 없음
}
```

## unwrap과 expect
> 관련 문제: `exercises/12_options/options1.rs`

`Option`에서 내부 값을 추출하는 방법들:

```rust
let x: Option<i32> = Some(5);

// unwrap: None이면 panic
let value = x.unwrap();

// expect: None이면 메시지와 함께 panic
let value = x.expect("값이 있어야 합니다");

// 안전한 방법: match
let value = match x {
    Some(v) => v,
    None => 0,  // 기본값
};

// unwrap_or: 기본값 제공
let value = x.unwrap_or(0);

// unwrap_or_else: 클로저로 기본값 계산
let value = x.unwrap_or_else(|| compute_default());
```

### 주의사항
- `unwrap()`/`expect()`는 `None`일 때 panic 발생
- 프로덕션 코드에서는 `match`, `if let`, `unwrap_or` 등 안전한 방법 권장
- 테스트에서는 `unwrap()`/`expect()` 사용 OK

## if let 패턴 매칭
> 관련 문제: `exercises/12_options/options2.rs`

`Option`이 `Some`일 때만 코드를 실행:

```rust
let optional_value = Some("rustlings");

// if let: Some일 때만 실행
if let Some(value) = optional_value {
    println!("값: {}", value);
}

// match와 동등
match optional_value {
    Some(value) => println!("값: {}", value),
    None => {},
}
```

## while let 패턴 매칭
> 관련 문제: `exercises/12_options/options2.rs`

반복적으로 `Option`을 처리할 때 사용:

```rust
let mut stack = vec![1, 2, 3];

// pop()은 Option<T> 반환
while let Some(top) = stack.pop() {
    println!("{}", top);
}
// 출력: 3, 2, 1
```

### 중첩 패턴 매칭

`Vec::pop()`은 `Option<T>`를 반환하므로, `Vec<Option<T>>`의 경우 이중 `Option`:

```rust
let mut optional_integers: Vec<Option<i8>> = vec![None, Some(1), Some(2)];

// Some(Some(value))로 두 겹 언래핑
while let Some(Some(integer)) = optional_integers.pop() {
    println!("{}", integer);
}
// 출력: 2, 1 (None에서 루프 종료)
```

## match를 이용한 Option 처리
> 관련 문제: `exercises/12_options/options1.rs`

```rust
fn maybe_ice_cream(hour_of_day: u16) -> Option<u16> {
    match hour_of_day {
        0..=21 => Some(5),   // range pattern
        22..=23 => Some(0),
        _ => None,           // 24 이상은 유효하지 않음
    }
}
```

### Range Pattern
- `0..=21`: 0 이상 21 이하 (inclusive)
- `0..21`: 0 이상 21 미만 (exclusive)
- `1..`: 1 이상 (unbounded)

## Option 메서드 요약

| 메서드 | 설명 | None일 때 |
|--------|------|----------|
| `unwrap()` | 값 추출 | panic |
| `expect(msg)` | 값 추출 + 메시지 | panic with msg |
| `unwrap_or(default)` | 값 또는 기본값 | default 반환 |
| `unwrap_or_else(f)` | 값 또는 클로저 결과 | f() 실행 |
| `is_some()` | Some인지 확인 | false |
| `is_none()` | None인지 확인 | true |
| `map(f)` | 값 변환 | None |
| `and_then(f)` | 체이닝 | None |
