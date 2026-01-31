// You can use the `use` keyword to bring module paths from modules from
// anywhere and especially from the standard library into your scope.

// TODO: Bring `SystemTime` and `UNIX_EPOCH` from the `std::time` module into
// your scope. Bonus style points if you can do it with one line!
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(n) => println!("1970-01-01 00:00:00 UTC was {} seconds ago!", n.as_secs()),
        Err(e) => panic!("SystemTime before UNIX EPOCH!: {e}"),
    }

    // Expect (권장) -> 에러 사실상 발생 불가능한 경우(동작은 위와 동일)
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");
    println!("1970-01-01 00:00:00 UTC was {} seconds ago!", n.as_secs());

}
