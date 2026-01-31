// The Rust compiler needs to know how to check whether supplied references are
// valid, so that it can let the programmer know if a reference is at risk of
// going out of scope before it is used. Remember, references are borrows and do
// not own their own data. What if their owner goes out of scope?

// TODO: Fix the compiler error by updating the function signature.
/*
    수명은 참조(&)의 속성이기 때문에 &뒤에 붙는다. &'a str
    ['a 수명을 가진 str에 대한 참조]

    &str // 생략(컴파일러 추론)
    &'a str // 명시
    &'static str // static 수명

    소유 타입에는 수명이 필요없음
    ex) String , 그러나 &String에는 필요하다(생략가능)
*/
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { // 'a: x, y 중 더 짧은 수명
    if x.len() > y.len() {
        x
    } else {
        y
    }

    /*
        함수 호출 시점에는 참조가 유효하지만!
        반환된 &str의 사용 시점이 문제다. 그래서 수명주기를 명시해야 함
        만약 x, y가 longest의 인자로 특정 block에서 호출되어 결과값을 
        z라는 변수에 assign,
        하지만 block 밖에서 변수 사용 시 이는 dangling pointer가 됨
     */
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("abcd", "123"), "abcd");
        assert_eq!(longest("abc", "1234"), "1234");
    }
}
