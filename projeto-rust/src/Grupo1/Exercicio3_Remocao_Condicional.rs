fn main() {
    let original = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let mut resultado: Vec<i32> = Vec::new();

    for &x in &original {
        if x % 2 != 0 {
            resultado.push(x);
        }
    }

    println!("Ímpares: {:?}", resultado);
    // Saída: [1, 3, 5, 7, 9]
}