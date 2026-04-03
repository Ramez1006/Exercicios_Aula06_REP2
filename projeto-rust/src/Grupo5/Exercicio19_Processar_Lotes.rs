use std::collections::VecDeque;

struct Processo {
    nome: &'static str,
    restante: u32,
}

fn main() {
    let quantum = 2u32;
    let mut fila: VecDeque<Processo> = VecDeque::from(vec![
        Processo { nome: "P1", restante: 5 },
        Processo { nome: "P2", restante: 3 },
        Processo { nome: "P3", restante: 8 },
    ]);
    let mut tempo = 0u32;

    println!("=== Round-Robin (quantum={}) ===", quantum);
    while let Some(mut p) = fila.pop_front() {
        let exec = p.restante.min(quantum);
        tempo += exec;
        p.restante -= exec;

        if p.restante == 0 {
            println!("{} concluído em t={}", p.nome, tempo);
        } else {
            println!("{} executou {}u, restante={}, recolocado na fila", p.nome, exec, p.restante);
            fila.push_back(p);
        }
    }
    println!("Tempo total: {}", tempo);
    // P1: t=10 | P2: t=7 | P3: t=16
}