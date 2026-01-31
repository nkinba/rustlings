# Type Conversions

Rust의 타입 변환 트레이트들

## From / Into
> 관련 문제: `exercises/23_conversions/from_into.rs`

**절대 실패하지 않는** 타입 변환:

```rust
// From 구현
impl From<i32> for MyNumber {
    fn from(value: i32) -> Self {
        MyNumber(value)
    }
}

// From을 구현하면 Into는 자동으로 제공됨
let num: MyNumber = 42.into();
let num = MyNumber::from(42);
```

## TryFrom / TryInto
> 관련 문제: `exercises/23_conversions/try_from_into.rs`

**실패할 수 있는** 타입 변환, `Result` 반환:

```rust
use std::convert::TryFrom;

#[derive(Debug, PartialEq)]
struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

#[derive(Debug, PartialEq)]
enum IntoColorError {
    BadLen,
    IntConversion,
}

impl TryFrom<(i16, i16, i16)> for Color {
    type Error = IntoColorError;

    fn try_from(tuple: (i16, i16, i16)) -> Result<Self, Self::Error> {
        let (r, g, b) = tuple;

        // 범위 검사: 0~255
        if (0..=255).contains(&r) && (0..=255).contains(&g) && (0..=255).contains(&b) {
            Ok(Color {
                red: r as u8,
                green: g as u8,
                blue: b as u8,
            })
        } else {
            Err(IntoColorError::IntConversion)
        }
    }
}
```

### 여러 소스 타입에서 변환

```rust
// 배열에서 변환 - 튜플 구현 재사용
impl TryFrom<[i16; 3]> for Color {
    type Error = IntoColorError;

    fn try_from(arr: [i16; 3]) -> Result<Self, Self::Error> {
        Self::try_from((arr[0], arr[1], arr[2]))
    }
}

// 슬라이스에서 변환 - 길이 검사 필요
impl TryFrom<&[i16]> for Color {
    type Error = IntoColorError;

    fn try_from(slice: &[i16]) -> Result<Self, Self::Error> {
        if slice.len() != 3 {
            return Err(IntoColorError::BadLen);
        }
        Self::try_from((slice[0], slice[1], slice[2]))
    }
}
```

### 사용법

```rust
// try_from 메서드
let c1 = Color::try_from((183, 65, 14))?;

// try_into 메서드 (TryFrom 구현 시 자동 제공)
let c2: Color = [183, 65, 14].try_into()?;

// 슬라이스
let v = vec![183, 65, 14];
let c3 = Color::try_from(&v[..])?;
```

## FromStr
> 관련 문제: `exercises/23_conversions/from_str.rs`

문자열 파싱을 위한 트레이트:

```rust
use std::str::FromStr;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
struct Person {
    name: String,
    age: u8,
}

#[derive(Debug, PartialEq)]
enum ParsePersonError {
    BadLen,
    NoName,
    ParseInt(ParseIntError),
}

impl FromStr for Person {
    type Err = ParsePersonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.split(',').collect();

        // 슬라이스 패턴 매칭으로 길이 검사
        let [name, age] = parts.as_slice() else {
            return Err(ParsePersonError::BadLen);
        };

        if name.is_empty() {
            return Err(ParsePersonError::NoName);
        }

        match age.parse::<u8>() {
            Ok(age) => Ok(Person {
                name: name.to_string(),
                age
            }),
            Err(err) => Err(ParsePersonError::ParseInt(err)),
        }
    }
}
```

### parse() 메서드

`FromStr`을 구현하면 `str::parse()` 사용 가능:

```rust
// turbofish 문법
let person = "Mark,20".parse::<Person>()?;

// 타입 어노테이션
let person: Person = "Mark,20".parse()?;
```

## From vs TryFrom vs FromStr

| 트레이트 | 반환 타입 | 용도 |
|----------|----------|------|
| `From<T>` | `Self` | 절대 실패하지 않는 변환 |
| `TryFrom<T>` | `Result<Self, E>` | 실패 가능한 변환 |
| `FromStr` | `Result<Self, E>` | 문자열 파싱 |

### 선택 가이드

```rust
// From: 무손실 변환
impl From<i32> for i64 { ... }  // i32 → i64 항상 성공

// TryFrom: 범위 제한 변환
impl TryFrom<i64> for i32 { ... }  // i64 → i32 오버플로우 가능

// FromStr: 문자열 파싱
impl FromStr for IpAddr { ... }  // "127.0.0.1" → IpAddr
```

## 에러 타입 감싸기

파싱 에러를 래핑할 때:

```rust
#[derive(Debug)]
enum MyError {
    ParseInt(ParseIntError),
    ParseFloat(ParseFloatError),
}

// From 구현으로 ? 연산자 사용 가능
impl From<ParseIntError> for MyError {
    fn from(err: ParseIntError) -> Self {
        MyError::ParseInt(err)
    }
}

fn parse_data(s: &str) -> Result<i32, MyError> {
    let num = s.parse::<i32>()?;  // ParseIntError → MyError 자동 변환
    Ok(num)
}
```

## 슬라이스 패턴 매칭

배열/슬라이스의 구조를 패턴 매칭으로 검사:

```rust
let parts: Vec<&str> = "a,b".split(',').collect();

// let-else로 길이와 바인딩 동시에
let [first, second] = parts.as_slice() else {
    return Err(Error::BadLen);  // 길이가 2가 아니면 에러
};

// match로도 가능
match parts.as_slice() {
    [name, age] => { /* 정확히 2개 */ }
    [name] => { /* 1개 */ }
    [] => { /* 빈 슬라이스 */ }
    _ => { /* 그 외 */ }
}
```

## split vs split_once

문자열을 구분자로 나누는 두 가지 방법:

### split()

모든 구분자에서 나눔, 이터레이터 반환:

```rust
"a,b,c".split(',').collect::<Vec<_>>()
// → ["a", "b", "c"]

"a,,b".split(',').collect::<Vec<_>>()
// → ["a", "", "b"]  (빈 문자열 포함)
```

### split_once()

**첫 번째** 구분자에서만 나눔, `Option<(&str, &str)>` 반환:

```rust
"a,b,c".split_once(',')
// → Some(("a", "b,c"))  ← 첫 콤마에서만 분리

"abc".split_once(',')
// → None  ← 구분자 없으면 None
```

### 선택 기준

| 상황 | 권장 |
|------|------|
| 정확히 2개로 나누고 싶을 때 | `split` + 길이 검사 |
| 첫 구분자 기준 분리 | `split_once` |
| `key=value=with=equals` 파싱 | `split_once` |
| 모든 조각 필요 | `split` |

### 주의: split_once로는 "정확히 2개" 보장 안 됨

```rust
// split_once는 첫 콤마에서만 나눔
"Mike,32,dog".split_once(',')
// → Some(("Mike", "32,dog"))  ← 3개 필드인데 통과!

// 정확히 2개를 보장하려면
let parts: Vec<_> = s.split(',').collect();
if parts.len() != 2 { return Err(...); }

// 또는 split_once + 추가 검증
let Some((name, age_str)) = s.split_once(',') else { ... };
if age_str.contains(',') { return Err(...); }
```

## AsRef / AsMut
> 관련 문제: `exercises/23_conversions/as_ref_mut.rs`

**저렴한 참조-참조 변환** 트레이트. 소유권 이동 없이 참조만 변환합니다.

### 트레이트 정의

```rust
// AsRef<T>: &Self → &T
trait AsRef<T: ?Sized> {
    fn as_ref(&self) -> &T;
}

// AsMut<T>: &mut Self → &mut T
trait AsMut<T: ?Sized> {
    fn as_mut(&mut self) -> &mut T;
}
```

### 표준 라이브러리 구현

이미 많은 타입에 구현되어 있음:

```rust
// String → &str
impl AsRef<str> for String { ... }
impl AsRef<str> for str { ... }

// Box<T> → &T, &mut T
impl<T> AsRef<T> for Box<T> { ... }
impl<T> AsMut<T> for Box<T> { ... }

// Vec<T> → &[T]
impl<T> AsRef<[T]> for Vec<T> { ... }

// PathBuf, String, str → &Path
impl AsRef<Path> for PathBuf { ... }
impl AsRef<Path> for String { ... }
impl AsRef<Path> for str { ... }
```

### 제네릭 함수에서 활용

여러 타입을 받는 유연한 함수 작성:

```rust
// String과 &str 둘 다 받기
fn byte_counter<T: AsRef<str>>(arg: T) -> usize {
    arg.as_ref().len()
}

byte_counter("hello");           // &str
byte_counter(String::from("hi")); // String

// Box<u32>의 내부 값 수정
fn num_sq<T: AsMut<u32>>(arg: &mut T) {
    let num = arg.as_mut();
    *num *= *num;
}

let mut boxed = Box::new(3u32);
num_sq(&mut boxed);  // *boxed == 9
```

### 실제 사용 예: 파일 경로

```rust
use std::path::Path;

// 다양한 경로 타입을 받는 함수
fn open_file<P: AsRef<Path>>(path: P) -> std::io::Result<File> {
    File::open(path.as_ref())
}

open_file("file.txt");              // &str
open_file(String::from("file.txt")); // String
open_file(Path::new("file.txt"));    // &Path
open_file(PathBuf::from("file.txt")); // PathBuf
```

### AsRef vs Borrow vs Deref

| 트레이트 | 용도 | 예시 |
|----------|------|------|
| `AsRef<T>` | 유연한 참조 변환 | `String` → `&str`, `&Path` |
| `Borrow<T>` | 해시/비교 동등성 보장 | HashMap 키 조회 |
| `Deref` | 스마트 포인터 역참조 | `*box_value` |

```rust
// AsRef: 여러 타입 받기
fn print_path<P: AsRef<Path>>(p: P) { ... }

// Borrow: HashMap에서 키 조회
let map: HashMap<String, i32> = ...;
map.get("key");  // &str로 String 키 조회 (Borrow 덕분)

// Deref: 자동 역참조
let s: Box<str> = "hello".into();
println!("{}", s.len());  // Deref로 &str 메서드 호출
```
