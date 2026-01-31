# Error Handling

Rust는 복구 가능한 에러(`Result`)와 복구 불가능한 에러(`panic!`)를 구분합니다.

## Result 기본 구조

```rust
enum Result<T, E> {
    Ok(T),   // 성공, 값 포함
    Err(E),  // 실패, 에러 포함
}
```

## 에러 전파 (Error Propagation)

함수가 에러를 직접 처리하지 않고, **호출한 함수에게 에러를 넘기는 것**입니다.

```
main()
  └─ read_config()
       └─ File::open() ← 에러 발생!

       ↑ Err(e) 반환 (전파)
  ↑ Err(e) 반환 (전파)
main()에서 최종 처리
```

**전파** = "나는 이 에러를 어떻게 처리할지 모르겠으니, 나를 호출한 쪽에서 결정해라"

## ? 연산자
> 관련 문제: `exercises/13_error_handling/errors2.rs`, `errors3.rs`

에러를 간결하게 전파:

```rust
fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let qty: i32 = item_quantity.parse()?;  // 실패 시 Err 즉시 반환
    Ok(qty * 5 + 1)
}
```

`?` 연산자는 다음과 동등:

```rust
let qty: i32 = match item_quantity.parse() {
    Ok(v) => v,
    Err(e) => return Err(e),
};
```

### 주의사항
`?`는 **현재 함수**가 `Result`나 `Option`을 반환해야 사용 가능:

```rust
// ✗ main이 ()를 반환하면 ? 사용 불가
fn main() {
    let x: i32 = "42".parse()?;  // 컴파일 에러!
}

// ✓ main이 Result를 반환하면 OK
fn main() -> Result<(), ParseIntError> {
    let x: i32 = "42".parse()?;
    Ok(())
}
```

## match로 에러 처리
> 관련 문제: `exercises/13_error_handling/errors2.rs`

```rust
let qty = item_quantity.parse::<i32>();

match qty {
    Ok(qty) => Ok(qty * 5 + 1),
    Err(error) => Err(error),
}

// 와일드카드로 간소화
match qty {
    Ok(qty) => Ok(qty * 5 + 1),
    err => err,  // Err 전체 캡처
}
```

## map과 map_err
> 관련 문제: `exercises/13_error_handling/errors6.rs`

```rust
// map: Ok 값 변환
"42".parse::<i32>().map(|n| n * 2)  // Ok(84)

// map_err: Err 값 변환
"abc".parse::<i32>().map_err(|e| CustomError::Parse(e))
```

## 커스텀 에러 타입
> 관련 문제: `exercises/13_error_handling/errors4.rs`

```rust
#[derive(PartialEq, Debug)]
enum CreationError {
    Negative,
    Zero,
}

fn new(value: i64) -> Result<PositiveInteger, CreationError> {
    match value {
        1.. => Ok(PositiveInteger(value as u64)),
        0 => Err(CreationError::Zero),
        _ => Err(CreationError::Negative),
    }
}
```

## Box<dyn Error>
> 관련 문제: `exercises/13_error_handling/errors5.rs`

여러 에러 타입을 하나로 통합:

```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let x: i64 = "42".parse()?;          // ParseIntError
    let pos = PositiveInteger::new(x)?;  // CreationError
    Ok(())
}
```

`Box<dyn Error>`는 `Error` 트레이트를 구현한 **어떤 타입이든** 담을 수 있습니다.

### Error 트레이트 구현 요구사항

```rust
pub trait Error: Debug + Display { ... }
```

`Error`를 구현하려면 `Debug`와 `Display`가 필요:

```rust
#[derive(Debug)]  // Debug는 derive 가능
enum MyError { ... }

// Display는 수동 구현 필요
impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "에러 메시지")
    }
}

impl Error for MyError {}  // 이제 Error 구현 가능
```

## From 트레이트로 에러 변환
> 관련 문제: `exercises/13_error_handling/errors6.rs`

`From`을 구현하면 `?` 연산자가 자동으로 에러 타입 변환:

```rust
#[derive(Debug)]
enum ParsePosNonzeroError {
    Creation(CreationError),
    ParseInt(ParseIntError),
}

impl From<CreationError> for ParsePosNonzeroError {
    fn from(err: CreationError) -> Self {
        Self::Creation(err)
    }
}

impl From<ParseIntError> for ParsePosNonzeroError {
    fn from(err: ParseIntError) -> Self {
        Self::ParseInt(err)
    }
}

// 이제 ? 가 자동 변환
fn parse(s: &str) -> Result<PositiveInteger, ParsePosNonzeroError> {
    let x: i64 = s.parse()?;  // ParseIntError → ParsePosNonzeroError
    Ok(PositiveInteger::new(x)?)  // CreationError → ParsePosNonzeroError
}
```

## Result에서 에러 접근 방법

```rust
let result: Result<i32, Error> = some_function();

// 1. match
match result {
    Ok(v) => println!("성공: {}", v),
    Err(e) => println!("실패: {:?}", e),
}

// 2. if let
if let Err(e) = result {
    println!("에러: {:?}", e);
}

// 3. unwrap_err (테스트용, 에러가 확실할 때)
let error = result.unwrap_err();

// 4. err() - Option<E>로 변환
let maybe_error: Option<Error> = result.err();
```

## thiserror 크레이트 (실무)

`Display` 보일러플레이트를 줄여주는 외부 크레이트:

```rust
use thiserror::Error;

#[derive(Error, Debug)]
enum MyError {
    #[error("숫자가 음수입니다")]
    Negative,
    #[error("숫자가 0입니다")]
    Zero,
    #[error("파싱 실패: {0}")]
    Parse(#[from] ParseIntError),  // From 자동 구현
}
```

## unwrap vs expect
> 관련 문제: `exercises/10_modules/modules3.rs`

둘 다 `Result`/`Option`에서 값을 추출하고, 실패 시 **panic**합니다.

### 차이점: 에러 메시지

```rust
let file = File::open("config.txt");

// unwrap: 기본 에러 메시지
file.unwrap();
// 출력: called `Result::unwrap()` on an `Err` value: Os { code: 2, ... }

// expect: 커스텀 메시지 추가
file.expect("config.txt 파일이 필요합니다");
// 출력: config.txt 파일이 필요합니다: Os { code: 2, ... }
```

| | `unwrap` | `expect` |
|--|----------|----------|
| 성공 시 | 값 반환 | 값 반환 |
| 실패 시 | panic (기본 메시지) | panic (커스텀 메시지) |
| 디버깅 | 어려움 | **왜** 실패했는지 알기 쉬움 |

### 언제 사용?

```rust
// unwrap: 절대 실패하지 않는다고 확신할 때
let num: i32 = "42".parse().unwrap();

// expect: 실패 가능성이 있고, 이유를 명시하고 싶을 때
let config = File::open("config.txt")
    .expect("설정 파일이 존재해야 합니다");

// 권장: 프로덕션에서는 ?로 에러 전파
let config = File::open("config.txt")?;
```

## unwrap_or vs unwrap_or_else

```rust
// unwrap_or: 기본값이 항상 평가됨
file_result.unwrap_or(default_file)

// unwrap_or_else: 에러일 때만 클로저 실행
file_result.unwrap_or_else(|e| {
    eprintln!("Error: {e}");
    default_file
})
```

| 메서드 | 기본값 평가 |
|--------|-------------|
| `unwrap_or(v)` | **항상** |
| `unwrap_or_else(f)` | **Err/None일 때만** |

성능이 중요하거나 기본값 생성 비용이 클 때 `unwrap_or_else`를 사용합니다.

## 요약: 에러 처리 선택 가이드

| 상황 | 권장 방법 |
|------|----------|
| 에러 전파 | `?` 연산자 |
| 에러 변환 후 전파 | `map_err` + `?` |
| 에러 직접 처리 | `match` 또는 `if let` |
| 여러 에러 타입 통합 | `Box<dyn Error>` 또는 커스텀 enum |
| 라이브러리 개발 | 커스텀 에러 타입 + `From` 구현 |
