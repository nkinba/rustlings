# Types and Memory

Rust의 타입 시스템과 메모리 모델 이해.

## String vs &str

| 타입 | 소유권 | 크기 | 메모리 | 수정 |
|------|--------|------|--------|------|
| `String` | 소유 | 가변 | 스택(메타)+힙(데이터) | 가능 |
| `&str` | 빌림 | 고정 | 어딘가의 참조 | 불가 |

```rust
let s1: String = String::from("hello");  // 힙에 데이터 소유
let s2: &str = "hello";                  // 바이너리의 문자열 참조
let s3: &str = &s1;                      // String에서 빌림
```

### 메모리 구조

```
String (24바이트, 스택)
┌─────────────┐
│ ptr ────────┼──▶ "hello" (힙)
│ len: 5      │
│ cap: 5      │
└─────────────┘

&str (16바이트, fat pointer)
┌─────────────┐
│ ptr ────────┼──▶ "hello" (어딘가)
│ len: 5      │
└─────────────┘
```

## Vec<T> vs &[T] (슬라이스)

| 타입 | 소유권 | 크기 | 수정 |
|------|--------|------|------|
| `Vec<T>` | 소유 | 가변 | 가능 |
| `&[T]` | 빌림 | 고정 | 불가 |
| `&mut [T]` | 가변 빌림 | 고정 | 요소 수정 가능 |

```rust
let v: Vec<i32> = vec![1, 2, 3];
let slice: &[i32] = &v;        // Vec에서 슬라이스
let slice: &[i32] = &v[1..3];  // 부분 슬라이스 [2, 3]
```

## &[&str] vs Vec<&str> vs Vec<String>
> 관련 문제: `exercises/18_iterators/iterators2.rs`

| 타입 | 소유권 | 크기 | 힙 할당 | 수정 |
|------|--------|------|---------|------|
| `&[&str]` | 빌림 (전부) | 고정 | ✗ | ✗ |
| `Vec<&str>` | 벡터만 소유 | 가변 | 벡터만 | 벡터만 |
| `Vec<String>` | 전부 소유 | 가변 | 전부 | 전부 |

```rust
// &[&str] - 함수 인자로 가장 유연
fn process(words: &[&str]) { }

// Vec<&str> - 원본이 살아있어야 함
let s = String::from("hello");
let refs: Vec<&str> = vec![&s];
drop(s);  // ✗ 에러! refs가 s를 빌리고 있음

// Vec<String> - 독립적, 원본 불필요
let owned: Vec<String> = vec![String::from("hello")];
```

### C++ 비교

| Rust | C++ |
|------|-----|
| `&[&str]` | `std::span<const char*>` |
| `Vec<&str>` | `std::vector<const char*>` |
| `Vec<String>` | `std::vector<std::string>` |
| `&str` | `std::string_view` |
| `String` | `std::string` |

## Fat Pointer

추가 메타데이터를 포함하는 포인터:

```rust
use std::mem::size_of;

size_of::<&i32>()       // 8  (thin pointer)
size_of::<&str>()       // 16 (fat: ptr + len)
size_of::<&[i32]>()     // 16 (fat: ptr + len)
size_of::<&dyn Clone>() // 16 (fat: ptr + vtable)
```

### DST (Dynamically Sized Type)

`str`, `[T]`는 크기를 컴파일 타임에 알 수 없음:

```rust
let s: str = ???;    // ✗ 크기를 모름
let s: &str = "hi";  // ✓ fat pointer가 길이 정보 포함
```

## Copy vs Clone

| 트레이트 | 동작 | 성능 | 타입 예시 |
|----------|------|------|----------|
| `Copy` | 암묵적 비트 복사 | 빠름 | `i32`, `bool`, `&T` |
| `Clone` | 명시적 깊은 복사 | 느릴 수 있음 | `String`, `Vec<T>` |

```rust
// Copy: 암묵적
let a: i32 = 5;
let b = a;  // 복사됨
println!("{}", a);  // ✓ 여전히 사용 가능

// Clone: 명시적
let s1 = String::from("hello");
let s2 = s1.clone();  // 명시적 복제
println!("{}", s1);   // ✓ clone 했으니 사용 가능

// 소유권 이동 (Copy 아닌 경우)
let s1 = String::from("hello");
let s2 = s1;  // 이동
println!("{}", s1);  // ✗ 에러! s1은 이미 이동됨
```

## mut 가변성

```rust
let x = 5;       // 불변
let mut y = 5;   // 가변

let r1: &i32 = &x;      // 불변 참조
let r2: &mut i32 = &mut y;  // 가변 참조
```

### mut 자동 변환 없음

Rust는 의도적으로 `&T` → `&mut T` 자동 변환을 금지:

```rust
let mut x = 5;
let r: &i32 = &x;       // 불변 참조
let r: &mut i32 = &mut x;  // 명시 필요
```

반대 방향은 가능 (Deref 강제 변환):

```rust
fn takes_ref(n: &i32) {}
let r: &mut i32 = &mut x;
takes_ref(r);  // ✓ &mut i32 → &i32 자동 변환
```

## 소유권 이동 성능

`Vec`, `String` 등의 소유권 이동은 **포인터만 복사** (O(1)):

```rust
struct Vec<T> {
    ptr: *mut T,   // 8바이트
    len: usize,    // 8바이트
    cap: usize,    // 8바이트
}

let v1 = vec![1, 2, 3, ..., 1000000];
let v2 = v1;  // 24바이트만 복사, 힙 데이터는 그대로
```

## Send와 Sync (멀티스레드)

| 트레이트 | 의미 |
|----------|------|
| `Send` | 다른 스레드로 소유권 이동 가능 |
| `Sync` | 여러 스레드에서 참조 공유 가능 |

```rust
// Send + Sync
String, Vec<T>, Arc<T>

// Send만 (Sync 아님)
mpsc::Sender<T>

// 둘 다 아님 (단일 스레드 전용)
Rc<T>, RefCell<T>
```

## 함수에 자료구조 전달
> 관련 문제: `exercises/18_iterators/iterators5.rs`

Rust에서는 **참조 전달이 기본**:

```rust
// 읽기만 (가장 일반적)
fn count(map: &HashMap<String, Progress>) -> usize { ... }

// 수정 필요할 때
fn add_entry(map: &mut HashMap<String, Progress>) { ... }

// 소유권 이동 (함수가 소유해야 할 때)
fn consume(map: HashMap<String, Progress>) { ... }
```

### C++ 비교

| 의도 | Rust | C++ |
|------|------|-----|
| 읽기만 | `&T` | `const T&` |
| 수정 | `&mut T` | `T&` |
| 소유/소비 | `T` | `T` (복사) 또는 `T&&` (이동) |

**핵심 차이**: C++에서 `T`로 넘기면 암묵적 복사, Rust에서 `T`로 넘기면 이동(원본 사용 불가). 복사하려면 `.clone()` 명시 필요.

## 자료구조 평가 체크리스트

| 관점 | 질문 |
|------|------|
| **소유권** | 소유(owned)? 빌림(borrowed)? |
| **수명** | 얼마나 오래 유효? (`'a`, `'static`) |
| **크기** | 컴파일 타임 고정? 런타임 가변? |
| **메모리 위치** | 스택? 힙? 바이너리? |
| **가변성** | 읽기 전용? 수정 가능? |
| **Copy/Clone** | 암묵적 복사? 명시적 복제? |
| **Send/Sync** | 스레드 간 이동/공유 가능? |

## 임시 값(Temporary)과 라이프타임

### 임시 값이란?

표현식 결과로 생성되지만 변수에 바인딩되지 않은 값:

```rust
s.split(',').collect::<Vec<_>>()  // 임시 Vec
"hello".to_string()                // 임시 String
vec![1, 2, 3]                      // 임시 Vec (변수에 안 넣으면)
```

### 임시 값의 라이프타임

임시 값은 **해당 문장(statement)이 끝나면** 즉시 drop됩니다:

```rust
// ❌ 컴파일 에러 - 임시 값의 참조
let slice = s.split(',').collect::<Vec<_>>().as_slice();
//          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ 임시 Vec 생성
//                                             ^^^^^^^^^^^ 그 Vec의 슬라이스 참조
// 문장이 끝나면 Vec이 drop되어 slice는 dangling 참조!
```

### 해결: 변수에 바인딩

```rust
// ✅ Vec을 변수에 저장하면 스코프 끝까지 살아있음
let parts: Vec<&str> = s.split(',').collect();
let slice = parts.as_slice();  // parts가 살아있으므로 OK
```

### 체이닝 시 주의

```rust
// ❌ 중간 결과를 참조로 받으려 하면 문제
let first = s.split(',').collect::<Vec<_>>().first();
// first()가 &T를 반환하는데, Vec이 사라지면 dangling

// ✅ 방법 1: 변수에 저장
let parts: Vec<_> = s.split(',').collect();
let first = parts.first();

// ✅ 방법 2: 소유권을 가져오는 메서드 사용
let first = s.split(',').next();  // next()는 Option<&str> 반환 (원본 str의 참조)
```

### 규칙 요약

| 상황 | 결과 |
|------|------|
| 임시 값 생성 후 바로 소비 | OK |
| 임시 값의 **참조**를 저장 | ❌ dangling |
| 변수에 바인딩 후 참조 | ✅ OK |

```rust
// OK - 임시 값을 바로 소비
let len = "hello".to_string().len();

// ❌ - 임시 값의 참조 저장
let s: &str = &"hello".to_string();

// ✅ - 변수에 저장 후 참조
let owned = "hello".to_string();
let s: &str = &owned;
```

## 함수에서 String vs &str 반환
> 관련 문제: `exercises/quizzes/quiz2.rs`

함수 내에서 **새로 생성한 데이터**는 소유권을 반환해야 합니다.

### 왜 &str을 반환할 수 없나?

```rust
// ❌ 컴파일 에러
fn make_greeting() -> &str {
    let s = String::from("hello");  // 함수 내에서 생성
    &s  // s는 함수 끝에서 drop → dangling reference!
}

// ✅ String으로 소유권 반환
fn make_greeting() -> String {
    String::from("hello")  // 소유권이 호출자에게 이동
}
```

### 연산별 반환 타입

| 연산 | 반환 타입 | 이유 |
|------|----------|------|
| `to_uppercase()` | `String` | 새 문자열 생성 |
| `repeat(n)` | `String` | 새 문자열 생성 |
| `trim()` | `&str` | 원본의 부분 참조 |

```rust
// trim()은 &str 반환하지만...
fn transformer(input: Vec<String>) -> Vec<&str> {
    input.iter().map(|s| s.trim()).collect()
    // ❌ input이 함수 끝에서 drop → 반환된 &str은 dangling!
}

// ✅ String으로 반환
fn transformer(input: Vec<String>) -> Vec<String> {
    input.iter().map(|s| s.trim().to_string()).collect()
}
```

## String + 연산자
> 관련 문제: `exercises/quizzes/quiz2.rs`

### 시그니처

```rust
impl Add<&str> for String {
    type Output = String;

    fn add(self, other: &str) -> String { ... }
    //     ^^^^         ^^^^
    //     소유권 소비    빌림
}
```

| 위치 | 타입 | 소유권 |
|------|------|--------|
| 왼쪽 | `String` | **소비됨** (move) |
| 오른쪽 | `&str` | 빌림 |
| 결과 | `String` | 새로 생성 |

### 예시

```rust
let s1 = String::from("hello");
let s2 = String::from(" world");

// String + &str
let s3 = s1 + &s2;  // s1 소비됨, s2는 빌림
// println!("{}", s1);  // ❌ s1은 이미 moved

// &String → &str 자동 변환 (Deref)
let result = String::from("foo") + &"bar".repeat(3);
//           ^^^^^^^^^^^^^^^^^     ^^^^^^^^^^^^^^^
//           String                &String → &str (Deref)
```

### 왜 왼쪽은 String이어야 하나?

`+` 연산자는 왼쪽 String의 **버퍼를 재사용**합니다:

```rust
// 내부적으로 이렇게 동작
fn add(mut self, other: &str) -> String {
    self.push_str(other);  // 기존 버퍼에 추가
    self
}
```

새 할당 없이 효율적으로 연결하려면 소유권이 필요합니다.

### format! 매크로

양쪽 다 빌려서 새 String을 만듦 (더 유연):

```rust
let s1 = String::from("hello");
let s2 = String::from(" world");

let s3 = format!("{}{}", s1, s2);
// s1, s2 모두 여전히 사용 가능!
```

| 방법 | 왼쪽 소유권 | 오른쪽 | 여러 개 연결 |
|------|------------|--------|-------------|
| `+` | 소비됨 | `&str` | 번거로움 |
| `format!` | 유지 | 아무거나 | 편리함 |

## Vec<String>과 [&str] 비교
> 관련 문제: `exercises/quizzes/quiz2.rs`

`assert_eq!`에서 다른 타입끼리 비교 가능:

```rust
let output: Vec<String> = vec!["HELLO".to_string()];
assert_eq!(output, ["HELLO"]);  // ✅ 컴파일 OK!
//         ^^^^^^   ^^^^^^^^
//         Vec<String>  [&str; 1]
```

### 왜 가능한가?

표준 라이브러리의 `PartialEq` 구현:

```rust
// Vec<T>와 슬라이스 비교
impl<T, U> PartialEq<[U]> for Vec<T>
where T: PartialEq<U> { ... }

// String과 &str 비교
impl PartialEq<str> for String { ... }
impl PartialEq<&str> for String { ... }
```

따라서:
- `Vec<String>` vs `[&str]` 비교 시
- 각 요소를 `String` vs `&str`로 비교
- `String: PartialEq<&str>` 구현되어 있으므로 OK

```rust
let s = String::from("hello");
assert_eq!(s, "hello");  // ✅ String == &str 비교 가능
```

## 함수 호출과 소유권 이동

값으로 전달하면 소유권이 이동됩니다:

```rust
fn consume(v: Vec<i32>) { }  // 값으로 받음
//            ^^^^^^^^
//            소유권 이동

let data = vec![1, 2, 3];
consume(data);
// println!("{:?}", data);  // ❌ data는 이미 moved
```

### 함수 호출 후에도 사용하려면

```rust
// 방법 1: 참조로 전달
fn process(v: &Vec<i32>) { }
process(&data);
println!("{:?}", data);  // ✅ 여전히 유효

// 방법 2: 슬라이스로 전달 (더 유연)
fn process(v: &[i32]) { }
process(&data);

// 방법 3: clone
consume(data.clone());
println!("{:?}", data);  // ✅ 원본 유지
```

### 시그니처별 소유권

| 시그니처 | 소유권 | 호출 후 원본 |
|----------|--------|--------------|
| `fn f(x: T)` | 이동 (move) | ❌ 사용 불가 |
| `fn f(x: &T)` | 빌림 (borrow) | ✅ 사용 가능 |
| `fn f(x: &mut T)` | 가변 빌림 | ✅ 사용 가능 |

## 구조체 필드와 소유권
> 관련 문제: `exercises/07_structs/structs2.rs`

구조체 필드에 접근할 때 **Copy 타입**과 **Move 타입**의 동작이 다릅니다.

### Copy vs Move 필드

```rust
struct Order {
    name: String,      // Move 타입
    year: u32,         // Copy 타입
    count: u32,        // Copy 타입
}

let order_template = Order {
    name: String::from("Bob"),
    year: 2019,
    count: 0
};

let your_order = Order {
    name: String::from("Alice"),  // 새 String 생성
    year: order_template.year,     // Copy됨 (u32)
    count: 1,
};

// order_template 여전히 사용 가능 ✅
// (name 필드를 사용하지 않았으므로)
```

### 부분 이동 (Partial Move)

Move 타입 필드를 사용하면 **부분 이동** 상태가 됩니다:

```rust
let your_order = Order {
    name: order_template.name,  // String move!
    year: order_template.year,
    count: 1,
};

// order_template 전체 사용 불가 ❌
// order_template.name 사용 불가 ❌
// order_template.year도 사용 불가 ❌ (부분 이동 상태)
```

| 상황 | 구조체 상태 |
|------|-------------|
| Copy 필드만 접근 | ✅ 완전히 유효 |
| Move 필드 접근 | ❌ 부분 이동 → 전체 사용 불가 |

## 메서드 호출과 자동 참조 (Auto-ref)

### `&self`의 의미

`impl` 대상에 따라 `&self` 타입이 결정됩니다:

```rust
impl ToOwned for [T] {
    fn to_owned(&self) -> Vec<T>
    //          ^^^^^ &[T] 타입
}
```

| impl 대상 | `self` | `&self` | `&mut self` |
|-----------|--------|---------|-------------|
| `[T]` | `[T]` | `&[T]` | `&mut [T]` |
| `String` | `String` | `&String` | `&mut String` |

### 자동 참조 동작

`.` 연산자 사용 시 컴파일러가 메서드 시그니처에 맞게 **자동으로 참조를 추가**합니다:

```rust
struct A { data: i32 }

impl A {
    fn borrow(&self) { }
    fn borrow_mut(&mut self) { }
    fn consume(self) { }
}

let mut a = A { data: 42 };

a.borrow();     // 자동으로 (&a).borrow()
a.borrow_mut(); // 자동으로 (&mut a).borrow_mut()
a.consume();    // a가 그대로 move됨
```

## match에서의 소유권 이동

**Move는 함수 호출에만 국한되지 않습니다.** 값이 새 변수에 바인딩될 때마다 발생합니다.

### 바인딩이 발생하는 경우

```rust
// 1. let 바인딩
let b = a;  // move

// 2. match 패턴 바인딩
match optional_point {
    Some(p) => ...,  // p에 바인딩 → move!
}

// 3. if let / while let
if let Some(x) = option { }  // move

// 4. for 루프
for item in vec { }  // 각 item이 move됨
```

### ref 패턴으로 참조 바인딩
> 관련 문제: `exercises/12_options/options3.rs`

`ref`는 값을 move하지 않고 **참조를 생성**합니다:

```rust
let optional_point = Some(Point { x: 100, y: 200 });

// ❌ p에 Point가 move됨
match optional_point {
    Some(p) => println!("{}, {}", p.x, p.y),
    _ => {}
}
// optional_point 사용 불가!

// ✅ ref로 참조만 가져옴
match optional_point {
    Some(ref p) => println!("{}, {}", p.x, p.y),  // p: &Point
    _ => {}
}
// optional_point 여전히 사용 가능!

// ✅ 또는 참조로 매칭
match &optional_point {
    Some(p) => ...,  // p: &Point (자동으로 참조)
    _ => {}
}
```

| 패턴 | `p`의 타입 | 원본 상태 |
|------|-----------|----------|
| `Some(p)` | `Point` | move됨 |
| `Some(ref p)` | `&Point` | 유효함 |
| `&Some(p)` (참조 매칭) | `&Point` | 유효함 |
