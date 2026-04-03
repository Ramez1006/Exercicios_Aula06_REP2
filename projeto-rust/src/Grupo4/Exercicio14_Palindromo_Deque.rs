use std::collections::VecDeque;

fn main() {
    let frases = [
        "A man a plan a canal Panama",
        "racecar",
        "hello",
        "Was it a car or a cat I saw",
    ];

    for frase in frases {
        let mut deque: VecDeque<char> = frase
            .chars()
            .filter(|c| c.is_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect();

        let mut ok = true;
        while deque.len() > 1 {
            if deque.pop_front() != deque.pop_back() {
                ok = false;
                break;
            }
        }

        println!("\"{}\" => Palíndromo: {}", frase, ok);
    }
}