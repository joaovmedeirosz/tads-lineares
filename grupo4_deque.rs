use std::collections::VecDeque;

pub fn verificar_palindromo(s: &str) -> bool {
    let mut deque: VecDeque<char> = s
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    while deque.len() > 1 {
        if deque.pop_front() != deque.pop_back() {
            return false;
        }
    }
    true
}

pub fn janela_deslizante_max(v: &[i32], k: usize) -> Vec<i32> {
    if v.is_empty() || k == 0 {
        return Vec::new();
    }
    let mut deque: VecDeque<usize> = VecDeque::new();
    let mut resultado = Vec::new();

    for i in 0..v.len() {
        while deque.front().map_or(false, |&front| front + k <= i) {
            deque.pop_front();
        }
        while deque.back().map_or(false, |&back| v[back] <= v[i]) {
            deque.pop_back();
        }
        deque.push_back(i);

        if i >= k - 1 {
            resultado.push(v[*deque.front().unwrap()]);
        }
    }
    resultado
}

pub enum TipoTarefa {
    Urgente,
    Normal,
}

#[derive(Debug, Clone)]
pub struct Tarefa {
    pub descricao: String,
    pub urgente: bool,
}

pub struct FilaTarefas {
    deque: VecDeque<Tarefa>,
}

impl FilaTarefas {
    pub fn new() -> Self {
        FilaTarefas {
            deque: VecDeque::new(),
        }
    }

    pub fn adicionar(&mut self, descricao: String, tipo: TipoTarefa) {
        let tarefa = Tarefa {
            urgente: matches!(tipo, TipoTarefa::Urgente),
            descricao,
        };
        match tipo {
            TipoTarefa::Urgente => self.deque.push_front(tarefa),
            TipoTarefa::Normal => self.deque.push_back(tarefa),
        }
    }

    pub fn processar(&mut self) -> Option<Tarefa> {
        self.deque.pop_front()
    }

    pub fn pendentes(&self) -> usize {
        self.deque.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palindromo() {
        assert!(verificar_palindromo("A man a plan a canal Panama"));
        assert!(verificar_palindromo("racecar"));
        assert!(verificar_palindromo("Was it a car or a cat I saw"));
        assert!(!verificar_palindromo("hello"));
    }

    #[test]
    fn test_janela_deslizante() {
        assert_eq!(
            janela_deslizante_max(&[1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
        assert_eq!(janela_deslizante_max(&[1, -1], 1), vec![1, -1]);
    }

    #[test]
    fn test_fila_tarefas() {
        let mut fila = FilaTarefas::new();
        fila.adicionar("Tarefa normal 1".to_string(), TipoTarefa::Normal);
        fila.adicionar("Tarefa normal 2".to_string(), TipoTarefa::Normal);
        fila.adicionar("URGENTE!".to_string(), TipoTarefa::Urgente);
        let primeira = fila.processar().unwrap();
        assert!(primeira.urgente);
        assert_eq!(primeira.descricao, "URGENTE!");
    }
}