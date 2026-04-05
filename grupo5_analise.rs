
use std::collections::VecDeque;
use std::time::Instant;


pub struct ResultadoBenchmark {
    pub nome: String,
    pub tempo_enqueue_us: u128, 
    pub tempo_dequeue_us: u128,
    pub total_us: u128,
}


pub fn benchmark_vec_ingenuo(n: usize) -> ResultadoBenchmark {
    let mut fila: Vec<i32> = Vec::new();

    let t0 = Instant::now();
    for i in 0..n as i32 {
        fila.push(i); 
    }
    let tempo_enqueue = t0.elapsed().as_micros();

    let t1 = Instant::now();
    while !fila.is_empty() {
        fila.remove(0); 
    }
    let tempo_dequeue = t1.elapsed().as_micros();

    ResultadoBenchmark {
        nome: "Vec ingênuo".to_string(),
        tempo_enqueue_us: tempo_enqueue,
        tempo_dequeue_us: tempo_dequeue,
        total_us: tempo_enqueue + tempo_dequeue,
    }
}


pub fn benchmark_vecdeque(n: usize) -> ResultadoBenchmark {
    let mut fila: VecDeque<i32> = VecDeque::new();

    let t0 = Instant::now();
    for i in 0..n as i32 {
        fila.push_back(i); 
    }
    let tempo_enqueue = t0.elapsed().as_micros();

    let t1 = Instant::now();
    while !fila.is_empty() {
        fila.pop_front(); 
    }
    let tempo_dequeue = t1.elapsed().as_micros();

    ResultadoBenchmark {
        nome: "VecDeque".to_string(),
        tempo_enqueue_us: tempo_enqueue,
        tempo_dequeue_us: tempo_dequeue,
        total_us: tempo_enqueue + tempo_dequeue,
    }
}


use crate::exercises::grupo3_fila::FilaCircular;

pub fn benchmark_fila_circular(n: usize) -> ResultadoBenchmark {
    
    let mut fila: FilaCircular<i32> = FilaCircular::new(n);

    let t0 = Instant::now();
    for i in 0..n as i32 {
        fila.enqueue(i); 
    }
    let tempo_enqueue = t0.elapsed().as_micros();

    let t1 = Instant::now();
    while !fila.is_empty() {
        fila.dequeue(); 
    }
    let tempo_dequeue = t1.elapsed().as_micros();

    ResultadoBenchmark {
        nome: "Fila Circular".to_string(),
        tempo_enqueue_us: tempo_enqueue,
        tempo_dequeue_us: tempo_dequeue,
        total_us: tempo_enqueue + tempo_dequeue,
    }
}

pub fn executar_benchmarks(n: usize) -> Vec<ResultadoBenchmark> {
    vec![
        benchmark_vec_ingenuo(n),
        benchmark_vecdeque(n),
        benchmark_fila_circular(n),
    ]
}


pub const ANALISE_TADS: &[(&str, &str, &str)] = &[
    (
        "(a) Ctrl+Z de um editor",
        "Pilha (Stack)",
        "Desfazer empilha estados; Ctrl+Z desempilha o último. LIFO é exatamente o comportamento desejado. Ctrl+Y (refazer) usa uma segunda pilha.",
    ),
    (
        "(b) Pedidos de restaurante em ordem",
        "Fila (Queue)",
        "Pedidos chegam em sequência e devem ser atendidos na mesma ordem (FIFO). VecDeque oferece enqueue/dequeue O(1) amortizado.",
    ),
    (
        "(c) Tags HTML bem formadas",
        "Pilha (Stack)",
        "Ao encontrar <tag>, empilha. Ao encontrar </tag>, desempilha e verifica correspondência. Mesmo algoritmo de verificação de balanceamento.",
    ),
    (
        "(d) Navegar diretórios em largura (BFS)",
        "Fila (Queue)",
        "BFS processa nós nível a nível: enfileira filhos e desenfila para processar. Fila garante que todos do nível N são visitados antes do N+1.",
    ),
    (
        "(e) Palíndromo de palavras",
        "Deque",
        "Compara simultaneamente da frente e do fundo sem copiar. pop_front e pop_back O(1) em VecDeque tornam o algoritmo O(n) elegante.",
    ),
];


pub fn processar_em_lotes<T: std::fmt::Debug>(
    fila: &mut VecDeque<T>,
    tamanho_lote: usize,
) -> Vec<Vec<String>> {
    let mut lotes = Vec::new();
    while !fila.is_empty() {
        let mut lote = Vec::new();
       
        for _ in 0..tamanho_lote {
            match fila.pop_front() {
                Some(item) => lote.push(format!("{:?}", item)),
                None => break,
            }
        }
        if !lote.is_empty() {
            lotes.push(lote);
        }
    }
    lotes
}


#[derive(Debug, Clone)]
pub struct Processo {
    pub id: usize,
    pub nome: String,
    pub tempo_restante: u32,
    pub tempo_conclusao: Option<u32>,
}

pub struct RoundRobin {
    fila: VecDeque<Processo>,
    quantum: u32,
    tempo_atual: u32,
    concluidos: Vec<Processo>,
}

impl RoundRobin {
    pub fn new(quantum: u32) -> Self {
        RoundRobin {
            fila: VecDeque::new(),
            quantum,
            tempo_atual: 0,
            concluidos: Vec::new(),
        }
    }

   
    pub fn adicionar_processo(&mut self, id: usize, nome: String, tempo: u32) {
        self.fila.push_back(Processo {
            id,
            nome,
            tempo_restante: tempo,
            tempo_conclusao: None,
        });
    }

    
    pub fn executar(&mut self) -> Vec<(String, u32)> {
        while let Some(mut proc) = self.fila.pop_front() {
            let fatia = proc.tempo_restante.min(self.quantum);
            self.tempo_atual += fatia;
            proc.tempo_restante -= fatia;

            if proc.tempo_restante == 0 {
                proc.tempo_conclusao = Some(self.tempo_atual);
                self.concluidos.push(proc);
            } else {
               
                self.fila.push_back(proc);
            }
        }

        
        self.concluidos.sort_by_key(|p| p.id);
        self.concluidos
            .iter()
            .map(|p| {
                (
                    p.nome.clone(),
                    p.tempo_conclusao.unwrap_or(self.tempo_atual),
                )
            })
            .collect()
    }

    pub fn tempo_total(&self) -> u32 {
        self.tempo_atual
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_processar_em_lotes() {
        let mut fila: VecDeque<i32> = (1..=7).collect();
        let lotes = processar_em_lotes(&mut fila, 3);
        assert_eq!(lotes.len(), 3);
        assert_eq!(lotes[0].len(), 3);
        assert_eq!(lotes[2].len(), 1);
    }

    #[test]
    fn test_round_robin() {
        let mut rr = RoundRobin::new(4);
        rr.adicionar_processo(1, "P1".to_string(), 10);
        rr.adicionar_processo(2, "P2".to_string(), 5);
        rr.adicionar_processo(3, "P3".to_string(), 8);
        let resultados = rr.executar();
        assert_eq!(resultados.len(), 3);
        
        for (nome, tempo) in &resultados {
            assert!(*tempo > 0, "{} não concluiu", nome);
        }
    }

    #[test]
    fn test_benchmarks_executam() {
        
        let resultados = executar_benchmarks(100);
        assert_eq!(resultados.len(), 3);
        for r in &resultados {
            assert!(r.total_us >= 0);
        }
    }
}
