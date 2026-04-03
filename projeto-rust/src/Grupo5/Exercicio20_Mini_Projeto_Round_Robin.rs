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

    while let Some(mut p) = fila.pop_front() {
        let exec = p.restante.min(quantum);
        tempo += exec;
        p.restante -= exec;

        if p.restante == 0 {
            println!("{} concluído em t={}", p.nome, tempo);
        } else {
            fila.push_back(p);
        }
    }
    // P2 concluído em t=7
    // P1 concluído em t=10
    // P3 concluído em t=16
}