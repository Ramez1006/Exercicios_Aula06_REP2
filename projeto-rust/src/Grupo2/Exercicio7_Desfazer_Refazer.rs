struct Editor {
    estado: String,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl Editor {
    fn new() -> Self {
        Editor { estado: String::new(), undo: Vec::new(), redo: Vec::new() }
    }

    fn digitar(&mut self, txt: &str) {
        self.undo.push(self.estado.clone());
        self.redo.clear();
        self.estado.push_str(txt);
    }

    fn desfazer(&mut self) {
        if let Some(ant) = self.undo.pop() {
            self.redo.push(self.estado.clone());
            self.estado = ant;
        }
    }
}

fn main() {
    let mut editor = Editor::new();

    editor.digitar("Olá");
    editor.digitar(", mundo");
    println!("Estado: {}", editor.estado);      // Olá, mundo

    editor.desfazer();
    println!("Após desfazer: {}", editor.estado); // Olá

    editor.desfazer();
    println!("Após desfazer: {}", editor.estado); // (vazio)
}