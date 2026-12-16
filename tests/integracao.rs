use ara226::grafico::grafico_svg;
use ara226::json::analisar;
use ara226::nucleo::{demo_dados, demo_texto, mascarar, montar_escala};
use ara226::web::pagina;

#[test]
fn demo_atribui_tudo_e_e_deterministica() {
    assert_eq!(demo_texto(), demo_texto());
    let escala = montar_escala(&demo_dados()).unwrap();
    assert_eq!(escala.get("atribuicoes").unwrap().lista().len(), 8);
    assert!(escala.get("sem_cobertura").unwrap().lista().is_empty());
    assert!(demo_texto().contains("Dona Rosa (fictícia)"));
}

#[test]
fn respeita_habilidade_e_dia() {
    let escala = montar_escala(&demo_dados()).unwrap();
    for a in escala.get("atribuicoes").unwrap().lista() {
        if a.get("tarefa").unwrap().texto() == "Curativo" {
            assert_eq!(a.get("cuidador").unwrap().texto(), "Enf. Rita (fictícia)");
        }
        if a.get("tarefa").unwrap().texto() == "Consulta + transporte" {
            assert_eq!(a.get("cuidador").unwrap().texto(), "Paulo (filho, fictício)");
        }
    }
}

#[test]
fn teto_de_horas_gera_sem_cobertura() {
    let dados = analisar(r#"{"pessoa_cuidada":"x","cuidadores":[
        {"nome":"Ana","relacao":"filha","max_horas_semana":2,"dias":["seg"],"habilidades":[]}],
        "tarefas":[{"nome":"A","dia":"seg","inicio":"08:00","duracao_h":2,"prioridade":3},
                   {"nome":"B","dia":"seg","inicio":"10:00","duracao_h":2,"prioridade":2}]}"#).unwrap();
    let escala = montar_escala(&dados).unwrap();
    assert_eq!(escala.get("atribuicoes").unwrap().lista().len(), 1);
    assert_eq!(escala.get("sem_cobertura").unwrap().lista().len(), 1);
    assert!(!escala.get("alertas").unwrap().lista().is_empty());
}

#[test]
fn distribui_entre_quem_tem_folga() {
    let dados = analisar(r#"{"pessoa_cuidada":"x","cuidadores":[
        {"nome":"Ana","relacao":"filha","max_horas_semana":10,"dias":["seg"],"habilidades":[]},
        {"nome":"Beto","relacao":"filho","max_horas_semana":10,"dias":["seg"],"habilidades":[]}],
        "tarefas":[{"nome":"A","dia":"seg","inicio":"08:00","duracao_h":4,"prioridade":2},
                   {"nome":"B","dia":"seg","inicio":"13:00","duracao_h":4,"prioridade":2}]}"#).unwrap();
    let escala = montar_escala(&dados).unwrap();
    let nomes: Vec<&str> = escala.get("atribuicoes").unwrap().lista().iter()
        .map(|a| a.get("cuidador").unwrap().texto()).collect();
    assert_ne!(nomes[0], nomes[1]);
    assert_eq!(escala.get("concentracao_pct").unwrap().num(), 50.0);
}

#[test]
fn dia_invalido_e_rede_vazia_erram() {
    assert!(montar_escala(&analisar(r#"{"cuidadores":[],"tarefas":[]}"#).unwrap()).is_err());
    assert!(montar_escala(&analisar(r#"{"cuidadores":[{"nome":"A","max_horas_semana":1,"dias":["xyz"],"habilidades":[]}],"tarefas":[]}"#).unwrap()).is_err());
}

#[test]
fn mascara_segredo_na_observacao() {
    assert!(!mascarar("token: abc123 anotado").contains("abc123"));
    let escala = montar_escala(&demo_dados()).unwrap();
    assert!(!escala.get("observacao_mascarada").unwrap().texto().contains("nao-ecoar"));
}

#[test]
fn json_ida_e_volta() {
    let v = analisar(r#"{"a":[1,2.5,"é \"x\""],"b":true,"c":null}"#).unwrap();
    let de_novo = analisar(&v.serializar()).unwrap();
    assert_eq!(v, de_novo);
    assert!(analisar("{quebrado").is_err());
}

#[test]
fn grafico_e_pagina() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Cuidadores em Rede"));
    let html = pagina();
    assert!(html.contains("Escala da semana"));
    assert!(html.contains("não substitui orientação médica"));
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    use std::io::{Read, Write};
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara226"))
        .arg("serve").stdout(std::process::Stdio::null()).spawn().expect("subir servidor");
    let mut resposta = String::new();
    for _ in 0..50 {
        if let Ok(mut fluxo) = std::net::TcpStream::connect("127.0.0.1:2260") {
            fluxo.write_all(b"GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            fluxo.read_to_string(&mut resposta).unwrap();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(resposta.contains("\"agente\":\"ara226\""), "health: {}", resposta);
    assert!(resposta.contains("\"porta\":2260"));

    let pedir = |pedido: &str| -> String {
        let mut fluxo = std::net::TcpStream::connect("127.0.0.1:2260").unwrap();
        fluxo.write_all(pedido.as_bytes()).unwrap();
        let mut r = String::new();
        fluxo.read_to_string(&mut r).unwrap();
        r
    };
    assert!(pedir("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n").contains("Cuidadores em Rede"));
    assert!(pedir("GET / HTTP/1.1\r\nHost: x\r\n\r\n").contains("Escala da semana"));
    let corpo = r#"{"pessoa_cuidada":"x","cuidadores":[{"nome":"Ana","relacao":"filha","max_horas_semana":10,"dias":["seg"],"habilidades":[]}],"tarefas":[{"nome":"Companhia","dia":"seg","inicio":"15:00","duracao_h":2,"prioridade":1}]}"#;
    let post = pedir(&format!("POST /api/escala HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}", corpo.len(), corpo));
    assert!(post.contains("\"cuidador\":\"Ana\""), "post: {}", post);
    filho.kill().unwrap();
}
