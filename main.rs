mod exercises;

use std::collections::VecDeque;

use exercises::grupo1_vec::*;
use exercises::grupo2_pilha::*;
use exercises::grupo3_fila::*;
use exercises::grupo4_deque::*;
use exercises::grupo5_analise::*;

fn separador(titulo: &str) {
    println!("\n{}", "═".repeat(60));
    println!("  {}", titulo);
    println!("{}", "═".repeat(60));
}

fn main() {
   
    separador("GRUPO 1 — Vec e Operações Básicas");

   
    let v = vec![1, 2, 3, 4, 5];
    print!("Ex1 | Inverso de {:?} = ", v);
    println!("{:?}", inverter_vec(v));

    
    let frase = "estrutura de dados".chars().collect::<Vec<char>>();
    let contagens = contar_ocorrencias(&frase);
    println!("Ex2 | Ocorrências em 'estrutura de dados':");
    for (c, n) in &contagens {
        print!("  '{}': {}  ", c, n);
    }
    println!();

   
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    println!("Ex3 | Sem pares: {:?}", remover_pares(nums));

   
    let a = vec![1, 3, 5, 7, 9];
    let b = vec![2, 4, 6, 8, 10];
    println!("Ex4 | Mescla de {:?} e {:?} = {:?}", a, b, mesclar_ordenado(&a, &b));

    
    separador("GRUPO 2 — Pilha (Stack)");

    
    let exprs = ["3 4 + 2 *", "5 1 2 + 4 * + 3 -", "15 7 1 1 + - / 3 * 2 1 1 + + -"];
    for expr in &exprs {
        match avaliar_rpn(expr) {
            Ok(r) => println!("Ex5 | RPN '{}' = {}", expr, r),
            Err(e) => println!("Ex5 | Erro: {}", e),
        }
    }

   
    let mut nav = Navegador::new();
    nav.visitar("google.com".to_string());
    nav.visitar("rust-lang.org".to_string());
    nav.visitar("docs.rs".to_string());
    println!("Ex6 | Atual: {}", nav.atual().unwrap_or("—"));
    println!("Ex6 | Voltar: {}", nav.voltar().unwrap_or("—"));
    println!("Ex6 | Voltar: {}", nav.voltar().unwrap_or("—"));
    println!("Ex6 | Avançar: {}", nav.avancar().unwrap_or("—"));

   
    let mut editor = Editor::new();
    editor.digitar("Olá ");
    editor.digitar("Mundo");
    editor.digitar("!!!");
    println!("Ex7 | Editor: '{}'", editor.conteudo());
    editor.desfazer();
    println!("Ex7 | Após desfazer: '{}'", editor.conteudo());
    editor.refazer();
    println!("Ex7 | Após refazer: '{}'", editor.conteudo());

   
    let testes = ["{[()]}", "([)]", "(((", "{}", "([{}])"];
    for t in &testes {
        println!(
            "Ex8 | '{}' → {}",
            t,
            if verificar_balanceamento(t) { "✓ balanceado" } else { "✗ desbalanceado" }
        );
    }

   
    let mut pm = PilhaMin::new();
    for v in [5, 3, 7, 2, 8, 1] {
        pm.push(v);
        println!("Ex9 | push({}) → min = {}", v, pm.min().unwrap());
    }
    pm.pop();
    println!("Ex9 | após pop() → min = {}", pm.min().unwrap());

  
    separador("GRUPO 3 — Fila (Queue)");

    let mut banco = SimuladorBanco::new();
    let chegadas = [0u32, 5, 8, 15, 20];
    let atendimentos = [6u32, 4, 3, 5, 2];
    for &t in &chegadas {
        banco.cliente_chega(t);
    }
    for &dur in &atendimentos {
        banco.atender(dur);
    }
    println!(
        "Ex10 | Fila de banco — tempo médio de espera: {:.2} unidades",
        banco.tempo_medio_espera()
    );

    
    let mut impressora = FilaImpressao::new();
    impressora.adicionar(TrabalhoImpressao { nome: "Relatório".to_string(), paginas: 12 });
    impressora.adicionar(TrabalhoImpressao { nome: "Slides".to_string(), paginas: 5 });
    impressora.adicionar(TrabalhoImpressao { nome: "Artigo".to_string(), paginas: 8 });
    while let Some(msg) = impressora.imprimir_proximo() {
        println!("Ex11 | {}", msg);
    }

    
    let mut fc: FilaCircular<&str> = FilaCircular::new(3);
    fc.enqueue("msg1");
    fc.enqueue("msg2");
    fc.enqueue("msg3");
    fc.enqueue("msg4"); // overwrite msg1
    println!("Ex12 | Buffer circular (cap=3) após 4 enqueues:");
    while let Some(m) = fc.dequeue() {
        print!("  {}", m);
    }
    println!();

  
    let mut fp: FilaPrioridade<&str> = FilaPrioridade::new();
    fp.enqueue("tarefa-baixa", 1);
    fp.enqueue("tarefa-alta-A", 10);
    fp.enqueue("tarefa-media", 5);
    fp.enqueue("tarefa-alta-B", 10);
    println!("Ex13 | Fila de prioridade (FIFO no empate):");
    while let Some(t) = fp.dequeue() {
        print!("  {}", t);
    }
    println!();

 
    separador("GRUPO 4 — Deque");

  
    let testes_palindromo = [
        "A man a plan a canal Panama",
        "racecar",
        "hello world",
        "Was it a car or a cat I saw",
    ];
    for s in &testes_palindromo {
        println!(
            "Ex14 | '{}' → {}",
            s,
            if verificar_palindromo(s) { "palíndromo" } else { "não é palíndromo" }
        );
    }

  
    let v = vec![1, 3, -1, -3, 5, 3, 6, 7];
    let k = 3;
    println!(
        "Ex15 | Janela máxima {:?} k={}: {:?}",
        v, k,
        janela_deslizante_max(&v, k)
    );

    let mut fila_t = FilaTarefas::new();
    fila_t.adicionar("Email de rotina".to_string(), TipoTarefa::Normal);
    fila_t.adicionar("Reunião agendada".to_string(), TipoTarefa::Normal);
    fila_t.adicionar("SERVIDOR CAIU!".to_string(), TipoTarefa::Urgente);
    fila_t.adicionar("Deploy urgente".to_string(), TipoTarefa::Urgente);
    println!("Ex16 | Fila de tarefas (urgentes na frente):");
    while let Some(t) = fila_t.processar() {
        println!("  [{}] {}", if t.urgente { "URGENTE" } else { "normal " }, t.descricao);
    }

 
    separador("GRUPO 5 — Reflexão e Análise");

 
    println!("Ex17 | Benchmark com N=10.000 operações:");
    let resultados = executar_benchmarks(10_000);
    println!(
        "  {:<20} {:>12} {:>12} {:>12}",
        "Implementação", "Enqueue(µs)", "Dequeue(µs)", "Total(µs)"
    );
    println!("  {}", "-".repeat(60));
    for r in &resultados {
        println!(
            "  {:<20} {:>12} {:>12} {:>12}",
            r.nome, r.tempo_enqueue_us, r.tempo_dequeue_us, r.total_us
        );
    }

  
    println!("\nEx18 | Análise: quando usar qual TAD?");
    for (cenario, tad, justificativa) in ANALISE_TADS {
        println!("  {}", cenario);
        println!("    → TAD: {}", tad);
        println!("    → {}", justificativa);
    }

  
    let mut fila19: VecDeque<i32> = (1..=10).collect();
    println!("\nEx19 | Processar em lotes de 3:");
    let lotes = processar_em_lotes(&mut fila19, 3);
    for (i, lote) in lotes.iter().enumerate() {
        println!("  Lote {}: {:?}", i + 1, lote);
    }

 
    let mut rr = RoundRobin::new(4);
    rr.adicionar_processo(1, "P1".to_string(), 10);
    rr.adicionar_processo(2, "P2".to_string(), 5);
    rr.adicionar_processo(3, "P3".to_string(), 8);
    rr.adicionar_processo(4, "P4".to_string(), 3);
    rr.adicionar_processo(5, "P5".to_string(), 12);
    println!("\nEx20 | Round-Robin (quantum=4):");
    let resultados_rr = rr.executar();
    for (nome, tempo) in &resultados_rr {
        println!("  {} → concluído no tempo {}", nome, tempo);
    }
    println!("  Tempo total de CPU: {}", rr.tempo_total());
}
