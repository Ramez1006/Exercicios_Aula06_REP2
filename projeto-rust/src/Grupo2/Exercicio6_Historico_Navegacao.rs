struct Navegador {
    back: Vec<String>,
    forward: Vec<String>,
    atual: Option<String>,
}

impl Navegador {
    fn new() -> Self {
        Navegador { back: Vec::new(), forward: Vec::new(), atual: None }
    }

    fn navegar(&mut self, url: &str) {
        if let Some(p) = self.atual.take() { self.back.push(p); }
        self.forward.clear();
        self.atual = Some(url.to_string());
    }

    fn voltar(&mut self) {
        if let Some(ant) = self.back.pop() {
            if let Some(p) = self.atual.take() { self.forward.push(p); }
            self.atual = Some(ant);
        }
    }
}

fn main() {
    let mut nav = Navegador::new();

    nav.navegar("google.com");
    nav.navegar("rust-lang.org");
    nav.navegar("github.com");

    println!("Atual: {:?}", nav.atual);         // github.com

    nav.voltar();
    println!("Após voltar: {:?}", nav.atual);   // rust-lang.org

    nav.voltar();
    println!("Após voltar: {:?}", nav.atual);   // google.com
}