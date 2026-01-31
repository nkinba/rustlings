# Threads

멀티스레드 프로그래밍과 동시성 처리

## thread::spawn 기본
> 관련 문제: `exercises/20_threads/threads1.rs`

`thread::spawn()`은 새 스레드를 생성하고 **즉시 실행**합니다:

```rust
use std::thread;

let handle = thread::spawn(|| {
    println!("Hello from thread!");
});

// JoinHandle을 통해 스레드 완료 대기
handle.join().unwrap();
```

### 핵심 포인트

- `thread::spawn()` 호출 시점에 스레드 **즉시 시작**
- `JoinHandle`은 결과를 수집하기 위한 핸들일 뿐
- `join()`을 호출해야 스레드 완료를 기다림

### JoinHandle의 Result 타입

```rust
let handle: JoinHandle<T> = thread::spawn(|| { ... });
let result: Result<T, Box<dyn Any + Send>> = handle.join();
```

- 성공: `Ok(T)` - 클로저 반환값
- 실패: `Err(Box<dyn Any + Send>)` - **패닉 정보**

왜 `Box<dyn Any + Send>`인가?
- 어떤 타입이든 `panic!()` 매크로로 던질 수 있음
- `Any`: 모든 타입을 담을 수 있는 트레이트 객체
- `Send`: 스레드 간 전송 가능

### 스레드 격리와 패닉 전파

```rust
for i in 0..3 {
    let handle = thread::spawn(move || {
        if i == 0 { panic!("Thread 0 panicked!"); }
        i * 10
    });
    handles.push(handle);
}

// 패닉은 join() 호출 시점에 메인 스레드로 전파
for handle in handles {
    handle.join().unwrap();  // Thread 0의 join에서 panic!
}
```

- 자식 스레드의 패닉은 **해당 스레드만** 종료
- 다른 스레드는 계속 실행됨
- `join().unwrap()` 호출 시 메인 스레드로 패닉 전파

### 클로저 추출 패턴

스레드 클로저가 길어지면 가독성을 위해 추출:

```rust
// 1. 함수로 추출 (권장)
fn worker(id: u32) -> u32 {
    println!("Worker {}", id);
    id * 10
}

thread::spawn(move || worker(id));

// 2. 클로저 팩토리 (상태 캡처 필요 시)
fn make_worker(id: u32) -> impl FnOnce() -> u32 {
    move || {
        println!("Worker {}", id);
        id * 10
    }
}

thread::spawn(make_worker(id));
```

**주의**: 클로저를 루프 밖에서 정의하면 `FnOnce`가 첫 호출에서 소모됨!

## Arc<Mutex<T>> 패턴
> 관련 문제: `exercises/20_threads/threads2.rs`

여러 스레드에서 **공유 가변 상태**를 안전하게 접근:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));

let mut handles = vec![];
for _ in 0..10 {
    let counter = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    });
    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}

println!("Result: {}", *counter.lock().unwrap());
```

### 역할 분담

| 타입 | 역할 |
|------|------|
| `Arc` | 여러 스레드에서 **소유권 공유** |
| `Mutex` | **상호 배제**로 동시 접근 방지 |

### 값 접근 방법

```rust
let status = Arc::new(Mutex::new(JobStatus { jobs_done: 0 }));

// 값 수정
status.lock().unwrap().jobs_done += 1;

// 값 읽기
println!("{}", status.lock().unwrap().jobs_done);
```

`lock()` → `Result<MutexGuard>` → `unwrap()` → 역참조로 내부 값 접근

## mpsc 채널
> 관련 문제: `exercises/20_threads/threads3.rs`

**Multiple Producer, Single Consumer** - 여러 송신자, 하나의 수신자:

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();

// 여러 송신자 생성
let tx1 = tx.clone();
thread::spawn(move || {
    tx1.send("from thread 1").unwrap();
});

let tx2 = tx.clone();
thread::spawn(move || {
    tx2.send("from thread 2").unwrap();
});

// 원본 tx도 사용 가능
drop(tx);  // 또는 move로 다른 스레드에 전달

// 수신
for received in rx {
    println!("{}", received);
}
```

### Sender::clone() vs Arc::clone()

```rust
// Sender::clone() - 독립적인 송신자 생성
let tx2 = tx.clone();  // tx2는 독립적인 Sender

// Arc::clone() - 같은 데이터를 가리키는 참조 카운트 증가
let arc2 = Arc::clone(&arc1);  // arc1, arc2는 같은 데이터 공유
```

**핵심 차이**:
- `Sender::clone()`: 각 클론이 **독립적인 송신 능력** 보유
- `Arc::clone()`: 모든 클론이 **같은 데이터** 공유

채널에서 `Arc`가 불필요한 이유:
- `Sender`는 이미 내부적으로 채널 상태를 공유하도록 설계됨
- `clone()`만으로 여러 스레드에서 사용 가능

### 채널 종료

모든 `Sender`가 drop되면 채널이 닫히고, `rx` 이터레이터가 종료됨:

```rust
drop(tx);  // 마지막 Sender drop
// rx.recv()는 Err 반환, for 루프 종료
```

## unwrap() 사용 관행

Rust 커뮤니티에서 `unwrap()` 사용에 대한 일반적인 관행:

### 허용되는 경우

```rust
// 1. 예제/프로토타입 코드
handle.join().unwrap();

// 2. 논리적으로 실패할 수 없는 경우
let num: i32 = "42".parse().unwrap();  // 리터럴이므로 항상 성공

// 3. 테스트 코드
#[test]
fn test_something() {
    result.unwrap();  // 테스트에서는 패닉이 실패 표시
}
```

### 프로덕션에서 권장

```rust
// 1. expect() - 에러 메시지 제공
mutex.lock().expect("Failed to acquire lock");

// 2. ? 연산자 - 에러 전파
let guard = mutex.lock()?;

// 3. match/if let - 명시적 처리
match mutex.lock() {
    Ok(guard) => { /* 사용 */ }
    Err(e) => { /* 복구 또는 로깅 */ }
}
```

## DST (Dynamically Sized Types)

컴파일 타임에 크기를 알 수 없는 타입:

```rust
// DST 예시
str        // 문자열 슬라이스 (길이 가변)
[T]        // 배열 슬라이스 (길이 가변)
dyn Trait  // 트레이트 객체 (타입 가변)
```

DST는 직접 사용 불가, 포인터를 통해 사용:

```rust
// 잘못된 사용
let s: str = "hello";  // 컴파일 에러!

// 올바른 사용
let s: &str = "hello";           // 참조
let s: Box<str> = "hello".into(); // Box
```

### Fat Pointer

DST 참조는 **fat pointer** (두 개의 포인터 크기):

```rust
// &str, &[T]의 내부 구조
struct FatPointer {
    ptr: *const u8,  // 데이터 포인터
    len: usize,      // 길이
}

// &dyn Trait의 내부 구조
struct TraitObject {
    ptr: *const (),  // 데이터 포인터
    vtable: *const (), // 가상 함수 테이블
}
```

이것이 `Box<dyn Any + Send>`가 스레드 패닉 값을 담을 수 있는 이유입니다.
