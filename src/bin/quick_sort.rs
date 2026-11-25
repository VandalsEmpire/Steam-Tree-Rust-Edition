use std::fs::{self, File};
use std::io::Write;
use std::time::Instant;

use steam::jogo::{carregar_csv, Jogo};
use steam::quicksort::quick_sort_by_key;

const TAMANHOS: [usize; 3] = [10_000, 100_000, 1_000_000];
const REPETICOES_PADRAO: usize = 5;
const SEED: u64 = 42;

struct Resultado {
    n: usize,
    cenario: &'static str,
    repeticoes: usize,
    tempo_medio_ms: f64,
    tempo_dp_ms: f64,
    comparacoes_media: f64,
    comparacoes_dp: f64,
    trocas_media: f64,
    trocas_dp: f64,
}

fn main() {
    if let Err(erro) = executar() {
        eprintln!("Erro: {erro}");
        std::process::exit(1);
    }
}

fn executar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let caminho_entrada = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "data/games_enxuto.csv".to_string());
    let caminho_saida = args
        .get(2)
        .cloned()
        .unwrap_or_else(|| "data/quick_sort.csv".to_string());
    let repeticoes: usize = args
        .get(3)
        .and_then(|valor| valor.parse().ok())
        .unwrap_or(REPETICOES_PADRAO);

    if repeticoes < 5 {
        return Err("Use pelo menos 5 repetições, conforme a atividade.".to_string());
    }

    let jogos = carregar_csv(&caminho_entrada)
        .map_err(|erro| format!("não foi possível ler {caminho_entrada}: {erro}"))?;

    if jogos.len() < TAMANHOS[1] {
        return Err(format!(
            "o dataset precisa ter pelo menos {} registros válidos; foram encontrados {}.",
            TAMANHOS[1],
            jogos.len()
        ));
    }

    println!("{} registros carregados de {caminho_entrada}.", jogos.len());
    println!("Chave de ordenação: AppID (campo app_id). Seed: {SEED}.");
    println!("Repetições por cenário: {repeticoes}.\n");

    let mut resultados = Vec::new();

    for tamanho in TAMANHOS {
        let conjunto = preparar_tamanho(&jogos, tamanho)?;
        let cenarios = criar_cenarios(&conjunto, tamanho);

        for (nome_cenario, entrada) in cenarios {
            println!("Quick Sort | n = {tamanho} | cenário = {nome_cenario}");

            let mut tempos = Vec::with_capacity(repeticoes);
            let mut comparacoes = Vec::with_capacity(repeticoes);
            let mut trocas = Vec::with_capacity(repeticoes);

            for repeticao in 1..=repeticoes {
                // cópia é feita antes do cronômetro; assim a medição inclui só a ordenação, e todas as repetições começam iguais
                let mut copia = entrada.clone();

                let inicio = Instant::now();
                let estatisticas = quick_sort_by_key(&mut copia, |jogo: &Jogo| jogo.app_id);
                let duracao = inicio.elapsed();

                // validação também fica fora do tempo
                if !esta_ordenado(&copia) {
                    return Err(format!(
                        "a saída não ficou ordenada: n={tamanho}, cenário={nome_cenario}, repetição={repeticao}"
                    ));
                }

                tempos.push(duracao.as_secs_f64() * 1000.0);
                comparacoes.push(estatisticas.comparacoes as f64);
                trocas.push(estatisticas.trocas as f64);

                println!(
                    "  execução {repeticao:>2}: {:>10.3} ms | {:>12} comparações | {:>10} trocas",
                    duracao.as_secs_f64() * 1000.0,
                    estatisticas.comparacoes,
                    estatisticas.trocas
                );
            }

            let resultado = Resultado {
                n: tamanho,
                cenario: nome_cenario,
                repeticoes,
                tempo_medio_ms: media(&tempos),
                tempo_dp_ms: desvio_padrao_amostral(&tempos),
                comparacoes_media: media(&comparacoes),
                comparacoes_dp: desvio_padrao_amostral(&comparacoes),
                trocas_media: media(&trocas),
                trocas_dp: desvio_padrao_amostral(&trocas),
            };

            println!(
                "  média: {:.3} ms (DP {:.3}) | {:.0} comparações | {:.0} trocas\n",
                resultado.tempo_medio_ms,
                resultado.tempo_dp_ms,
                resultado.comparacoes_media,
                resultado.trocas_media
            );
            resultados.push(resultado);
        }
    }

    gravar_csv(&caminho_saida, &resultados)?;
    println!("{} resultados gravados em {caminho_saida}.", resultados.len());
    Ok(())
}

// Usa as primeiras N linhas validas para 10 mil e 100 mil registros
// Para 1 milhão replica os registros existentes e atribui novos AppIDs
// sequenciais, acima do maior AppID original
fn preparar_tamanho(base: &[Jogo], tamanho: usize) -> Result<Vec<Jogo>, String> {
    if base.is_empty() {
        return Err("o dataset está vazio.".to_string());
    }

    if tamanho <= base.len() {
        return Ok(base[..tamanho].to_vec());
    }

    let maior_app_id = base
        .iter()
        .map(|jogo| jogo.app_id)
        .max()
        .ok_or_else(|| "não foi possível determinar o maior AppID.".to_string())?;
    let primeiro_novo_id = maior_app_id
        .checked_add(1)
        .ok_or_else(|| "não há espaço em u32 para gerar novos AppIDs.".to_string())?;

    let mut ampliado = Vec::with_capacity(tamanho);
    ampliado.extend(base.iter().cloned());

    let quantidade_extra = tamanho - base.len();
    for indice in 0..quantidade_extra {
        let deslocamento = u32::try_from(indice)
            .map_err(|_| "quantidade de registros excede o limite de AppID u32.".to_string())?;
        let novo_id = primeiro_novo_id
            .checked_add(deslocamento)
            .ok_or_else(|| "estouro ao gerar AppIDs para a expansão sintética.".to_string())?;

        let mut jogo = base[indice % base.len()].clone();
        jogo.app_id = novo_id;
        ampliado.push(jogo);
    }

    Ok(ampliado)
}

fn criar_cenarios(
    conjunto: &[Jogo],
    tamanho: usize,
) -> Vec<(&'static str, Vec<Jogo>)> {
    let mut ordenado = conjunto.to_vec();

    quick_sort_by_key(&mut ordenado, |jogo: &Jogo| jogo.app_id);

    let mut reverso = ordenado.clone();
    reverso.reverse();

    let mut aleatorio = conjunto.to_vec();
    embaralhar(&mut aleatorio, SEED.wrapping_add(tamanho as u64));

    vec![
        ("ordenado", ordenado),
        ("reverso", reverso),
        ("aleatorio", aleatorio),
    ]
}

fn esta_ordenado(jogos: &[Jogo]) -> bool {
    jogos
        .windows(2)
        .all(|par| par[0].app_id <= par[1].app_id)
}

// Fisher-Yates com SplitMix64: embaralhamento determinístico sem dependência extra
fn embaralhar<T>(dados: &mut [T], seed: u64) {
    let mut estado = seed;

    for indice in (1..dados.len()).rev() {
        let aleatorio = proximo_u64(&mut estado);
        let escolhido = (aleatorio % ((indice + 1) as u64)) as usize;
        dados.swap(indice, escolhido);
    }
}

fn proximo_u64(estado: &mut u64) -> u64 {
    *estado = estado.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut valor = *estado;
    valor = (valor ^ (valor >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    valor = (valor ^ (valor >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    valor ^ (valor >> 31)
}

fn media(valores: &[f64]) -> f64 {
    valores.iter().sum::<f64>() / valores.len() as f64
}

// Desvio-padrão amostral (divisor n - 1).
fn desvio_padrao_amostral(valores: &[f64]) -> f64 {
    if valores.len() < 2 {
        return 0.0;
    }

    let media = media(valores);
    let soma_quadrados = valores
        .iter()
        .map(|valor| (valor - media).powi(2))
        .sum::<f64>();

    (soma_quadrados / (valores.len() - 1) as f64).sqrt()
}

fn gravar_csv(caminho: &str, resultados: &[Resultado]) -> Result<(), String> {
    if let Some(pasta) = std::path::Path::new(caminho).parent() {
        if !pasta.as_os_str().is_empty() {
            fs::create_dir_all(pasta)
                .map_err(|erro| format!("não foi possível criar a pasta de saída: {erro}"))?;
        }
    }

    let mut arquivo = File::create(caminho)
        .map_err(|erro| format!("não foi possível criar {caminho}: {erro}"))?;

    writeln!(
        arquivo,
        "n,algoritmo,cenario,repeticoes,tempo_medio_ms,tempo_dp_ms,comparacoes_media,comparacoes_dp,trocas_media,trocas_dp"
    )
    .map_err(|erro| erro.to_string())?;

    for resultado in resultados {
        writeln!(
            arquivo,
            "{},QuickSort,{},{},{:.6},{:.6},{:.2},{:.2},{:.2},{:.2}",
            resultado.n,
            resultado.cenario,
            resultado.repeticoes,
            resultado.tempo_medio_ms,
            resultado.tempo_dp_ms,
            resultado.comparacoes_media,
            resultado.comparacoes_dp,
            resultado.trocas_media,
            resultado.trocas_dp
        )
        .map_err(|erro| erro.to_string())?;
    }

    Ok(())
}
