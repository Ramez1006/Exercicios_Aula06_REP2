use std::collections::VecDeque;

struct FilaCircular {
    buffer: VecDeque<String>,
    capacidade: usize,
}

impl FilaCircular {
    fn new(capacidade: usize) -> Self {
        FilaCircular { buffer: VecDeque::new(), capacidade }
    }

    fn enqueue(&mut self, msg: String) {
        if self.buffer.len() == self.capacidade {
            self.buffer.pop_front();
        }
        self.buffer.push_back(msg);
    }

    fn dequeue(&mut self) -> Option<String> {
        self.buffer.pop_front()
    }
}

fn main() {
    let mut fila = FilaCircular::new(3);

    fila.enqueue("msg1".to_string());
    fila.enqueue("msg2".to_string());
    fila.enqueue("msg3".to_string());
    fila.enqueue("msg4".to_string()); // descarta msg1

    while let Some(msg) = fila.dequeue() {
        println!("Recebido: {}", msg);
    }
    // Saída: msg2, msg3, msg4
}