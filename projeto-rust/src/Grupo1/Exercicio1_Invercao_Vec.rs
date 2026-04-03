fn main() {
    let mut original = vec![1, 2, 3, 4, 5];
    let mut aux: Vec<i32> = Vec::new();
 

    while let Some(v) = original.pop() {
        aux.push(v);
    }
 
    while let Some(v) = aux.pop() {
        original.push(v);
    }
 
    println!("Vetor invertido: {:?}", original);
    // Saída: [5, 4, 3, 2, 1]
}