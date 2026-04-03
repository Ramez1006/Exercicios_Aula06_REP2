struct Item { prioridade: i32, ordem: usize, valor: String }

fn dequeue(itens: &mut Vec<Item>) -> Option<String> {
    if itens.is_empty() { return None; }
    let mut melhor = 0;
    for i in 1..itens.len() {
        let (a, b) = (&itens[i], &itens[melhor]);
        if a.prioridade > b.prioridade
           || (a.prioridade == b.prioridade && a.ordem < b.ordem)
        { melhor = i; }
    }
    Some(itens.remove(melhor).valor)
}

fn main() {
    let mut itens = vec![
        Item { prioridade: 1, ordem: 0, valor: "Tarefa D".to_string() },
        Item { prioridade: 3, ordem: 1, valor: "Tarefa A".to_string() },
        Item { prioridade: 2, ordem: 2, valor: "Tarefa C".to_string() },
        Item { prioridade: 3, ordem: 3, valor: "Tarefa B".to_string() },
    ];

    while let Some(val) = dequeue(&mut itens) {
        println!("Processando: {}", val);
    }
    // Saída: Tarefa A, Tarefa B, Tarefa C, Tarefa D
}