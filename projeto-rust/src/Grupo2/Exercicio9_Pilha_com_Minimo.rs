struct StackMin {
    dados: Vec<i32>,
    mins: Vec<i32>,
}

impl StackMin {
    fn new() -> Self {
        StackMin { dados: Vec::new(), mins: Vec::new() }
    }

    fn push(&mut self, v: i32) {
        self.dados.push(v);
        let novo_min = self.mins.last().map_or(v, |&m| m.min(v));
        self.mins.push(novo_min);
    }

    fn pop(&mut self) -> Option<i32> {
        self.mins.pop();
        self.dados.pop()
    }

    fn min(&self) -> Option<i32> {
        self.mins.last().copied()
    }
}

fn main() {
    let mut s = StackMin::new();

    s.push(5);
    s.push(3);
    s.push(7);
    s.push(1);
    s.push(4);

    println!("Mínimo: {:?}", s.min());  // 1

    s.pop();
    println!("Após pop, mínimo: {:?}", s.min());  // 1

    s.pop();
    println!("Após pop, mínimo: {:?}", s.min());  // 3

    s.pop();
    println!("Após pop, mínimo: {:?}", s.min());  // 3

    s.pop();
    println!("Após pop, mínimo: {:?}", s.min());  // 5
}