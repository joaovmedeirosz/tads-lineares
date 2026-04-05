use std::collections::VecDeque;

pub struct SimuladorBanco {
    fila: VecDeque<u32>,
    tempo_atual: u32,
    tempos_espera: Vec<u32>,
}

impl SimuladorBanco {
    pub fn new() -> Self {
        SimuladorBanco {
            fila: VecDeque::new(),
            tempo_atual: 0,
            tempos_espera: Vec::new(),
        }
    }

    pub fn cliente_chega(&mut self, tempo_chegada: u32) {
        self.fila.push_back(tempo_chegada);
    }

    pub fn atender(&mut self, tempo_atendimento: u32) -> Option<u32> {
        if let Some(chegada) = self.fila.pop_front() {
            let inicio_atendimento = self.tempo_atual.max(chegada);
            let espera = inicio_atendimento - chegada;
            self.tempo_atual = inicio_atendimento + tempo_atendimento;
            self.tempos_espera.push(espera);
            Some(espera)
        } else {
            None
        }
    }

    pub fn tempo_medio_espera(&self) -> f64 {
        if self.tempos_espera.is_empty() {
            return 0.0;
        }
        let soma: u32 = self.tempos_espera.iter().sum();
        soma as f64 / self.tempos_espera.len() as f64
    }
}

#[derive(Debug, Clone)]
pub struct TrabalhoImpressao {
    pub nome: String,
    pub paginas: u32,
}

pub struct FilaImpressao {
    fila: VecDeque<TrabalhoImpressao>,
    impressos: Vec<String>,
}

impl FilaImpressao {
    pub fn new() -> Self {
        FilaImpressao {
            fila: VecDeque::new(),
            impressos: Vec::new(),
        }
    }

    pub fn adicionar(&mut self, trabalho: TrabalhoImpressao) {
        self.fila.push_back(trabalho);
    }

    pub fn imprimir_proximo(&mut self) -> Option<String> {
        if let Some(t) = self.fila.pop_front() {
            let msg = format!("Imprimindo '{}' ({} págs)", t.nome, t.paginas);
            self.impressos.push(msg.clone());
            Some(msg)
        } else {
            None
        }
    }

    pub fn pendentes(&self) -> usize {
        self.fila.len()
    }

    pub fn log(&self) -> &[String] {
        &self.impressos
    }
}

pub struct FilaCircular<T> {
    buffer: Vec<Option<T>>,
    head: usize,
    tail: usize,
    tamanho: usize,
    capacidade: usize,
}

impl<T: Clone + std::fmt::Debug> FilaCircular<T> {
    pub fn new(capacidade: usize) -> Self {
        FilaCircular {
            buffer: vec![None; capacidade],
            head: 0,
            tail: 0,
            tamanho: 0,
            capacidade,
        }
    }

    pub fn enqueue(&mut self, valor: T) {
        if self.tamanho == self.capacidade {
            self.head = (self.head + 1) % self.capacidade;
            self.tamanho -= 1;
        }
        self.buffer[self.tail] = Some(valor);
        self.tail = (self.tail + 1) % self.capacidade;
        self.tamanho += 1;
    }

    pub fn dequeue(&mut self) -> Option<T> {
        if self.tamanho == 0 {
            return None;
        }
        let valor = self.buffer[self.head].take();
        self.head = (self.head + 1) % self.capacidade;
        self.tamanho -= 1;
        valor
    }

    pub fn len(&self) -> usize {
        self.tamanho
    }

    pub fn is_empty(&self) -> bool {
        self.tamanho == 0
    }

    pub fn is_full(&self) -> bool {
        self.tamanho == self.capacidade
    }
}

#[derive(Debug, Clone)]
pub struct ItemPrioridade<T> {
    pub valor: T,
    pub prioridade: i32,
    pub ordem_insercao: usize,
}

pub struct FilaPrioridade<T> {
    dados: Vec<ItemPrioridade<T>>,
    contador: usize,
}

impl<T: std::fmt::Debug + Clone> FilaPrioridade<T> {
    pub fn new() -> Self {
        FilaPrioridade {
            dados: Vec::new(),
            contador: 0,
        }
    }

    pub fn enqueue(&mut self, valor: T, prioridade: i32) {
        self.dados.push(ItemPrioridade {
            valor,
            prioridade,
            ordem_insercao: self.contador,
        });
        self.contador += 1;
    }

    pub fn dequeue(&mut self) -> Option<T> {
        if self.dados.is_empty() {
            return None;
        }
        let idx = self
            .dados
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                a.prioridade
                    .cmp(&b.prioridade)
                    .then(b.ordem_insercao.cmp(&a.ordem_insercao))
            })
            .map(|(i, _)| i)
            .unwrap();
        Some(self.dados.remove(idx).valor)
    }

    pub fn len(&self) -> usize {
        self.dados.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_banco() {
        let mut sim = SimuladorBanco::new();
        sim.cliente_chega(0);
        sim.cliente_chega(5);
        sim.cliente_chega(10);
        sim.atender(8);
        sim.atender(4);
        sim.atender(3);
        let media = sim.tempo_medio_espera();
        assert!(media >= 0.0);
    }

    #[test]
    fn test_fila_circular_overwrite() {
        let mut fc: FilaCircular<i32> = FilaCircular::new(3);
        fc.enqueue(1);
        fc.enqueue(2);
        fc.enqueue(3);
        assert!(fc.is_full());
        fc.enqueue(4);
        assert_eq!(fc.dequeue(), Some(2));
    }

    #[test]
    fn test_fila_prioridade() {
        let mut fila: FilaPrioridade<&str> = FilaPrioridade::new();
        fila.enqueue("baixa", 1);
        fila.enqueue("alta", 10);
        fila.enqueue("média", 5);
        assert_eq!(fila.dequeue(), Some("alta"));
        assert_eq!(fila.dequeue(), Some("média"));
    }

    #[test]
    fn test_fila_prioridade_fifo() {
        let mut fila: FilaPrioridade<&str> = FilaPrioridade::new();
        fila.enqueue("primeiro", 5);
        fila.enqueue("segundo", 5);
        fila.enqueue("terceiro", 5);
        assert_eq!(fila.dequeue(), Some("primeiro"));
        assert_eq!(fila.dequeue(), Some("segundo"));
    }
}