//! ARA 226 — Cuidadores em Rede. CLI + servidor local (só std).
use std::io::{Read, Write};
use std::net::TcpListener;

use ara226::grafico::grafico_svg;
use ara226::json::{analisar, obj, txt, Valor};
use ara226::nucleo::{demo_dados, demo_texto, montar_escala};
use ara226::web::pagina;

const PORTA: u16 = 2260;

fn responder(fluxo: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 { "200 OK" } else if codigo == 400 { "400 Bad Request" } else { "404 Not Found" };
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, tipo, corpo.len(), corpo);
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn servir() {
    let ouvinte = TcpListener::bind(("127.0.0.1", PORTA)).expect("porta 2260 livre");
    println!("ARA 226 em http://127.0.0.1:{} (Ctrl+C para parar)", PORTA);
    for fluxo in ouvinte.incoming() {
        if let Ok(mut fluxo) = fluxo {
            std::thread::spawn(move || {
                let mut buf = [0u8; 65536];
                let n = fluxo.read(&mut buf).unwrap_or(0);
                let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
                let primeira = pedido.lines().next().unwrap_or("").to_string();
                let partes: Vec<&str> = primeira.split_whitespace().collect();
                let (metodo, caminho) = (partes.first().copied().unwrap_or(""), partes.get(1).copied().unwrap_or("/"));
                match (metodo, caminho) {
                    ("GET", "/api/health") => responder(&mut fluxo, 200, "application/json",
                        &obj(vec![("ok", Valor::Bool(true)), ("agente", txt("ara226")),
                                  ("porta", ara226::json::num(PORTA as f64))]).serializar()),
                    ("GET", "/api/demo") => {
                        let escala = montar_escala(&demo_dados()).unwrap_or(Valor::Nulo);
                        responder(&mut fluxo, 200, "application/json; charset=utf-8",
                            &obj(vec![("texto", txt(&demo_texto())), ("escala", escala)]).serializar());
                    }
                    ("POST", "/api/escala") => {
                        let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
                        match analisar(corpo).and_then(|d| montar_escala(&d)) {
                            Ok(escala) => responder(&mut fluxo, 200, "application/json; charset=utf-8", &escala.serializar()),
                            Err(e) => responder(&mut fluxo, 400, "application/json; charset=utf-8",
                                &obj(vec![("erro", txt(&e))]).serializar()),
                        }
                    }
                    ("GET", "/") | ("GET", "/index.html") =>
                        responder(&mut fluxo, 200, "text/html; charset=utf-8", &pagina()),
                    _ => responder(&mut fluxo, 404, "application/json; charset=utf-8",
                        &obj(vec![("erro", txt("não encontrado"))]).serializar()),
                }
            });
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("ajuda");
    match cmd {
        "--version" => println!("ara226 1.0.0"),
        "demo" => print!("{}", demo_texto()),
        "grafico" => {
            let svg = grafico_svg();
            if let Some(saida) = args.get(1) {
                std::fs::write(saida, svg).expect("escrever gráfico");
            } else { print!("{}", svg); }
        }
        "escala" => {
            let caminho = args.get(1).unwrap_or_else(|| {
                eprintln!("uso: ara226 escala <arquivo.json>"); std::process::exit(2);
            });
            let texto = std::fs::read_to_string(caminho).expect("ler arquivo");
            match analisar(&texto).and_then(|d| montar_escala(&d)) {
                Ok(escala) => println!("{}", escala.serializar()),
                Err(e) => { eprintln!("erro: {}", e); std::process::exit(1); }
            }
        }
        "serve" => servir(),
        _ => println!("ARA 226 — Cuidadores em Rede\nUso:\n  ara226 demo\n  ara226 escala <arquivo.json>\n  ara226 grafico [saida.svg]\n  ara226 serve   (127.0.0.1:2260)\n  ara226 --version"),
    }
}
