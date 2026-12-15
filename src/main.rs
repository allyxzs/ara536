//! CLI + servidor local do ARA 536 — Escrita Criativa (só stdlib).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

use ara536::nucleo::{
    analise_json, analisar, escapa_json, estrutura, extrai_texto_json, grafico_svg, prompt,
    DEMO_TEXTO,
};
use ara536::web::pagina;
use ara536::{PORTA, VERSAO};

fn imprime_demo() {
    let a = analisar(DEMO_TEXTO);
    println!("ARA 536 — Escrita Criativa (demo offline, cena de exemplo)");
    println!(
        "Texto: {} palavras · {} frases · {} parágrafos · {} caracteres",
        a.palavras, a.frases, a.paragrafos, a.caracteres
    );
    println!(
        "Legibilidade: {} ({}) · {} palavras/frase · {} sílabas/palavra",
        a.legibilidade, a.nivel, a.palavras_por_frase, a.silabas_por_palavra
    );
    println!(
        "Diálogo: {} linhas ({}%) · leitura estimada: {} min",
        a.linhas_dialogo, a.percentual_dialogo, a.tempo_leitura_min
    );
    let rep: Vec<String> = a
        .repetidas
        .iter()
        .take(5)
        .map(|(p, n)| format!("{p} ×{n}"))
        .collect();
    println!("Repetidas: {}", rep.join(", "));
    let per: Vec<String> = a
        .personagens
        .iter()
        .map(|(p, n)| format!("{p} ×{n}"))
        .collect();
    println!("Personagens citados: {}", per.join(", "));
    println!("Prompt (semente 13): {}", prompt(13));
}

fn ajuda() {
    println!("ARA 536 — Escrita Criativa {VERSAO}");
    println!("uso: ara536 [demo|analisar ARQUIVO|prompt [--semente N]|");
    println!("             estrutura \"premissa\"|grafico [arquivo]|serve [--porta N]]");
    println!("     ara536 --version | --help");
}

fn responde(stream: &mut TcpStream, codigo: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {codigo}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atende(mut stream: TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 4096];
    // Lê cabeçalho e, se houver, o corpo conforme Content-Length.
    let mut cabecalho_fim = None;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    let cab = String::from_utf8_lossy(&buf[..fim]).to_lowercase();
                    let tamanho: usize = cab
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if buf.len() >= fim + tamanho {
                        break;
                    }
                }
                if buf.len() > 1_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let requisicao = String::from_utf8_lossy(&buf).to_string();
    let primeira = requisicao.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/");
    let (caminho, consulta) = rota.split_once('?').unwrap_or((rota, ""));
    let corpo = requisicao
        .split_once("\r\n\r\n")
        .map(|(_, c)| c)
        .unwrap_or("");

    match (metodo, caminho) {
        ("GET", "/") => responde(&mut stream, "200 OK", "text/html; charset=utf-8", &pagina()),
        ("GET", "/api/health") => responde(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara536\",\"nome\":\"Escrita Criativa\",\"versao\":\"{VERSAO}\",\"porta\":{PORTA}}}"
            ),
        ),
        ("GET", "/api/demo") => responde(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &analise_json(&analisar(DEMO_TEXTO)),
        ),
        ("GET", "/api/prompt") => {
            let semente: u64 = consulta
                .split('&')
                .find_map(|kv| kv.strip_prefix("semente="))
                .and_then(|v| v.parse().ok())
                .unwrap_or(13);
            responde(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                &format!(
                    "{{\"semente\":{},\"prompt\":\"{}\"}}",
                    semente,
                    escapa_json(&prompt(semente))
                ),
            );
        }
        ("POST", "/api/analisar") => match extrai_texto_json(corpo) {
            Some(texto) => responde(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                &analise_json(&analisar(&texto)),
            ),
            None => responde(
                &mut stream,
                "400 Bad Request",
                "application/json; charset=utf-8",
                "{\"erro\":\"envie JSON com o campo texto\"}",
            ),
        },
        _ => responde(
            &mut stream,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn serve(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui abrir 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 536 — Escrita Criativa em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        if let Ok(stream) = conexao {
            std::thread::spawn(move || atende(stream));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let resultado: Result<(), String> = (|| {
        match comando {
            "demo" => imprime_demo(),
            "--version" | "-V" => println!("ara536 {VERSAO}"),
            "--help" | "-h" | "ajuda" => ajuda(),
            "analisar" => {
                let arquivo = args.get(1).ok_or("uso: ara536 analisar ARQUIVO")?;
                let texto = std::fs::read_to_string(arquivo)
                    .map_err(|e| format!("não consegui ler {arquivo}: {e}"))?;
                println!("{}", analise_json(&analisar(&texto)));
            }
            "prompt" => {
                let semente: u64 = args
                    .windows(2)
                    .find(|w| w[0] == "--semente")
                    .and_then(|w| w[1].parse().ok())
                    .unwrap_or(13);
                println!("{}", prompt(semente));
            }
            "estrutura" => {
                let premissa = args.get(1).ok_or("uso: ara536 estrutura \"premissa\"")?;
                for (ato, descricao) in estrutura(premissa) {
                    println!("{ato}\n  {descricao}");
                }
            }
            "grafico" => {
                let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                if let Some(pai) = std::path::Path::new(destino).parent() {
                    if !pai.as_os_str().is_empty() {
                        std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                    }
                }
                std::fs::write(destino, grafico_svg()).map_err(|e| e.to_string())?;
                println!("gráfico escrito em {destino}");
            }
            "serve" => {
                let porta: u16 = args
                    .windows(2)
                    .find(|w| w[0] == "--porta")
                    .and_then(|w| w[1].parse().ok())
                    .unwrap_or(PORTA);
                serve(porta)?;
            }
            outro => return Err(format!("comando desconhecido: {outro} (veja --help)")),
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
