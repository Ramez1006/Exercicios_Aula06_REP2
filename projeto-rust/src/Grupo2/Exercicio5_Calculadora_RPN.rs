fn main() {
    let mut pilha: Vec<f64> = Vec::new();

    for token in "3 4 + 2 *".split_whitespace() {
        match token {
            "+" | "-" | "*" | "/" => {
                let b = pilha.pop().unwrap();
                let a = pilha.pop().unwrap();
                pilha.push(match token {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => a / b,
                    _   => unreachable!(),
                });
            }
            num => pilha.push(num.parse().unwrap()),
        }
    }

    println!("Resultado RPN: {}", pilha.pop().unwrap());
    // Saída: 14
}