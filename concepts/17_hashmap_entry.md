# HashMap Entry API

HashMap의 Entry API와 관련 패턴.

## Entry API 기본
> 관련 문제: `exercises/11_hashmaps/hashmaps2.rs`, `exercises/11_hashmaps/hashmaps3.rs`

키가 있으면 수정, 없으면 삽입하는 패턴을 효율적으로 처리합니다.

### contains_key vs entry 소유권

```rust
// contains_key: 참조만 받음
fn contains_key<Q>(&self, k: &Q) -> bool

// entry: 소유권을 가져감
fn entry(&mut self, key: K) -> Entry<'_, K, V>
```

| 메서드 | 키의 운명 | 이유 |
|--------|-----------|------|
| `contains_key(&k)` | 키를 사용하지 않음 | 존재 여부만 확인 |
| `entry(k)` | 키가 move될 수 있음 | 삽입이 필요할 수 있음 |

```rust
// contains_key: 확인만 하고 key는 그대로 유지
if !map.contains_key(&key) {
    map.insert(key, value);  // 여기서 key가 move됨
}

// entry: 처음부터 key의 소유권을 가져감
map.entry(key).or_insert(value);
//        ^^^ 여기서 이미 move됨
```

## or_insert vs or_insert_with

### 차이점: 값의 평가 시점

```rust
// or_insert: 값이 항상 평가됨
map.entry(key).or_insert(expensive_calculation());
//                       ^^^^^^^^^^^^^^^^^^^^^^ 항상 실행

// or_insert_with: 키가 없을 때만 클로저 실행
map.entry(key).or_insert_with(|| expensive_calculation());
//                            ^^^^^^^^^^^^^^^^^^^^^^^^^ 필요할 때만 실행
```

| 메서드 | 삽입 | 값 평가 |
|--------|------|---------|
| `or_insert(v)` | 키 없을 때만 | **항상** |
| `or_insert_with(f)` | 키 없을 때만 | **키 없을 때만** |

### Lazy Evaluation의 트레이드오프

`or_insert_with`는 성능상 유리하지만, **버그 발견이 지연**될 수 있습니다:

```rust
// or_insert: 파일 없으면 항상 즉시 실패 (Fail Fast)
map.entry(key).or_insert(File::open("config.txt")?);

// or_insert_with: 키가 없는 상황이 발생해야만 실패
map.entry(key).or_insert_with(|| File::open("config.txt").unwrap());
// 테스트에서 키가 항상 있으면 버그가 숨겨질 수 있음!
```

## or_default

`#[derive(Default)]`와 함께 사용하면 간결해집니다:

```rust
#[derive(Default)]
struct TeamScores {
    goals_scored: u8,     // Default: 0
    goals_conceded: u8,   // Default: 0
}

// and_modify + or_insert (중복 있음)
scores.entry(team_name)
    .and_modify(|t| {
        t.goals_scored += score;
        t.goals_conceded += conceded;
    })
    .or_insert(TeamScores {
        goals_scored: score,
        goals_conceded: conceded
    });

// or_default로 간결하게 (권장)
let team = scores.entry(team_name).or_default();
team.goals_scored += score;
team.goals_conceded += conceded;
```

`or_default()`는 `or_insert_with(Default::default)`의 축약형입니다.

## and_modify 패턴

키가 **이미 존재할 때** 수정하는 패턴:

```rust
scores.entry(team_name)
    .and_modify(|team| {
        team.goals_scored += score;
    })
    .or_insert(TeamScores { goals_scored: score, goals_conceded: 0 });
```

## Entry 직접 매칭

에러 전파(`?`)가 필요한 경우 Entry를 직접 매칭합니다:

```rust
use std::collections::hash_map::Entry;

match map.entry(key) {
    Entry::Occupied(e) => e.into_mut(),
    Entry::Vacant(e) => {
        let file = File::open("config.txt")?;  // 에러 전파 가능
        e.insert(file)
    }
}
```

## unwrap_or vs unwrap_or_else

같은 패턴이 `Result`/`Option`에도 적용됩니다:

```rust
// unwrap_or: 기본값이 항상 평가됨
file_result.unwrap_or(File::open("default.txt").unwrap())

// unwrap_or_else: 에러일 때만 클로저 실행
file_result.unwrap_or_else(|e| {
    eprintln!("Error: {e}");
    File::open("default.txt").unwrap()
})
```

| 메서드 | 기본값 평가 |
|--------|-------------|
| `unwrap_or(v)` | **항상** |
| `unwrap_or_else(f)` | **Err/None일 때만** |

## 일관된 패턴

Rust 표준 라이브러리에서 이 패턴이 일관되게 적용됩니다:

| 즉시 평가 | 지연 평가 (lazy) |
|-----------|------------------|
| `or` | `or_else` |
| `unwrap_or` | `unwrap_or_else` |
| `or_insert` | `or_insert_with` |
| `get_or_insert` | `get_or_insert_with` |
