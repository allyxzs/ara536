use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use ara536::nucleo::{
    analisar, estrutura, extrai_texto_json, grafico_svg, prompt, silabas_da_palavra, DEMO_TEXTO,
};

#[test]
fn demo_valores_conferidos() {
    let a = analisar(DEMO_TEXTO);
    assert_eq!(a.palavras, 134);
    assert_eq!(a.frases, 10);
    assert_eq!(a.paragrafos, 2);
    assert_eq!(a.caracteres, 728);
    assert_eq!(a.legibilidade, 81.19);
    assert_eq!(a.nivel, "muito fácil");
    assert_eq!(a.linhas_dialogo, 2);
    assert_eq!(a.percentual_dialogo, 50.0);
}

#[test]
fn repetidas_e_personagens() {
    let a = analisar(DEMO_TEXTO);
    assert_eq!(a.repetidas[0], ("marina".to_string(), 5));
    assert_eq!(a.repetidas[1], ("trem".to_string(), 4));
    assert_eq!(a.personagens[0], ("Marina".to_string(), 3));
    assert_eq!(a.personagens[1], ("Tomás".to_string(), 2));
}

#[test]
fn silabas_heuristica() {
    assert_eq!(silabas_da_palavra("casa"), 2);
    assert_eq!(silabas_da_palavra("trem"), 1);
    assert_eq!(silabas_da_palavra("estação"), 3);
    assert_eq!(silabas_da_palavra("Marina"), 3);
}

#[test]
fn prompt_deterministico_por_semente() {
    assert_eq!(prompt(13), prompt(13));
    assert_ne!(prompt(13), prompt(42));
    assert!(prompt(13).contains("violinista de rua"));
}

#[test]
fn estrutura_tres_atos() {
    let atos = estrutura("uma cartógrafa perde o mapa");
    assert_eq!(atos.len(), 3);
    assert!(atos[0].1.contains("cartógrafa"));
}

#[test]
fn json_texto_com_escapes() {
    let corpo = r#"{"texto":"linha um\n— diálogo \"oi\" ç"}"#;
    assert_eq!(
        extrai_texto_json(corpo).unwrap(),
        "linha um\n— diálogo \"oi\" ç"
    );
    assert!(extrai_texto_json("{}").is_none());
}

#[test]
fn grafico_deterministico() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("marina"));
    assert!(svg.contains("5x"));
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisita(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).expect("conectar");
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_ui_e_analise() {
    let porta = 15360;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara536"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir servidor");
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisita(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("\"ara536\""), "health: {health}");
    let ui = requisita(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(ui.contains("tecla") && ui.contains("Marina"));
    let corpo = r#"{"texto":"Marina viu Tomás. Tomás viu Marina."}"#;
    let pedido = format!(
        "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let analise = requisita(porta, &pedido);
    assert!(analise.contains("\"palavras\":6"), "análise: {analise}");
    let prompt_resp = requisita(porta, "GET /api/prompt?semente=13 HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(prompt_resp.contains("violinista"));
}
