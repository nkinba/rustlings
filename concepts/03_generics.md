# Generics

제네릭은 타입을 파라미터화하여 코드 재사용성을 높입니다.

## 제네릭 타입 추론과 터보피쉬
> 관련 문제: `exercises/14_generics/generics1.rs`, `exercises/13_error_handling/errors2.rs`

컴파일러가 타입을 추론할 수 없을 때 명시해야 합니다:

```rust
// 터보피쉬 문법 ::<T>
let qty = "42".parse::<i32>()?;

// 변수 타입 명시
let qty: i32 = "42".parse()?;

// 둘 다 동일하게 작동
```

### 왜 "터보피쉬"인가?
`::<>` 모양이 물고기처럼 생겨서 붙은 별명입니다.

### collect()와 터보피쉬

`collect()`는 여러 타입으로 수집 가능하므로 종종 타입 명시 필요:

```rust
let chars = "hello".chars();

// 반환 타입에서 추론 가능
fn get_string() -> String {
    "hello".chars().collect()  // String으로 추론
}

// 변수에 담을 때는 명시 필요
let s: String = chars.collect();
let v: Vec<char> = chars.collect();

// 또는 터보피쉬
let s = chars.collect::<String>();
```

## 제네릭 함수

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

## 제네릭 구조체
> 관련 문제: `exercises/14_generics/generics2.rs`

```rust
struct Wrapper<T> {
    value: T,
}

impl<T> Wrapper<T> {
    fn new(value: T) -> Self {
        Wrapper { value }
    }
}
```

## 타입별 특화 구현
> 관련 문제: `exercises/14_generics/generics2.rs`

제네릭 구조체에 특정 타입만을 위한 메서드 추가:

```rust
struct Wrapper<T> {
    value: T,
}

// 모든 T에 대한 구현
impl<T> Wrapper<T> {
    fn new(value: T) -> Self {
        Wrapper { value }
    }
}

// u32에만 적용
impl Wrapper<u32> {
    fn is_even(&self) -> bool {
        self.value % 2 == 0
    }
}

// String에만 적용
impl Wrapper<String> {
    fn is_empty(&self) -> bool {
        self.value.is_empty()
    }
}
```

```rust
let num = Wrapper::new(42u32);
num.is_even();  // ✓ u32라서 사용 가능

let text = Wrapper::new(String::from("hello"));
text.is_empty();  // ✓ String이라서 사용 가능
text.is_even();   // ✗ 컴파일 에러! String에는 is_even 없음
```

## 트레이트 바운드

특정 트레이트를 구현한 타입으로 제한:

```rust
use std::fmt::Display;

// Display를 구현한 타입만 허용
impl<T: Display> Wrapper<T> {
    fn print(&self) {
        println!("{}", self.value);
    }
}

// where 절 사용 (복잡한 바운드에 유용)
impl<T> Wrapper<T>
where
    T: Display + Clone,
{
    fn print_twice(&self) {
        println!("{} {}", self.value, self.value.clone());
    }
}
```

## 제네릭 Vec 타입 선택
> 관련 문제: `exercises/14_generics/generics1.rs`

```rust
let n1: u8 = 42;   // 0 ~ 255
let n2: i8 = -1;   // -128 ~ 127

// i8은 u8 전체 범위를 담을 수 없음
let mut numbers: Vec<i8> = Vec::new();
numbers.push(n1.into());  // ✗ u8 → i8 변환 불가

// i16 이상 사용
let mut numbers: Vec<i16> = Vec::new();
numbers.push(n1.into());  // ✓ u8 → i16 OK
numbers.push(n2.into());  // ✓ i8 → i16 OK
```

| 타입 | 범위 | u8 수용 | i8 수용 |
|------|------|---------|---------|
| `i8` | -128 ~ 127 | ✗ | ✓ |
| `i16` | -32,768 ~ 32,767 | ✓ | ✓ |
| `i32` | 약 ±21억 | ✓ | ✓ |
