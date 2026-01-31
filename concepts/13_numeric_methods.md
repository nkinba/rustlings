# Numeric Methods

Rust 표준 라이브러리의 정수 연산 메서드들.

## 오버플로우 처리 메서드 시리즈
> 관련 문제: `exercises/18_iterators/iterators3.rs`

모든 정수 타입(`i8`, `i32`, `u64` 등)에서 사용 가능:

| 접두사 | 반환 타입 | 오버플로우 시 | 예시 |
|--------|----------|-------------|------|
| `checked_` | `Option<T>` | `None` | `checked_div`, `checked_add` |
| `saturating_` | `T` | 최대/최소값 고정 | `saturating_add`, `saturating_mul` |
| `wrapping_` | `T` | 래핑 (순환) | `wrapping_add`, `wrapping_sub` |
| `overflowing_` | `(T, bool)` | 래핑 + 오버플로우 여부 | `overflowing_add` |

### checked_ 시리즈

오버플로우 시 `None` 반환, 정상이면 `Some(결과)`:

```rust
let a: i64 = 10;
a.checked_div(2)   // Some(5)
a.checked_div(0)   // None (0으로 나누기)

i64::MIN.checked_div(-1)  // None (오버플로우)
// -9223372036854775808 / -1 = 9223372036854775808 → i64::MAX 초과

a.checked_add(i64::MAX)  // None
a.checked_mul(0)          // Some(0)
```

### saturating_ 시리즈

오버플로우 시 해당 타입의 최대/최소값에서 멈춤:

```rust
100i8.saturating_add(100)    // 127 (i8::MAX)
(-100i8).saturating_sub(100) // -128 (i8::MIN)
200u8.saturating_add(100)    // 255 (u8::MAX)
```

### wrapping_ 시리즈

오버플로우 시 순환 (C의 기본 동작과 유사):

```rust
255u8.wrapping_add(1)   // 0
0u8.wrapping_sub(1)     // 255
127i8.wrapping_add(1)   // -128
```

### overflowing_ 시리즈

래핑된 결과 + 오버플로우 발생 여부:

```rust
let (result, overflowed) = 255u8.overflowing_add(1);
// result: 0, overflowed: true

let (result, overflowed) = 100u8.overflowing_add(1);
// result: 101, overflowed: false
```

## Rust의 기본 오버플로우 동작

| 모드 | 오버플로우 시 |
|------|-------------|
| Debug (`cargo run`) | **패닉** (런타임 에러) |
| Release (`cargo run --release`) | **래핑** (wrapping) |

```rust
let x: u8 = 255;
let y = x + 1;  // Debug: 패닉! / Release: 0
```

안전한 코드를 위해 `checked_` 또는 `saturating_` 사용 권장.

## 표준 라이브러리 메서드 찾는 방법

1. **공식 문서**: [doc.rust-lang.org](https://doc.rust-lang.org/std/) 에서 타입 검색
2. **IDE 자동완성**: `.` 입력 후 메서드 목록 확인
3. **Rust by Example**: [doc.rust-lang.org/rust-by-example](https://doc.rust-lang.org/rust-by-example/)
4. **cargo doc**: `cargo doc --open`으로 의존성 포함 문서 생성

### 자주 쓰는 정수 메서드

```rust
// 절대값
(-5i32).abs()           // 5

// 거듭제곱
2i32.pow(10)            // 1024

// 최소/최대
5i32.min(3)             // 3
5i32.max(3)             // 5
5i32.clamp(0, 3)        // 3 (범위 제한)

// 부호
(-5i32).signum()        // -1
0i32.signum()           // 0
5i32.signum()           // 1
```

## 숫자 타입 변환
> 관련 문제: `exercises/22_clippy/clippy1.rs`

Rust는 **암묵적 타입 변환을 허용하지 않습니다**.

### C++ vs Rust 비교

```cpp
// C++ - 암묵적 변환 허용
double pi = 3.14159;
float x = 2.0f;
double result = pi * x;  // f32 → f64 자동 변환
```

```rust
// Rust - 명시적 변환 필요
let pi: f64 = std::f64::consts::PI;
let x: f32 = 2.0;
// let result = pi * x;  // 컴파일 에러!

// 해결 방법 1: as 키워드
let result = pi * (x as f64);

// 해결 방법 2: 같은 타입 사용
let pi: f32 = std::f32::consts::PI;
let result = pi * x;
```

### Rust가 암묵적 변환을 금지하는 이유

1. **정밀도 손실 방지**: `f64 → f32`는 데이터 손실
2. **의도 명확화**: 변환이 의도적임을 코드에 표현
3. **버그 예방**: 타입 불일치 버그를 컴파일 타임에 발견

### "무손실" 변환도 명시적

C++에서 `f32 → f64`는 무손실이지만, Rust는 여전히 명시적 변환 요구:

```rust
let x: f32 = 2.0;
let y: f64 = x as f64;  // 무손실이지만 명시 필요
```

이유:
- **일관성**: 모든 변환이 명시적이면 규칙이 단순
- **가독성**: 코드만 보고 타입 흐름 파악 가능
- **유지보수**: 타입 변경 시 영향 범위 명확

### 숫자 변환 방법

| 방법 | 용도 | 예시 |
|------|------|------|
| `as` | 기본 타입 간 변환 | `x as f64` |
| `From`/`Into` | 무손실 변환 | `i32::from(x)` |
| `TryFrom`/`TryInto` | 실패 가능 변환 | `i8::try_from(x)?` |

```rust
// as - 빠르지만 잘림 가능
let big: i64 = 1000;
let small: i8 = big as i8;  // -24 (오버플로우!)

// TryFrom - 안전, 실패 시 에러
let small: i8 = i8::try_from(big)?;  // Err(TryFromIntError)

// From - 무손실 보장
let big: i64 = i32::MAX.into();  // i32 → i64 항상 성공
```

### 타입별 상수 모듈

```rust
use std::f64::consts::PI;   // f64용 π
use std::f32::consts::PI;   // f32용 π

// 동일 이름이므로 별칭 사용
use std::f64::consts::PI as PI_64;
use std::f32::consts::PI as PI_32;
```
