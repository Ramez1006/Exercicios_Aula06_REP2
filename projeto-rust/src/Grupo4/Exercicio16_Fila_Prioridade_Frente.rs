use std::collections::VecDeque;

fn main() {
    let mut deque: VecDeque<&str> = VecDeque::new();

    deque.push_back("Tarefa normal 1");
    deque.push_back("Tarefa normal 2");
    deque.push_front("URGENTE: Bug crítico");
    deque.push_front("URGENTE: Deploy falhou");

    println!("Ordem de processamento:");
    while let Some(tarefa) = deque.pop_front() {
        println!("-> {}", tarefa);
    }
    // Saída:
    // -> URGENTE: Deploy falhou
    // -> URGENTE: Bug crítico
    // -> Tarefa normal 1
    // -> Tarefa normal 2
}