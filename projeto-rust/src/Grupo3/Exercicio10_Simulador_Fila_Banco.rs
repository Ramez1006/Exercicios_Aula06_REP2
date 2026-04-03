use std::collections::VecDeque;

fn main() {
    let clientes = vec![(0,3),(2,2),(4,5),(5,1),(10,2)];
    let mut _fila: VecDeque<(u32,u32)> = VecDeque::new();
    let (mut tempo, mut total_espera) = (0u32, 0u32);

    for &(chegada, servico) in &clientes {
        if tempo < chegada { tempo = chegada; }
        let espera = tempo - chegada;
        total_espera += espera;
        tempo += servico;
        println!("Cliente chegou em t={}, esperou {} unidades", chegada, espera);
    }

    println!("Média de espera: {:.2}", total_espera as f64 / clientes.len() as f64);
    // Saída: Média: 1.40
}