# Macros

Rust의 매크로 시스템과 가시성 규칙

## 매크로 기본
> 관련 문제: `exercises/21_macros/macros3.rs`

매크로는 코드 생성 도구로, 컴파일 타임에 확장됩니다.

```rust
macro_rules! my_macro {
    () => {
        println!("Hello from macro!");
    };
}

fn main() {
    my_macro!();
}
```

## 매크로 가시성 (Visibility)

매크로는 일반 함수/모듈과 **다른 가시성 규칙**을 따릅니다.

### 방법 1: `#[macro_use]`

모듈의 매크로를 상위 스코프로 내보냄:

```rust
#[macro_use]
mod macros {
    macro_rules! my_macro {
        () => { println!("Hello!"); };
    }
}

fn main() {
    my_macro!();  // 경로 없이 직접 호출
    // macros::my_macro!();  // 컴파일 에러!
}
```

**주의**: `#[macro_use]`를 사용하면 `모듈경로::매크로!()` 형태로 호출 **불가**!

### 방법 2: `#[macro_export]`

매크로를 크레이트 루트로 내보냄:

```rust
mod macros {
    #[macro_export]
    macro_rules! my_macro {
        () => { println!("Hello!"); };
    }
}

fn main() {
    my_macro!();           // 크레이트 루트에서 사용
    crate::my_macro!();    // 명시적 경로
    // macros::my_macro!();  // 컴파일 에러!
}
```

### 일반 아이템 vs 매크로 가시성

| 아이템 | 경로 접근 | 가시성 제어 |
|--------|----------|-------------|
| 함수/구조체 | `mod::function()` | `pub` |
| 매크로 | 불가 (루트에서만) | `#[macro_use]` / `#[macro_export]` |

```rust
mod utils {
    pub fn helper() {}

    #[macro_export]
    macro_rules! helper_macro { ... }
}

fn main() {
    utils::helper();       // 함수: 경로로 접근 ✓
    // utils::helper_macro!();  // 매크로: 경로로 접근 ✗
    helper_macro!();       // 매크로: 루트에서 접근 ✓
}
```

## 매크로 컴파일 순서

**왜 매크로는 모듈 경로를 사용할 수 없나요?**

Rust 컴파일은 여러 단계로 진행:

```
1. 매크로 확장 (Macro Expansion)
   ↓
2. 이름 해석 (Name Resolution) - 모듈 시스템 적용
   ↓
3. 타입 검사 (Type Checking)
   ↓
4. 코드 생성 (Code Generation)
```

매크로는 **1단계**에서 처리되고, 모듈 시스템은 **2단계**에서 처리됩니다.
따라서 매크로 확장 시점에는 모듈 경로가 아직 해석되지 않았습니다!

### 이 설계의 장점

1. **코드 생성 유연성**: 매크로가 모듈/함수/구조체를 생성 가능
2. **조건부 컴파일**: `#[cfg]`와 함께 사용하여 코드 제거
3. **순환 의존성 방지**: 매크로 → 모듈 순서로 명확한 의존성

```rust
macro_rules! define_functions {
    () => {
        fn generated_fn() {}

        mod generated_mod {
            pub fn inner() {}
        }
    };
}

define_functions!();  // 매크로가 먼저 확장되어 코드 생성
// 이후 모듈 시스템이 generated_mod를 처리
```

## 매크로 종류

### 1. 선언적 매크로 (Declarative Macros)

`macro_rules!`로 정의, 패턴 매칭 기반:

```rust
macro_rules! vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $( temp_vec.push($x); )*
            temp_vec
        }
    };
}
```

### 2. 절차적 매크로 (Procedural Macros)

Rust 코드로 정의, 더 강력한 기능:

```rust
// derive 매크로
#[derive(Debug, Clone)]
struct MyStruct { ... }

// attribute 매크로
#[route(GET, "/")]
fn index() { ... }

// function-like 매크로
sql!(SELECT * FROM users);
```

## 매크로 사용 시 주의사항

### 매크로 정의 위치

매크로는 **사용 전에 정의**되어야 합니다:

```rust
// 컴파일 에러!
fn main() {
    my_macro!();  // 아직 정의 안 됨
}

macro_rules! my_macro { ... }
```

```rust
// 올바른 순서
macro_rules! my_macro { ... }

fn main() {
    my_macro!();  // 정의 후 사용 ✓
}
```

### 외부 크레이트 매크로

```rust
// Cargo.toml에서 의존성 추가 후
use serde::Serialize;          // 일반 아이템

#[derive(Serialize)]           // derive 매크로
struct MyData { ... }

// 또는 2018 에디션 이전
#[macro_use]
extern crate serde;
```
