# Traits

트레이트는 타입이 구현해야 하는 동작을 정의합니다. 다른 언어의 인터페이스와 유사합니다.

## 트레이트 정의와 구현
> 관련 문제: `exercises/15_traits/traits1.rs`

```rust
trait AppendBar {
    fn append_bar(self) -> Self;
}

impl AppendBar for String {
    fn append_bar(self) -> Self {
        self + "Bar"
    }
}

// 사용
let s = String::from("Foo").append_bar();  // "FooBar"
```

## self, &self, &mut self
> 관련 문제: `exercises/15_traits/traits2.rs`

```rust
trait Example {
    fn consume(self);        // 소유권 이동
    fn borrow(&self);        // 불변 참조
    fn borrow_mut(&mut self); // 가변 참조
}
```

| 시그니처 | 의미 | 원본 사용 |
|----------|------|----------|
| `self` | 소유권 이동 | 이후 사용 불가 |
| `&self` | 불변 참조 | 읽기만 가능 |
| `&mut self` | 가변 참조 | 수정 가능, 원본 유지 |

### Vec에 트레이트 구현 예시
> 관련 문제: `exercises/15_traits/traits2.rs`

```rust
impl AppendBar for Vec<String> {
    // mut self: 소유권 가져오고 수정 가능
    fn append_bar(mut self) -> Self {
        self.push(String::from("Bar"));
        self
    }
}
```

**`mut self`**: 소유권을 가져오지만 내부 수정이 필요할 때 사용.
트레이트 정의(`self`)와 구현(`mut self`)의 `mut` 차이는 허용됨 (내부 구현 문제).

## 기본 구현
> 관련 문제: `exercises/15_traits/traits3.rs`

```rust
trait Licensed {
    // 기본 구현 제공
    fn licensing_info(&self) -> String {
        String::from("Default license")
    }
}

struct SomeSoftware;
struct OtherSoftware;

// 빈 블록으로 기본 구현 사용
impl Licensed for SomeSoftware {}
impl Licensed for OtherSoftware {}

// 기본 구현 오버라이드 가능
impl Licensed for SpecialSoftware {
    fn licensing_info(&self) -> String {
        String::from("Special license")
    }
}
```

### default 키워드 주의

`default fn`은 **specialization** 기능으로, 불안정(unstable) 기능입니다:

```rust
// ✗ 일반 Rust에서는 사용 불가
default fn licensing_info(&self) -> String { ... }

// ✓ 기본 구현은 그냥 함수 본문 작성
fn licensing_info(&self) -> String {
    String::from("Default license")
}
```

## 주요 표준 트레이트

### Debug와 Display

```rust
// Debug: 개발자용 출력 ({:?})
#[derive(Debug)]  // 자동 derive 가능
struct Point { x: i32, y: i32 }

// Display: 사용자용 출력 ({})
// 수동 구현 필요 (derive 불가)
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

let p = Point { x: 1, y: 2 };
println!("{:?}", p);  // Debug: "Point { x: 1, y: 2 }"
println!("{}", p);    // Display: "(1, 2)"
```

### PartialEq
> 관련 문제: `exercises/15_traits/traits1.rs`

`String`과 `&str` 비교가 가능한 이유:

```rust
// 표준 라이브러리에 구현되어 있음
impl PartialEq<str> for String {
    fn eq(&self, other: &str) -> bool { ... }
}

// 그래서 이게 작동함
assert_eq!(String::from("hello"), "hello");  // String vs &str
```

### Deref 강제 변환

`&String` → `&str` 자동 변환:

```rust
fn greet(name: &str) {
    println!("Hello, {name}!");
}

let s = String::from("World");
greet(&s);  // &String → &str 자동 변환 (Deref coercion)
```

`Deref` 트레이트 구현:

```rust
impl Deref for String {
    type Target = str;

    fn deref(&self) -> &str { ... }
}
```

### 흔한 Deref 변환

| 원래 타입 | 변환 후 |
|----------|--------|
| `&String` | `&str` |
| `&Vec<T>` | `&[T]` |
| `&Box<T>` | `&T` |

## 트레이트 바운드

```rust
// 함수 파라미터에서
fn print_info<T: Display>(item: T) {
    println!("{}", item);
}

// impl Trait 문법 (간결)
fn print_info(item: impl Display) {
    println!("{}", item);
}

// where 절 (복잡한 경우)
fn complex<T, U>(t: T, u: U)
where
    T: Display + Clone,
    U: Debug,
{
    // ...
}
```

## 트레이트 객체 (dyn Trait)

런타임 다형성:

```rust
// Box<dyn Trait>: 어떤 타입이든 Trait 구현하면 OK
fn get_speaker() -> Box<dyn Speak> {
    if condition {
        Box::new(Dog)
    } else {
        Box::new(Cat)
    }
}
```

| 방식 | 디스패치 | 크기 |
|------|----------|------|
| 제네릭 `T: Trait` | 컴파일 타임 (static) | 알려짐 |
| `dyn Trait` | 런타임 (dynamic) | fat pointer |

## derive로 자동 구현 가능한 트레이트

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Point {
    x: i32,
    y: i32,
}
```

| 트레이트 | 용도 |
|----------|------|
| `Debug` | `{:?}` 출력 |
| `Clone` | `.clone()` 깊은 복사 |
| `Copy` | 암묵적 비트 복사 |
| `PartialEq` | `==` 비교 |
| `Eq` | 완전 동등성 (NaN 제외) |
| `Hash` | 해시맵 키 사용 |
| `Default` | `Default::default()` |

## 클로저 트레이트: Fn, FnMut, FnOnce
> 관련 문제: `exercises/11_hashmaps/hashmaps3.rs`

클로저가 캡처한 변수를 **어떻게 사용하는지**에 따라 구분됩니다.

### 클로저 문법

```rust
|매개변수| 본문

// 예시
|| println!("Hello")           // 매개변수 없음
|x| x + 1                      // 매개변수 1개
|a, b| a + b                   // 매개변수 2개
|x: i32| -> i32 { x + 1 }      // 타입 명시
```

### 세 가지 클로저 트레이트

```rust
// FnOnce: 캡처한 값을 소비 (1번만 호출 가능)
let s = String::from("hello");
let consume = || drop(s);
consume();  // ✅
consume();  // ❌ 다시 호출 불가

// FnMut: 캡처한 값을 변경
let mut count = 0;
let mut increment = || count += 1;
increment();  // ✅
increment();  // ✅ 여러 번 호출 가능

// Fn: 캡처한 값을 읽기만
let x = 10;
let read = || println!("{x}");
read();  // ✅ 여러 번 호출 가능
read();  // ✅
```

| 트레이트 | 캡처 방식 | 호출 횟수 | `self` |
|----------|-----------|-----------|--------|
| `FnOnce` | 소유권 가져감 | **1번만** | `self` |
| `FnMut` | 가변 참조 | 여러 번 | `&mut self` |
| `Fn` | 불변 참조 | 여러 번 | `&self` |

### 계층 구조

```
FnOnce  ←  FnMut  ←  Fn
(가장 넓음)      (가장 좁음)
```

- `Fn`을 구현하면 → `FnMut`, `FnOnce`도 자동 구현
- `FnMut`을 구현하면 → `FnOnce`도 자동 구현

### 표준 라이브러리에서의 사용

```rust
// FnOnce: 1번만 호출
Result::unwrap_or_else<F: FnOnce(E) -> T>(f: F)

// FnMut: 여러 요소에 반복 호출
Iterator::map<F: FnMut(T) -> U>(f: F)
Iterator::filter<F: FnMut(&T) -> bool>(f: F)
```

### 클로저 vs 일반 함수 성능

**대부분의 경우 동일합니다** (제로 코스트 추상화):

```rust
// 컴파일 후 거의 동일한 기계어 생성
vec.iter().map(|x| x + 1)
vec.iter().map(add_one)
```

| 방식 | 디스패치 | 성능 |
|------|----------|------|
| 정적 (`impl Fn`, 제네릭) | 컴파일 타임 | 빠름 (인라인 가능) |
| 동적 (`dyn Fn`) | 런타임 | vtable 오버헤드 |

### 클로저의 특징: 환경 캡처

일반 함수는 외부 변수를 캡처할 수 없지만, 클로저는 가능:

```rust
let multiplier = 3;
let multiply = |x| x * multiplier;  // multiplier 캡처
println!("{}", multiply(5));  // 15
```

### Fn 트레이트 정의 위치

키워드가 아닌 **표준 라이브러리 트레이트**입니다:

```rust
std::ops::Fn
std::ops::FnMut
std::ops::FnOnce
```

Prelude에 포함되어 `use` 없이 사용 가능합니다.
