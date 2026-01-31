# Lifetimes

수명(Lifetime)은 참조가 유효한 범위를 명시합니다. 컴파일러가 댕글링 참조를 방지하도록 도와줍니다.

## 왜 수명이 필요한가?
> 관련 문제: `exercises/16_lifetimes/lifetimes1.rs`

```rust
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}
```

컴파일 에러! 반환되는 참조가 `x`인지 `y`인지 컴파일 타임에 알 수 없어서, 반환값의 수명을 결정할 수 없습니다.

### 문제 상황

```rust
fn main() {
    let result;
    {
        let s1 = String::from("long");
        let s2 = String::from("short");
        result = longest(&s1, &s2);
    }  // s1, s2 drop

    println!("{}", result);  // 댕글링 참조!
}
```

## 수명 표기
> 관련 문제: `exercises/16_lifetimes/lifetimes1.rs`

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

**의미**: "반환값의 수명은 `x`와 `y` 중 더 짧은 수명과 같다"

### 수명 표기 위치

```rust
&'a str
```

- `&` : 참조
- `'a` : 수명
- `str` : 타입

수명은 **참조의 속성**이므로 `&` 뒤에 붙습니다.

## 다른 수명 지정

```rust
// x와 y에 다른 수명 지정
fn example<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x  // 항상 x만 반환 가능
}

// 수명 바운드: 'b가 'a보다 오래 살아야 함
fn longest<'a, 'b: 'a>(x: &'a str, y: &'b str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

`'b: 'a`는 "'b가 'a보다 오래 산다(outlives)"는 의미입니다.

실용적으로는 같은 `'a`를 쓰는 게 더 간단합니다. 컴파일러가 자동으로 더 짧은 수명을 선택합니다.

## 구조체의 수명
> 관련 문제: `exercises/16_lifetimes/lifetimes3.rs`

참조를 담는 구조체는 수명 명시 필요:

```rust
struct Book<'a> {
    author: &'a str,
    title: &'a str,
}

fn main() {
    let book = Book {
        author: "George Orwell",  // &'static str
        title: "1984",            // &'static str
    };
}
```

### 왜 'static을 안 쓰고 'a를 쓰나?

`'static`으로 하면 문자열 리터럴만 사용 가능:

```rust
// &'static str만 받는 경우
struct Book {
    author: &'static str,
}

let name = String::from("Orwell");
let book = Book { author: &name };  // ✗ 에러! &String은 'static 아님

// 'a를 쓰면 어떤 수명이든 OK
struct Book<'a> {
    author: &'a str,
}

let name = String::from("Orwell");
let book = Book { author: &name };  // ✓ OK
```

## 'static 수명

프로그램 전체 실행 동안 유효한 수명:

```rust
// 문자열 리터럴은 'static
let s: &'static str = "hello";  // 바이너리에 포함

// 전역 상수
static GREETING: &str = "Hello";
const MAX: i32 = 100;
```

### 'static이 적용되는 경우

1. **문자열 리터럴**: 바이너리에 포함
2. **전역 상수**: `static`, `const`
3. **소유된 데이터** (`T: 'static`): 참조를 포함하지 않는 타입

```rust
fn takes_static<T: 'static>(value: T) {}

takes_static(String::from("hi"));  // ✓ String은 'static
takes_static(&String::from("hi")); // ✗ 임시 참조는 'static 아님
```

## 메모리 관점

```rust
{
    let author_name: &str = "George Orwell";
    let book = Book { author: author_name, title: "1984" };
}
// 블록 끝
```

| 항목 | 블록 끝나면? | 메모리 위치 |
|------|-------------|-------------|
| `author_name` (변수) | 스택에서 해제 | 스택 |
| `book` (변수) | 스택에서 해제 | 스택 |
| `"George Orwell"` (데이터) | **유지됨** | 바이너리 (읽기 전용) |

문자열 리터럴 데이터는 프로그램 종료까지 메모리에 존재합니다.

### 큰 문자열 리터럴 주의

```rust
// 바이너리 크기 증가, 항상 메모리 점유
const HUGE: &str = include_str!("10mb.txt");  // 피해야 함

// 런타임에 로드 (필요할 때만)
let content = std::fs::read_to_string("10mb.txt")?;
```

## 수명 생략 규칙

컴파일러가 자동으로 수명을 추론하는 경우:

```rust
// 입력 참조 1개 → 출력 수명 = 입력 수명
fn first_word(s: &str) -> &str { ... }
// 실제로는: fn first_word<'a>(s: &'a str) -> &'a str

// &self가 있으면 → 출력 수명 = self 수명
impl Book {
    fn title(&self) -> &str { ... }
    // 실제로는: fn title<'a>(&'a self) -> &'a str
}
```

여러 입력 참조가 있고 규칙으로 추론 불가하면 명시 필요 (예: `longest` 함수).
