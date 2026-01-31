// In this exercise, you'll learn some of the unique advantages that iterators
// can offer.

// TODO: Complete the `capitalize_first` function.
// "hello" -> "Hello"
fn capitalize_first(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            // 1. chars.as_str // 이터레이터가 소비 안 한 나머지 문자열 슬라이스
            /*
                to_ascii_uppercase vs to_uppercase
                
                - to_uppercase는 ascii 대신 유니코드전체를 지원하며,
                ToUppercase 타입을 반환하고 상대적으로 느리다.
             */

            // 언더바는 사용하지 않음을 컴파일러에게 알림
            // 그냥 언더바만 변수명으로 사용하면 즉시 값을 drop함을 의미.
            // 즉 사용할 수 없음.
            let _ans1 = first.to_ascii_uppercase().to_string() + chars.as_str();

            // 2. collect
            /*
                [문제!!] 이걸 타입명시하지 않고 리턴하지 않으면 에러가 발생한다.
                반환할 경우 함수 시그너치에서 반환타입인 String과 결부하여
                컴파일러가 추론이 가능한데, 아닐 경우 불가능함

                이건 다 collect가 여러 타입으로 수집이 가능하기 때문이다.
                String, Vec<Char>
                
                터보피쉬나 변수타입을 명시해주자.
             */
            let _ans2 = first.to_uppercase().chain(chars.clone()).collect::<Vec<char>>();

            // 3. format 매크로
            let ans3 = format!("{}{}", first.to_uppercase(), chars.as_str());
            
            /*
                &str vs Chars
                슬라이스는 바이트 인덱싱 시에 위험하다(UTF8 때문)
                ex) let s = "한글hello";
                s[0..2]는 한글이 아님.
                대신 Chars는 유니코드 문자 단위로 처리해주는 이터레이터를 사용하기 때문에
                next() 호출 시 글자가 깨지지 않음.
             */
            ans3
        },
    }
}

// TODO: Apply the `capitalize_first` function to a slice of string slices.
// Return a vector of strings.
// ["hello", "world"] -> ["Hello", "World"]
fn capitalize_words_vector(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| capitalize_first(word)).collect()
}

// TODO: Apply the `capitalize_first` function again to a slice of string
// slices. Return a single string.
// ["hello", " ", "world"] -> "Hello World"
fn capitalize_words_string(words: &[&str]) -> String {
    words.iter().map(|word| capitalize_first(word)).collect()
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success() {
        assert_eq!(capitalize_first("hello"), "Hello");
    }

    #[test]
    fn test_empty() {
        assert_eq!(capitalize_first(""), "");
    }

    #[test]
    fn test_iterate_string_vec() {
        let words = vec!["hello", "world"];
        assert_eq!(capitalize_words_vector(&words), ["Hello", "World"]);
    }

    #[test]
    fn test_iterate_into_string() {
        let words = vec!["hello", " ", "world"];
        assert_eq!(capitalize_words_string(&words), "Hello World");
    }
}
