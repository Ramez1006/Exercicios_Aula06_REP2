fn main() {
    let a = vec![1, 3, 5, 7];
    let b = vec![2, 4, 6, 8, 10];
    let mut resultado = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    while i < a.len() && j < b.len() {
        if a[i] <= b[j] { resultado.push(a[i]); i += 1; }
        else             { resultado.push(b[j]); j += 1; }
    }
    resultado.extend_from_slice(&a[i..]);
    resultado.extend_from_slice(&b[j..]);

    println!("Mesclado: {:?}", resultado);
    // Saída: [1, 2, 3, 4, 5, 6, 7, 8, 10]
}