use std::collections::VecDeque;

fn processar_em_lotes(fila: &mut VecDeque<i32>, tam: usize) {
    let mut n = 1;
    while !fila.is_empty() {
        let mut lote = Vec::with_capacity(tam);
        for _ in 0..tam {
            match fila.pop_front() {
                Some(v) => lote.push(v),
                None    => break,
            }
        }
        println!("Lote {}: {:?}", n, lote);
        n += 1;
    }
}

fn main() {
    // (a) Ctrl+Z em editor      → PILHA  (LIFO)
    // (b) Pedidos de restaurante → FILA   (FIFO)
    // (c) Tags HTML             → PILHA  (empilha/desempilha)
    // (d) BFS em diretórios     → FILA   (nível a nível)
    // (e) Palíndromo de palavras → DEQUE  (compara extremidades)
    println!("=== Classificações ===");
    println!("(a) Ctrl+Z          -> PILHA");
    println!("(b) Pedidos         -> FILA");
    println!("(c) Tags HTML       -> PILHA");
    println!("(d) BFS diretórios  -> FILA");
    println!("(e) Palíndromo      -> DEQUE");

    println!("\n=== Processamento em Lotes ===");
    let mut fila: VecDeque<i32> = (1..=11).collect();
    processar_em_lotes(&mut fila, 3);
    // Lote 1: [1,2,3] | Lote 2: [4,5,6] | Lote 3: [7,8,9] | Lote 4: [10,11]
}