pub fn inverter_vec(v: Vec<i32>) -> Vec<i32> {
    let mut pilha = v;
    let mut resultado = Vec::new();
    while let Some(x) = pilha.pop() {
        resultado.push(x);
    }
    resultado
}

pub fn contar_ocorrencias(letras: &Vec<char>) -> Vec<(char, usize)> {
    let mut contagens: Vec<(char, usize)> = Vec::new();
    for &c in letras {
        if c == ' ' {
            continue;
        }
        let c = c.to_ascii_lowercase();
        if let Some(entry) = contagens.iter_mut().find(|(ch, _)| *ch == c) {
            entry.1 += 1;
        } else {
            contagens.push((c, 1));
        }
    }
    contagens.sort_by_key(|&(c, _)| c);
    contagens
}

pub fn remover_pares(v: Vec<i32>) -> Vec<i32> {
    let mut resultado = Vec::new();
    for x in v {
        if x % 2 != 0 {
            resultado.push(x);
        }
    }
    resultado
}

pub fn mesclar_ordenado(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut resultado = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            resultado.push(a[i]);
            i += 1;
        } else {
            resultado.push(b[j]);
            j += 1;
        }
    }
    resultado.extend_from_slice(&a[i..]);
    resultado.extend_from_slice(&b[j..]);
    resultado
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inverter() {
        assert_eq!(inverter_vec(vec![1, 2, 3, 4, 5]), vec![5, 4, 3, 2, 1]);
    }

    #[test]
    fn test_contar_ocorrencias() {
        let frase = "hello".chars().collect::<Vec<char>>();
        let cont = contar_ocorrencias(&frase);
        assert!(cont.contains(&('l', 2)));
    }

    #[test]
    fn test_remover_pares() {
        assert_eq!(remover_pares(vec![1, 2, 3, 4, 5, 6]), vec![1, 3, 5]);
    }

    #[test]
    fn test_mesclar() {
        let a = vec![1, 3, 5, 7];
        let b = vec![2, 4, 6, 8];
        assert_eq!(mesclar_ordenado(&a, &b), vec![1, 2, 3, 4, 5, 6, 7, 8]);
    }
}