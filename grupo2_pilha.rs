pub fn avaliar_rpn(expressao: &str) -> Result<f64, String> {
    let mut pilha: Vec<f64> = Vec::new();
    for token in expressao.split_whitespace() {
        match token {
            "+" | "-" | "*" | "/" => {
                let b = pilha.pop().ok_or("pilha vazia")?;
                let a = pilha.pop().ok_or("pilha vazia")?;
                let resultado = match token {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => {
                        if b == 0.0 {
                            return Err("divisão por zero".to_string());
                        }
                        a / b
                    }
                    _ => unreachable!(),
                };
                pilha.push(resultado);
            }
            num => {
                let n = num.parse::<f64>().map_err(|_| format!("token inválido: {}", num))?;
                pilha.push(n);
            }
        }
    }
    if pilha.len() != 1 {
        return Err(format!("expressão inválida, {} valores sobraram", pilha.len()));
    }
    Ok(pilha[0])
}

pub struct Navegador {
    historico_back: Vec<String>,
    historico_forward: Vec<String>,
    pagina_atual: Option<String>,
}

impl Navegador {
    pub fn new() -> Self {
        Navegador {
            historico_back: Vec::new(),
            historico_forward: Vec::new(),
            pagina_atual: None,
        }
    }

    pub fn visitar(&mut self, url: String) {
        if let Some(atual) = self.pagina_atual.take() {
            self.historico_back.push(atual);
        }
        self.historico_forward.clear();
        self.pagina_atual = Some(url);
    }

    pub fn voltar(&mut self) -> Option<&str> {
        if let Some(anterior) = self.historico_back.pop() {
            if let Some(atual) = self.pagina_atual.take() {
                self.historico_forward.push(atual);
            }
            self.pagina_atual = Some(anterior);
        }
        self.pagina_atual.as_deref()
    }

    pub fn avancar(&mut self) -> Option<&str> {
        if let Some(proximo) = self.historico_forward.pop() {
            if let Some(atual) = self.pagina_atual.take() {
                self.historico_back.push(atual);
            }
            self.pagina_atual = Some(proximo);
        }
        self.pagina_atual.as_deref()
    }

    pub fn atual(&self) -> Option<&str> {
        self.pagina_atual.as_deref()
    }
}

pub struct Editor {
    conteudo: String,
    pilha_desfazer: Vec<String>,
    pilha_refazer: Vec<String>,
}

impl Editor {
    pub fn new() -> Self {
        Editor {
            conteudo: String::new(),
            pilha_desfazer: Vec::new(),
            pilha_refazer: Vec::new(),
        }
    }

    pub fn digitar(&mut self, texto: &str) {
        self.pilha_desfazer.push(self.conteudo.clone());
        self.pilha_refazer.clear();
        self.conteudo.push_str(texto);
    }

    pub fn desfazer(&mut self) -> bool {
        if let Some(estado_anterior) = self.pilha_desfazer.pop() {
            self.pilha_refazer.push(self.conteudo.clone());
            self.conteudo = estado_anterior;
            true
        } else {
            false
        }
    }

    pub fn refazer(&mut self) -> bool {
        if let Some(estado_futuro) = self.pilha_refazer.pop() {
            self.pilha_desfazer.push(self.conteudo.clone());
            self.conteudo = estado_futuro;
            true
        } else {
            false
        }
    }

    pub fn conteudo(&self) -> &str {
        &self.conteudo
    }
}

pub fn verificar_balanceamento(expressao: &str) -> bool {
    let mut pilha: Vec<char> = Vec::new();
    for c in expressao.chars() {
        match c {
            '(' | '[' | '{' => pilha.push(c),
            ')' => {
                if pilha.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if pilha.pop() != Some('[') {
                    return false;
                }
            }
            '}' => {
                if pilha.pop() != Some('{') {
                    return false;
                }
            }
            _ => {}
        }
    }
    pilha.is_empty()
}

pub struct PilhaMin {
    dados: Vec<i32>,
    minimos: Vec<i32>,
}

impl PilhaMin {
    pub fn new() -> Self {
        PilhaMin {
            dados: Vec::new(),
            minimos: Vec::new(),
        }
    }

    pub fn push(&mut self, valor: i32) {
        self.dados.push(valor);
        let novo_min = match self.minimos.last() {
            Some(&m) => m.min(valor),
            None => valor,
        };
        self.minimos.push(novo_min);
    }

    pub fn pop(&mut self) -> Option<i32> {
        self.minimos.pop();
        self.dados.pop()
    }

    pub fn min(&self) -> Option<i32> {
        self.minimos.last().copied()
    }

    pub fn topo(&self) -> Option<i32> {
        self.dados.last().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rpn() {
        assert_eq!(avaliar_rpn("3 4 + 2 *").unwrap(), 14.0);
        assert_eq!(avaliar_rpn("5 1 2 + 4 * + 3 -").unwrap(), 14.0);
    }

    #[test]
    fn test_navegador() {
        let mut nav = Navegador::new();
        nav.visitar("google.com".to_string());
        nav.visitar("rust-lang.org".to_string());
        assert_eq!(nav.voltar(), Some("google.com"));
        assert_eq!(nav.avancar(), Some("rust-lang.org"));
    }

    #[test]
    fn test_editor() {
        let mut ed = Editor::new();
        ed.digitar("Olá ");
        ed.digitar("Mundo");
        assert_eq!(ed.conteudo(), "Olá Mundo");
        ed.desfazer();
        assert_eq!(ed.conteudo(), "Olá ");
        ed.refazer();
        assert_eq!(ed.conteudo(), "Olá Mundo");
    }

    #[test]
    fn test_balanceamento() {
        assert!(verificar_balanceamento("{[()]}"));
        assert!(!verificar_balanceamento("([)]"));
        assert!(!verificar_balanceamento("((("));
        assert!(verificar_balanceamento(""));
    }

    #[test]
    fn test_pilha_min() {
        let mut p = PilhaMin::new();
        p.push(5);
        p.push(3);
        p.push(7);
        p.push(2);
        assert_eq!(p.min(), Some(2));
        p.pop();
        assert_eq!(p.min(), Some(3));
        p.pop();
        assert_eq!(p.min(), Some(3));
    }
}