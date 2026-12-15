//! Núcleo do ARA 536 — Escrita Criativa.
//! Análise de texto real com stdlib: contagens, legibilidade (Flesch
//! adaptado ao português, heurística de sílabas), diálogo, repetições,
//! personagens citados e gerador determinístico de prompts por semente.
//! Nada de IA fingida: são regras e contagens, explicadas como tal.

use std::collections::HashMap;

pub const DEMO_TEXTO: &str = "Marina abriu a janela da estação e respirou o ar frio da manhã. \
O trem de Tomás atrasaria de novo, e Marina sabia disso antes do anúncio. \
Ela guardou a carta no bolso do casaco e contou as malas na plataforma: três malas, dois guarda-chuvas e um violino sem dono.\n\n\
— Você também espera o trem das sete? — perguntou o velho do banco ao lado.\n\
— Espero o trem e espero uma resposta — disse Marina, sorrindo sem vontade.\n\
O velho riu e apontou para o relógio da estação. O relógio marcava sete e dez, mas ninguém na plataforma parecia ter pressa. \
Marina pensou na carta, pensou em Tomás e pensou na cidade que deixaria para trás. \
Quando o trem finalmente chegou, Marina pegou o violino sem dono e entrou no vagão sem olhar para trás.";

const STOPWORDS: &[&str] = &[
    "a", "o", "e", "de", "do", "da", "dos", "das", "em", "no", "na", "nos", "nas", "um", "uma",
    "uns", "umas", "que", "para", "por", "com", "sem", "se", "ao", "aos", "à", "às", "foi",
    "era", "são", "está", "como", "mais", "mas", "também", "já", "não", "ele", "ela", "eu",
    "você", "seu", "sua", "meu", "minha", "isso", "esse", "essa", "este", "esta",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub caracteres: usize,
    pub palavras: usize,
    pub frases: usize,
    pub paragrafos: usize,
    pub silabas: usize,
    pub palavras_por_frase: f64,
    pub silabas_por_palavra: f64,
    pub legibilidade: f64,
    pub nivel: &'static str,
    pub tempo_leitura_min: f64,
    pub linhas_dialogo: usize,
    pub percentual_dialogo: f64,
    pub repetidas: Vec<(String, usize)>,
    pub personagens: Vec<(String, usize)>,
}

fn eh_vogal(c: char) -> bool {
    matches!(c.to_lowercase().next().unwrap_or(c),
        'a'|'e'|'i'|'o'|'u'|'á'|'é'|'í'|'ó'|'ú'|'â'|'ê'|'î'|'ô'|'û'|'ã'|'õ'|'à'|'ü')
}

/// Heurística de sílabas: grupos de vogais consecutivas (mínimo 1).
pub fn silabas_da_palavra(palavra: &str) -> usize {
    let mut grupos = 0;
    let mut dentro = false;
    for c in palavra.chars() {
        if eh_vogal(c) {
            if !dentro {
                grupos += 1;
                dentro = true;
            }
        } else {
            dentro = false;
        }
    }
    grupos.max(1)
}

fn palavras_do(texto: &str) -> Vec<String> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| p.to_string())
        .collect()
}

fn nivel_legibilidade(indice: f64) -> &'static str {
    if indice >= 75.0 {
        "muito fácil"
    } else if indice >= 50.0 {
        "fácil"
    } else if indice >= 25.0 {
        "difícil"
    } else {
        "muito difícil"
    }
}

pub fn analisar(texto: &str) -> Analise {
    let palavras = palavras_do(texto);
    let n_palavras = palavras.len();
    let frases = texto
        .chars()
        .filter(|c| matches!(c, '.' | '!' | '?' | '…'))
        .count()
        .max(1);
    let paragrafos = texto
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .count()
        .max(1);
    let silabas: usize = palavras.iter().map(|p| silabas_da_palavra(p)).sum();
    let ppf = if frases > 0 { n_palavras as f64 / frases as f64 } else { 0.0 };
    let spp = if n_palavras > 0 { silabas as f64 / n_palavras as f64 } else { 0.0 };
    // Flesch adaptado ao português (constantes usuais da literatura).
    let legibilidade = (248.835 - 1.015 * ppf - 84.6 * spp).clamp(0.0, 100.0);

    let linhas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
    let linhas_dialogo = linhas
        .iter()
        .filter(|l| {
            let t = l.trim_start();
            t.starts_with('—') || t.starts_with("- ") || t.starts_with('"')
        })
        .count();
    let percentual_dialogo = if linhas.is_empty() {
        0.0
    } else {
        100.0 * linhas_dialogo as f64 / linhas.len() as f64
    };

    let mut freq: HashMap<String, usize> = HashMap::new();
    for p in &palavras {
        let chave = p.to_lowercase();
        if chave.chars().count() >= 4 && !STOPWORDS.contains(&chave.as_str()) {
            *freq.entry(chave).or_insert(0) += 1;
        }
    }
    let mut repetidas: Vec<(String, usize)> =
        freq.into_iter().filter(|(_, n)| *n >= 2).collect();
    repetidas.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    repetidas.truncate(8);

    // Personagens: palavras capitalizadas fora do início de frase/linha.
    let mut nomes: HashMap<String, usize> = HashMap::new();
    for linha in texto.lines() {
        let mut inicio = true;
        for token in linha.split_whitespace() {
            let limpo: String = token.chars().filter(|c| c.is_alphanumeric()).collect();
            if limpo.is_empty() {
                continue;
            }
            let primeira = limpo.chars().next().unwrap();
            if !inicio
                && primeira.is_uppercase()
                && limpo.chars().count() >= 3
                && limpo.chars().skip(1).any(|c| c.is_lowercase())
            {
                *nomes.entry(limpo.clone()).or_insert(0) += 1;
            }
            inicio = token.ends_with('.') || token.ends_with('!') || token.ends_with('?')
                || token.ends_with('—');
        }
    }
    let mut personagens: Vec<(String, usize)> = nomes.into_iter().collect();
    personagens.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    personagens.truncate(8);

    Analise {
        caracteres: texto.chars().count(),
        palavras: n_palavras,
        frases,
        paragrafos,
        silabas,
        palavras_por_frase: arredonda(ppf),
        silabas_por_palavra: arredonda(spp),
        legibilidade: arredonda(legibilidade),
        nivel: nivel_legibilidade(legibilidade),
        tempo_leitura_min: arredonda(n_palavras as f64 / 200.0),
        linhas_dialogo,
        percentual_dialogo: arredonda(percentual_dialogo),
        repetidas,
        personagens,
    }
}

pub fn arredonda(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

// ---------- Prompts determinísticos por semente (LCG) ----------

const PERSONAGENS: &[&str] = &[
    "uma cartógrafa aposentada", "um relojoeiro que coleciona cartas",
    "uma piloto de balão", "um bibliotecário noturno", "uma violinista de rua",
    "um faroleiro", "uma restauradora de fotografias", "um carteiro de aldeia",
];
const CENARIOS: &[&str] = &[
    "numa estação de trem ao amanhecer", "num farol durante a tempestade",
    "num mercado que só abre à meia-noite", "numa casa herdada cheia de chaves",
    "numa livraria prestes a fechar", "num barco ancorado há dez anos",
    "numa cidade onde ninguém lembra o próprio nome", "num observatório abandonado",
];
const CONFLITOS: &[&str] = &[
    "precisa entregar uma carta que nunca deveria ter sido escrita",
    "descobre que o mapa da cidade muda toda noite",
    "tem uma hora para decidir o que guardar e o que queimar",
    "recebe a visita de alguém que jurou nunca mais ver",
    "percebe que o relógio da praça anda para trás",
    "encontra um objeto que pertence ao seu próprio futuro",
    "precisa contar um segredo antes que o trem parta",
    "ouve o próprio nome chamado de um lugar impossível",
];
const OBJETOS: &[&str] = &[
    "um violino sem dono", "uma chave sem fechadura", "um caderno de capa azul",
    "uma fotografia rasgada ao meio", "um guarda-chuva vermelho",
    "uma bússola que aponta para pessoas", "um relógio de bolso parado",
    "uma mala com o nome errado",
];

fn lcg(estado: &mut u64) -> usize {
    *estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*estado >> 33) as usize
}

pub fn prompt(semente: u64) -> String {
    let mut estado = semente ^ 0x9E3779B97F4A7C15;
    let p = PERSONAGENS[lcg(&mut estado) % PERSONAGENS.len()];
    let c = CENARIOS[lcg(&mut estado) % CENARIOS.len()];
    let k = CONFLITOS[lcg(&mut estado) % CONFLITOS.len()];
    let o = OBJETOS[lcg(&mut estado) % OBJETOS.len()];
    format!("Escreva uma cena em que {p}, {c}, {k}. Objeto em cena: {o}.")
}

/// Esqueleto honesto de 3 atos a partir de uma premissa (modelo, não IA).
pub fn estrutura(premissa: &str) -> Vec<(String, String)> {
    vec![
        ("Ato I — Apresentação".into(),
         format!("Apresente o mundo e o desejo por trás de: {premissa}. Termine com o incidente que quebra a rotina.")),
        ("Ato II — Confronto".into(),
         "Obstáculos crescentes, uma escolha sem volta no meio e o ponto mais baixo antes da virada.".into()),
        ("Ato III — Resolução".into(),
         "Clímax ligado ao desejo do Ato I e uma imagem final que mostre o que mudou.".into()),
    ]
}

pub fn escapa_json(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

/// Extrai o valor string de `"texto"` de um JSON simples (com escapes).
pub fn extrai_texto_json(corpo: &str) -> Option<String> {
    let inicio = corpo.find("\"texto\"")?;
    let resto = &corpo[inicio + 7..];
    let abre = resto.find('"')?;
    let mut saida = String::new();
    let mut chars = resto[abre + 1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(saida),
            '\\' => match chars.next()? {
                'n' => saida.push('\n'),
                'r' => saida.push('\r'),
                't' => saida.push('\t'),
                '"' => saida.push('"'),
                '\\' => saida.push('\\'),
                '/' => saida.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let n = u32::from_str_radix(&hex, 16).ok()?;
                    saida.push(char::from_u32(n)?);
                }
                outro => saida.push(outro),
            },
            c => saida.push(c),
        }
    }
    None
}

pub fn analise_json(a: &Analise) -> String {
    let pares = |v: &[(String, usize)]| -> String {
        v.iter()
            .map(|(p, n)| format!("{{\"palavra\":\"{}\",\"vezes\":{}}}", escapa_json(p), n))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{{\"caracteres\":{},\"palavras\":{},\"frases\":{},\"paragrafos\":{},\"silabas\":{},\
         \"palavras_por_frase\":{},\"silabas_por_palavra\":{},\"legibilidade\":{},\"nivel\":\"{}\",\
         \"tempo_leitura_min\":{},\"linhas_dialogo\":{},\"percentual_dialogo\":{},\
         \"repetidas\":[{}],\"personagens\":[{}]}}",
        a.caracteres, a.palavras, a.frases, a.paragrafos, a.silabas,
        a.palavras_por_frase, a.silabas_por_palavra, a.legibilidade, a.nivel,
        a.tempo_leitura_min, a.linhas_dialogo, a.percentual_dialogo,
        pares(&a.repetidas), pares(&a.personagens)
    )
}

/// Gráfico determinístico do próprio código: palavras mais repetidas da demo.
pub fn grafico_svg() -> String {
    let a = analisar(DEMO_TEXTO);
    let maximo = a.repetidas.iter().map(|(_, n)| *n).max().unwrap_or(1) as f64;
    let mut barras = String::new();
    for (i, (palavra, n)) in a.repetidas.iter().take(6).enumerate() {
        let y = 70 + i * 44;
        let largura = 460.0 * (*n as f64) / maximo;
        barras.push_str(&format!(
            "<text x=\"30\" y=\"{}\" font-family=\"Courier New,monospace\" font-size=\"17\" fill=\"#2b2620\">{}</text>\
             <rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"26\" fill=\"#2b2620\"/>\
             <text x=\"{:.1}\" y=\"{}\" font-family=\"Courier New,monospace\" font-size=\"17\" fill=\"#2b2620\">{}x</text>",
            y + 19, escapa_xml(palavra), y, largura, 230.0 + largura, y + 19, n
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"360\" viewBox=\"0 0 820 360\">\
         <rect width=\"820\" height=\"360\" fill=\"#f3ead8\"/>\
         <text x=\"30\" y=\"40\" font-family=\"Courier New,monospace\" font-size=\"23\" fill=\"#2b2620\">\
         ARA 536 — Palavras repetidas na demo</text>{}</svg>\n",
        barras
    )
}

fn escapa_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
