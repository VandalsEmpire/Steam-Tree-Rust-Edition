use std::cmp::Ordering;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EstatisticasQuickSort {
    pub comparacoes: u64,
    pub trocas: u64,
}

pub fn quick_sort_by_key<T, K, F>(
    dados: &mut [T],
    chave: F,
) -> EstatisticasQuickSort
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let mut estatisticas = EstatisticasQuickSort::default();

    if dados.len() < 2 {
        return estatisticas;
    }

    let mut pilha = vec![(0usize, dados.len())];

    while let Some((mut inicio, mut fim)) = pilha.pop() {
        while fim - inicio > 1 {
            let pivo = mediana_de_tres(
                dados,
                inicio,
                fim - 1,
                &chave,
                &mut estatisticas,
            );

            let corte = particionar(
                dados,
                inicio,
                fim,
                &pivo,
                &chave,
                &mut estatisticas,
            );

            // O pivô é escolhido de um elemento do intervalo ent a partição deve produzir dois intervalos menores que o original
            debug_assert!(corte > inicio && corte < fim);

            let tamanho_esquerda = corte - inicio;
            let tamanho_direita = fim - corte;

            if tamanho_esquerda < tamanho_direita {
                if tamanho_direita > 1 {
                    pilha.push((corte, fim));
                }
                fim = corte;
            } else {
                if tamanho_esquerda > 1 {
                    pilha.push((inicio, corte));
                }
                inicio = corte;
            }
        }
    }

    estatisticas
}

// fim é inclusivo na func auxiliar.
fn mediana_de_tres<T, K, F>(
    dados: &[T],
    inicio: usize,
    fim: usize,
    chave: &F,
    estatisticas: &mut EstatisticasQuickSort,
) -> K
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let meio = inicio + (fim - inicio) / 2;
    let a = chave(&dados[inicio]);
    let b = chave(&dados[meio]);
    let c = chave(&dados[fim]);

    estatisticas.comparacoes += 1;
    if a <= b {
        estatisticas.comparacoes += 1;
        if b <= c {
            b
        } else {
            estatisticas.comparacoes += 1;
            if a <= c { c } else { a }
        }
    } else {
        estatisticas.comparacoes += 1;
        if a <= c {
            a
        } else {
            estatisticas.comparacoes += 1;
            if b <= c { c } else { b }
        }
    }
}

// Retorna o primeiro índice da partição da direita; fim exclusivo
fn particionar<T, K, F>(
    dados: &mut [T],
    inicio: usize,
    fim: usize,
    pivo: &K,
    chave: &F,
    estatisticas: &mut EstatisticasQuickSort,
) -> usize
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let mut esquerda = inicio;
    let mut direita = fim - 1;

    loop {
        while esquerda < fim {
            estatisticas.comparacoes += 1;
            if chave(&dados[esquerda]).cmp(pivo) == Ordering::Less {
                esquerda += 1;
            } else {
                break;
            }
        }

        while direita > inicio {
            estatisticas.comparacoes += 1;
            if chave(&dados[direita]).cmp(pivo) == Ordering::Greater {
                direita -= 1;
            } else {
                break;
            }
        }

        if esquerda >= direita {
            return direita + 1;
        }

        dados.swap(esquerda, direita);
        estatisticas.trocas += 1;
        esquerda += 1;
        direita -= 1;
    }
}

#[cfg(test)]
mod testes {
    use super::quick_sort_by_key;

    fn verificar_ordenacao(valores: &mut [i32]) {
        quick_sort_by_key(valores, |valor| *valor);
        assert!(valores.windows(2).all(|par| par[0] <= par[1]));
    }

    #[test]
    fn ordena_vetor_vazio_e_unitario() {
        let mut vazio: Vec<i32> = Vec::new();
        let mut unitario = vec![7];
        verificar_ordenacao(&mut vazio);
        verificar_ordenacao(&mut unitario);
        assert_eq!(vazio, Vec::<i32>::new());
        assert_eq!(unitario, vec![7]);
    }

    #[test]
    fn ordena_vetor_aleatorio_com_repeticoes() {
        let mut valores = vec![8, 3, 7, 3, -1, 10, 0, 8, 2, 2, 5];
        verificar_ordenacao(&mut valores);
        assert_eq!(valores, vec![-1, 0, 2, 2, 3, 3, 5, 7, 8, 8, 10]);
    }

    #[test]
    fn lida_com_entradas_ordenadas_e_reversas() {
        let mut crescente: Vec<i32> = (0..10_000).collect();
        let mut decrescente: Vec<i32> = (0..10_000).rev().collect();
        verificar_ordenacao(&mut crescente);
        verificar_ordenacao(&mut decrescente);
    }

    #[test]
    fn retorna_contadores() {
        let mut valores = vec![4, 1, 3, 2];
        let estatisticas = quick_sort_by_key(&mut valores, |valor| *valor);
        assert!(estatisticas.comparacoes > 0);
        assert!(estatisticas.trocas > 0);
        assert_eq!(valores, vec![1, 2, 3, 4]);
    }
}
