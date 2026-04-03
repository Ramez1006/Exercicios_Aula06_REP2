fn balanceado(expr: &str) -> bool {
    let mut pilha: Vec<char> = Vec::new();

    for c in expr.chars() {
        match c {
            '(' | '[' | '{' => pilha.push(c),
            ')' => if pilha.pop() != Some('(') { return false; },
            ']' => if pilha.pop() != Some('[') { return false; },
            '}' => if pilha.pop() != Some('{') { return false; },
            _ => {}
        }
    }

    pilha.is_empty()
}

fn main() {
    let testes = [
        ("{[()]}", true),
        ("([)]",   false),
        ("((()))", true),
        ("{[}",    false),
        ("",       true),
    ];

    for (expr, esperado) in testes {
        let resultado = balanceado(expr);
        println!("{:?} => {} (esperado: {})", expr, resultado, esperado);
    }
}