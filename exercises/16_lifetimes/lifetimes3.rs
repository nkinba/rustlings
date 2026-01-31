// Lifetimes are also needed when structs hold references.

// TODO: Fix the compiler errors about the struct.
/*
    &str은 기본적으로 'static 이지만,
    Rust Deref에 의해 "George Orwell" 이 아닌,
    let author_name = &String::from("George Orwell")
    > 위 변수를 assign할 수 있다.

    그러나 수명은 변수가 선언된 스코프에 묶이기에, 해당 참조에 대해 
    'a 와 같이 수명에 대한 선언이 필요하다.
    당연히 &str은 어떤 'a보다 길기에 문제 없이 assign 됨.

*/
struct Book<'a> {
    author: &'a str,
    title: &'a str,
}

fn main() {
    let book = Book {
        author: "George Orwell",
        title: "1984",
    };

    println!("{} by {}", book.title, book.author);
}
