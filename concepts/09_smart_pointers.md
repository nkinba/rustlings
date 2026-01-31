# Smart Pointers

스마트 포인터는 일반 참조 이상의 기능을 가진 데이터 구조입니다.

## Box\<T\>
> 관련 문제: `exercises/19_smart_pointers/box1.rs`

힙에 데이터를 할당합니다.

```rust
let boxed = Box::new(5);

// 스택              힙
// ┌──────┐    ┌─────┐
// │ ptr ─┼───▶│  5  │
// └──────┘    └─────┘
```

### 용도

```rust
// 1. 재귀적 타입 (컴파일 타임에 크기를 알 수 없는 경우)
enum List {
    Cons(i32, Box<List>),
    Nil,
}

// 2. 큰 데이터를 힙에 할당 (스택 오버플로우 방지)
let big_data = Box::new([0u8; 1_000_000]);

// 3. 트레이트 객체
let speaker: Box<dyn Speak> = Box::new(Dog);
```

## Rc\<T\> - Reference Counting
> 관련 문제: `exercises/19_smart_pointers/rc1.rs`

**단일 스레드**에서 하나의 데이터를 여러 소유자가 공유:

```rust
use std::rc::Rc;

let sun = Rc::new(Sun);              // count: 1
let mercury = Rc::clone(&sun);       // count: 2 (데이터 복사 아님!)
let venus = Rc::clone(&sun);         // count: 3

drop(venus);                         // count: 2
drop(mercury);                       // count: 1
// sun이 마지막으로 drop되면 데이터 해제
```

### 메모리 구조

```
sun ──────┐
          ▼
     ┌─────────────────┐
     │ strong_count: 3  │
     │ weak_count: 0    │
     │ data: Sun        │
     └─────────────────┘
          ▲         ▲
mercury ──┘         │
venus ──────────────┘
```

### Rc::clone vs .clone()

```rust
Rc::clone(&sun)  // 참조 카운트만 +1 (권장)
sun.clone()      // 동일하지만, 데이터 복사로 오해할 수 있음
```

## Arc\<T\> - Atomic Reference Counting
> 관련 문제: `exercises/19_smart_pointers/arc1.rs`

**멀티스레드**에서 안전한 참조 카운팅. Rc와 동일하지만 atomic 연산 사용:

```rust
use std::sync::Arc;
use std::thread;

let shared = Arc::new(vec![1, 2, 3]);

for i in 0..3 {
    let child = Arc::clone(&shared);  // 스레드별 Arc 복제

    thread::spawn(move || {           // move: 소유권 이동
        println!("{:?}", child);
    });
}
```

### move 클로저

`move ||`는 클로저가 **외부 변수의 소유권을 가져간다**는 의미:

```rust
// move 없이: 참조를 빌림 → 스레드에서 안전하지 않음
thread::spawn(|| {
    println!("{}", child);  // 빌림 → 컴파일 에러!
});

// move 있으면: 소유권 이동 → 안전
thread::spawn(move || {
    println!("{}", child);  // child 소유
});
```

### shared_numbers vs child_numbers 패턴
> 관련 문제: `exercises/19_smart_pointers/arc1.rs`

```rust
let shared = Arc::new(data);

for i in 0..8 {
    let child = Arc::clone(&shared);  // 매 루프마다 clone

    thread::spawn(move || {
        // child 사용 (소유권 이동)
    });
}
```

`move`가 소유권을 가져가므로, 매 루프마다 `Arc::clone`으로 별도의 소유권을 만들어야 합니다.
`shared`를 직접 넘기면 첫 루프에서 소유권이 이동되어 두 번째 루프부터 사용 불가!

### Rc vs Arc

| | `Rc` | `Arc` |
|---|------|-------|
| 카운팅 | 일반 | atomic |
| 스레드 안전 | ✗ (Send/Sync 미구현) | ✓ |
| 성능 | 빠름 | 약간 느림 |
| 용도 | 단일 스레드 | 멀티스레드 |

## Cow\<T\> - Clone on Write
> 관련 문제: `exercises/19_smart_pointers/cow1.rs`

**수정이 필요할 때까지 빌려쓰고, 수정 시에만 복사**:

```rust
use std::borrow::Cow;

enum Cow<'a, B> where B: ToOwned {
    Borrowed(&'a B),  // 빌린 데이터
    Owned(B::Owned),  // 소유한 데이터
}
```

### to_mut()의 동작

```rust
fn abs_all(input: &mut Cow<[i32]>) {
    for i in 0..input.len() {
        if input[i] < 0 {
            input.to_mut()[i] = -input[i];
            //    ^^^^^^^^
            //    Borrowed → 데이터 복사 후 Owned로 전환
            //    Owned    → 그냥 &mut 반환 (복사 없음)
        }
    }
}
```

### Cow 상태 변화

| 초기 상태 | 수정 발생? | 최종 상태 | 복사? |
|----------|-----------|----------|-------|
| Borrowed | ✗ | Borrowed | 없음 |
| Borrowed | ✓ | Owned | 발생 |
| Owned | ✗ | Owned | 없음 |
| Owned | ✓ | Owned | 없음 |

### Cow 사용 패턴

```rust
// 패턴 1: 반환값으로 사용 (더 일반적, &mut 불필요)
fn normalize_path(path: &str) -> Cow<str> {
    if path.contains('\\') {
        Cow::Owned(path.replace('\\', "/"))   // 수정 필요 → 복사
    } else {
        Cow::Borrowed(path)                    // 수정 불필요 → 원본 참조
    }
}

// 패턴 2: &mut로 제자리 수정
fn abs_all(input: &mut Cow<[i32]>) { ... }
```

### 왜 &mut Cow인가?

`Cow` 자체의 상태가 `Borrowed`에서 `Owned`로 바뀔 수 있기 때문:

```rust
// to_mut() 호출 시 Cow enum 자체가 변경됨
Cow::Borrowed(&data) → Cow::Owned(data.clone())
```

데이터가 아니라 **Cow 변수 자체가 변경**되므로 `&mut`이 필요합니다.

### Cow vs &mut [T]

```rust
// &mut [T]: 호출 측에서 mut 필요, 원본 직접 수정
let mut vec = vec![0, 1, 2];
abs_all_mut(&mut vec);   // vec이 mut이어야 함

// Cow: 불변 데이터도 받을 수 있음, 원본 보존
let vec = vec![0, 1, 2];          // mut 불필요
let mut cow = Cow::from(&vec);
abs_all(&mut cow);
// vec은 불변으로 유지, 다른 곳에서 안전하게 사용 가능
```

## 스마트 포인터 선택 가이드

| 상황 | 사용할 타입 |
|------|-----------|
| 힙 할당, 단일 소유 | `Box<T>` |
| 단일 스레드 공유 소유 | `Rc<T>` |
| 멀티스레드 공유 소유 | `Arc<T>` |
| 조건부 복사 | `Cow<'a, T>` |
| 런타임 가변성 (단일 스레드) | `RefCell<T>` |
| 런타임 가변성 (멀티스레드) | `Mutex<T>` / `RwLock<T>` |
