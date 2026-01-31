# Iterators

이터레이터는 컬렉션의 요소를 순회하는 방법을 제공합니다.

## iter, iter_mut, into_iter
> 관련 문제: `exercises/18_iterators/iterators1.rs`

```rust
let v = vec![1, 2, 3];

// iter(): 불변 참조 (&T)
for item in v.iter() {
    println!("{}", item);  // item: &i32
}
// v 여전히 사용 가능

// iter_mut(): 가변 참조 (&mut T)
let mut v = vec![1, 2, 3];
for item in v.iter_mut() {
    *item *= 2;  // 요소 수정
}
// v는 [2, 4, 6]

// into_iter(): 소유권 이동 (T)
for item in v.into_iter() {
    println!("{}", item);  // item: i32
}
// v 더 이상 사용 불가
```

| 메서드 | 반환 타입 | 원본 | 용도 |
|--------|----------|------|------|
| `iter()` | `&T` | 유지 | 읽기 |
| `iter_mut()` | `&mut T` | 유지 | 수정 |
| `into_iter()` | `T` | 소비 | 소유권 이동 |

## next()와 Iterator 트레이트
> 관련 문제: `exercises/18_iterators/iterators1.rs`

```rust
let v = vec!["a", "b", "c"];
let mut iter = v.iter();

assert_eq!(iter.next(), Some(&"a"));
assert_eq!(iter.next(), Some(&"b"));
assert_eq!(iter.next(), Some(&"c"));
assert_eq!(iter.next(), None);
```

## map과 collect
> 관련 문제: `exercises/18_iterators/iterators2.rs`

```rust
let numbers = vec![1, 2, 3];

// map: 각 요소 변환
let doubled: Vec<i32> = numbers.iter()
    .map(|x| x * 2)
    .collect();
// [2, 4, 6]
```

### collect 타입 추론

`collect()`는 여러 타입으로 수집 가능:

```rust
let chars = "hello".chars();

// 방법 1: 변수 타입 명시
let s: String = chars.collect();

// 방법 2: 터보피쉬
let s = chars.collect::<String>();

// 방법 3: 반환 타입에서 추론
fn get_string() -> String {
    "hello".chars().collect()  // String으로 추론
}
```

## 문자열과 이터레이터
> 관련 문제: `exercises/18_iterators/iterators2.rs`

### chars()

```rust
let s = "hello";
let mut chars = s.chars();

chars.next();  // Some('h')
chars.as_str() // "ello" (남은 부분, 복사 없이 슬라이스 반환)
```

### UTF-8 안전성

```rust
let s = "한글hello";

// 바이트 인덱싱 - 위험!
// s[0..2]  // 패닉 가능 (유효하지 않은 UTF-8 경계)

// chars() - 안전!
let mut chars = s.chars();
chars.next();  // Some('한') - 유니코드 문자 단위
```

## 문자 대문자 변환
> 관련 문제: `exercises/18_iterators/iterators2.rs`

```rust
fn capitalize_first(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().to_string() + chars.as_str(),
    }
}
```

### to_ascii_uppercase vs to_uppercase

| 메서드 | 처리 범위 | 반환 타입 | 성능 |
|--------|----------|----------|------|
| `to_ascii_uppercase()` | ASCII만 | `char` | 빠름 |
| `to_uppercase()` | 유니코드 | `ToUppercase` (이터레이터) | 느림 |

```rust
'a'.to_ascii_uppercase()  // 'A'
'ä'.to_ascii_uppercase()  // 'ä' (변환 안 됨)

'ß'.to_uppercase().collect::<String>() // "SS" (1글자 → 2글자)
```

## chain

여러 이터레이터 연결:

```rust
let first = first_char.to_uppercase();  // ToUppercase 이터레이터
let rest = chars;  // Chars 이터레이터

let result: String = first.chain(rest).collect();
```

### chain 사용 시 소유권 주의

```rust
let mut chars = "hello".chars();
let first = chars.next().unwrap();

// ✗ 에러: chars가 이동됨
let combined = first.to_uppercase().chain(chars).collect::<String>();
let rest = chars.as_str();  // chars는 이미 이동됨!

// ✓ clone 사용
let combined = first.to_uppercase().chain(chars.clone()).collect::<String>();
let rest = chars.as_str();  // OK
```

## filter의 이중 참조 문제
> 관련 문제: `exercises/18_iterators/iterators5.rs`

`filter`는 요소를 소비하지 않으므로 `&Item`을 전달합니다. `.values()`가 이미 `&T`를 반환하면 이중 참조 발생:

```rust
// map.values() → &Progress
// filter      → &&Progress (한 겹 더 빌림)
map.values().filter(|v| **v == value).count()
```

### 해결 방법

```rust
// 1. ** 역참조
.filter(|v| **v == value)

// 2. 패턴 매칭으로 벗기기 (더 Rust스러움)
.filter(|&&v| v == value)

// 3. 비교 대상을 참조로
.filter(|v| *v == &value)
```

### 왜 이중 참조인가?

| 메서드 | 클로저 인자 | 이유 |
|--------|-----------|------|
| `map` | `Item` | 변환 (소비 가능) |
| `filter` | `&Item` | 판단만 함 (소비하면 안 됨) |
| `for_each` | `Item` | 최종 소비 |
| `find` | `&Item` | 판단만 함 |
| `any` / `all` | `&Item` | 판단만 함 |
| `inspect` | `&Item` | 디버깅용 엿보기 |

**기준**: 판단만 하는 메서드 → `&Item`, 변환/소비하는 메서드 → `Item`

## fold vs reduce
> 관련 문제: `exercises/18_iterators/iterators4.rs`

```rust
// fold: 초기값 있음
(1..=5).fold(1, |acc, x| acc * x)  // 1 * 1 * 2 * 3 * 4 * 5 = 120

// reduce: 첫 요소가 초기값
(1..=5).reduce(|acc, x| acc * x)   // Some(120)
```

| 메서드 | 초기값 | 빈 이터레이터 | 반환 |
|--------|--------|-------------|------|
| `fold(init, f)` | 있음 | `init` 반환 | `T` |
| `reduce(f)` | 없음 (첫 요소) | `None` | `Option<T>` |

## Range 이터레이터
> 관련 문제: `exercises/18_iterators/iterators4.rs`

Range는 이미 이터레이터이므로 `.iter()` 불필요:

```rust
(1..5)     // 1, 2, 3, 4       (exclusive)
(1..=5)    // 1, 2, 3, 4, 5    (inclusive)

// 주의: 배열 리터럴과 혼동하지 말 것
[1..5]     // [Range<i32>; 1] - Range가 요소인 배열!
(1..5)     // Range - 이터레이터

// 바로 체이닝 가능
(1..=num).fold(1, |acc, x| acc * x)
```

## collect로 Result 뒤집기
> 관련 문제: `exercises/18_iterators/iterators3.rs`

`Iterator<Item = Result<T, E>>`를 `collect()`할 때, 반환 타입에 따라 다르게 수집:

```rust
let results = numbers.into_iter().map(|n| divide(n, 27));

// Vec<Result<T, E>> - 개별 결과 유지
let list: Vec<Result<i64, Error>> = results.collect();
// [Ok(1), Ok(11), Ok(1426)]

// Result<Vec<T>, E> - 전체를 하나의 Result로
let combined: Result<Vec<i64>, Error> = results.collect();
// Ok([1, 11, 1426])  ← 모두 Ok면
// Err(first_error)   ← 하나라도 Err면
```

같은 `collect()`인데 **반환 타입에 따라** `FromIterator` 구현이 다르게 동작합니다.

## 타입 명시가 필요한 메서드들

일부 메서드는 반환 타입을 추론할 수 없어 명시가 필요합니다:

```rust
let values = [1.0, 2.0, 3.0];

// ❌ 컴파일 에러 - 반환 타입 추론 불가
let total = values.iter().sum();

// ✅ 터보피쉬로 명시
let total = values.iter().sum::<f64>();

// ✅ 변수 타입으로 명시
let total: f64 = values.iter().sum();
```

### 왜 sum()은 타입 명시가 필요한가?

`sum()`의 시그니처:
```rust
fn sum<S>(self) -> S
where
    S: Sum<Self::Item>
```

반환 타입 `S`가 입력 타입과 **독립적**이기 때문:
```rust
let bytes: &[u8] = &[1, 2, 3, 255];
let small: u8 = bytes.iter().copied().sum();  // 오버플로우 위험
let big: u32 = bytes.iter().copied().sum();   // 안전하게 더 큰 타입으로
```

### 타입 명시가 필요한 대표적 메서드들

| 메서드 | 이유 |
|--------|------|
| `sum()` | 반환 타입이 입력과 다를 수 있음 |
| `collect()` | `Vec`, `HashSet`, `String` 등 다양한 컬렉션 가능 |
| `parse()` | `"42"` → `i32`? `u64`? `f64`? |
| `default()` | 어떤 타입의 기본값인지 모름 |
| `into()` | 변환 대상 타입이 여러 개일 수 있음 |

### 타입 생략이 가능한 경우

컴파일러가 **어디서든** 타입을 알 수 있으면 생략 가능:

```rust
// 1. 함수 반환 타입으로 추론
fn get_sum(nums: &[i32]) -> i32 {
    nums.iter().sum()  // ✅ 반환 타입이 i32이므로 추론됨
}

// 2. 이후 사용 패턴으로 추론
let v = iter.collect();
v.push(42);  // ✅ push가 Vec 메서드이므로 Vec으로 추론
```

## 실용적인 이터레이터 메서드들

```rust
let v = vec![1, 2, 3, 4, 5];

// filter: 조건에 맞는 요소만
v.iter().filter(|x| **x > 2).collect::<Vec<_>>()  // [3, 4, 5]

// find: 첫 번째 매칭 요소
v.iter().find(|x| **x > 2)  // Some(&3)

// fold: 누적 연산
v.iter().fold(0, |acc, x| acc + x)  // 15

// sum, product
v.iter().sum::<i32>()      // 15
v.iter().product::<i32>()  // 120

// enumerate: 인덱스 추가
for (i, val) in v.iter().enumerate() {
    println!("{}: {}", i, val);
}

// zip: 두 이터레이터 결합
let a = [1, 2, 3];
let b = ["a", "b", "c"];
for (n, s) in a.iter().zip(b.iter()) {
    println!("{}: {}", n, s);
}

// take, skip
v.iter().take(3)   // 처음 3개
v.iter().skip(2)   // 2개 건너뛰기

// any, all
v.iter().any(|x| *x > 4)   // true
v.iter().all(|x| *x > 0)   // true
```

## _ 접두사로 미사용 변수 경고 제거

```rust
let _unused = some_computation();  // 경고 없음
let unused = some_computation();   // 경고: unused variable

let _ = some_computation();  // 값 즉시 버림 (drop)
let _unused = some_computation();  // 값 유지, 사용 안 함
```
