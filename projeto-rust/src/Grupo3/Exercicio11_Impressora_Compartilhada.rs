use std::collections::VecDeque;

fn main() {
    let trabalhos = vec![
        ("Relatório", 5u32), ("Foto", 1),
        ("Manual", 20),      ("Carta", 2),
    ];
    let mut fila: VecDeque<(&str, u32)> = trabalhos.into_iter().collect();

    while let Some((nome, pags)) = fila.pop_front() {
        println!("Imprimindo \"{}\" ({} págs)", nome, pags);
    }
}