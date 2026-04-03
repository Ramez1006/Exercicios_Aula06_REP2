fn main() {
    let frase = "estruturas de dados";
    let letras: Vec<char> = frase.chars()
        .filter(|c| *c != ' ').collect();

    let mut contagem = [0u32; 26];
    for &c in &letras {
        if c.is_ascii_lowercase() {
            contagem[(c as u8 - b'a') as usize] += 1;
        }
    }

    // Exibir resultado
    for i in 0..26 {
        if contagem[i] > 0 {
            let letra = (b'a' + i as u8) as char;
            println!("'{}' => {}", letra, contagem[i]);
        }
    }
}