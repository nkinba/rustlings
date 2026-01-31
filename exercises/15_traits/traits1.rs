// The trait `AppendBar` has only one function which appends "Bar" to any object
// implementing this trait.
trait AppendBar {
    fn append_bar(self) -> Self;
}

impl AppendBar for String {
    // TODO: Implement `AppendBar` for the type `String`.
    fn append_bar(self) -> Self {
        self + "Bar"
    }
}

fn main() {
    let s = String::from("Foo");
    let s = s.append_bar();
    println!("s: {s}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_foo_bar() {
        /*
          String vs &str 테스트 통과하는 이유?
          String이 PartialEq<str> 트레이트를 구현한다.
          구현 impl 내부적으로, String(&self)와 &str의 내부 바이트를 비교함
          
          Rust는 명시적 타입 변환이 필요하지만, 이렇게 PartialEq 트레이트 구현을 통해 타입 간 비교를 허용하게 할 수 있다.
          !! Deref 강제 변환(coercion)과는 다른 개념임 
           -> Deref는 참조를 자동으로 다른 타입의 참조로 변환하는 기능
               이것도 Deref 트레이트를 구현하기 때문이다 사실은.
          ex) &String -> &str
               &Vec<T> -> &[T]
                &Box<T> -> &T
         */ 
        assert_eq!(String::from("Foo").append_bar(), "FooBar");
    }

    #[test]
    fn is_bar_bar() {
        assert_eq!(String::from("").append_bar().append_bar(), "BarBar");
    }
}
