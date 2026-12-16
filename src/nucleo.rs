//! Núcleo do ARA 226 — Cuidadores em Rede.
//!
//! Distribui tarefas de cuidado entre a rede (família, vizinhos, profissionais)
//! respeitando dias disponíveis, habilidades e teto de horas de cada pessoa.
//! Aponta sobrecarga, tarefas sem cobertura e sugere respiro. Local, offline.

use crate::json::{num, obj, txt, Valor};

pub const DIAS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sab", "dom"];

#[derive(Debug, Clone)]
pub struct Cuidador {
    pub nome: String,
    pub relacao: String,
    pub max_horas: f64,
    pub dias: Vec<String>,
    pub habilidades: Vec<String>,
    pub horas: f64,
    pub tarefas: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Tarefa {
    pub nome: String,
    pub dia: String,
    pub inicio: String,
    pub duracao: f64,
    pub habilidade: String,
    pub prioridade: i64,
}

fn lista_textos(v: Option<&Valor>) -> Vec<String> {
    match v {
        Some(valor) => valor.lista().iter().map(|i| i.texto().to_string()).collect(),
        None => Vec::new(),
    }
}

pub fn mascarar(texto: &str) -> String {
    let mut saida = String::new();
    let mut pular_proxima = false;
    for palavra in texto.split_whitespace() {
        if pular_proxima { pular_proxima = false; continue; }
        let baixo = palavra.to_lowercase();
        if (baixo.starts_with("senha") || baixo.starts_with("token") || baixo.starts_with("segredo"))
            && palavra.contains(':') {
            let chave = palavra.split(':').next().unwrap_or("segredo");
            saida.push_str(&format!("{}: •••• ", chave));
            if palavra.ends_with(':') { pular_proxima = true; }
        } else {
            saida.push_str(palavra);
            saida.push(' ');
        }
    }
    saida.trim().to_string()
}

pub fn montar_escala(dados: &Valor) -> Result<Valor, String> {
    let pessoa = dados.get("pessoa_cuidada").map(|v| v.texto()).unwrap_or("pessoa cuidada");
    let mut cuidadores: Vec<Cuidador> = Vec::new();
    for c in dados.get("cuidadores").map(|v| v.lista()).unwrap_or(&[]) {
        let dias = lista_textos(c.get("dias"));
        for d in &dias {
            if !DIAS.contains(&d.as_str()) { return Err(format!("dia desconhecido: {}", d)); }
        }
        cuidadores.push(Cuidador {
            nome: c.get("nome").map(|v| v.texto().to_string()).unwrap_or_default(),
            relacao: c.get("relacao").map(|v| v.texto().to_string()).unwrap_or_default(),
            max_horas: c.get("max_horas_semana").map(|v| v.num()).unwrap_or(0.0),
            dias,
            habilidades: lista_textos(c.get("habilidades")),
            horas: 0.0,
            tarefas: Vec::new(),
        });
    }
    if cuidadores.is_empty() { return Err("informe ao menos um cuidador".into()); }

    let mut tarefas: Vec<Tarefa> = Vec::new();
    for t in dados.get("tarefas").map(|v| v.lista()).unwrap_or(&[]) {
        let dia = t.get("dia").map(|v| v.texto().to_string()).unwrap_or_default();
        if !DIAS.contains(&dia.as_str()) { return Err(format!("dia desconhecido: {}", dia)); }
        tarefas.push(Tarefa {
            nome: t.get("nome").map(|v| v.texto().to_string()).unwrap_or_default(),
            dia,
            inicio: t.get("inicio").map(|v| v.texto().to_string()).unwrap_or_else(|| "08:00".into()),
            duracao: t.get("duracao_h").map(|v| v.num()).unwrap_or(1.0),
            habilidade: t.get("habilidade").map(|v| v.texto().to_string()).unwrap_or_default(),
            prioridade: t.get("prioridade").map(|v| v.num() as i64).unwrap_or(2),
        });
    }
    // Prioridade alta primeiro; desempate determinístico por dia/início/nome.
    tarefas.sort_by(|a, b| {
        b.prioridade.cmp(&a.prioridade)
            .then(DIAS.iter().position(|d| *d == a.dia).cmp(&DIAS.iter().position(|d| *d == b.dia)))
            .then(a.inicio.cmp(&b.inicio))
            .then(a.nome.cmp(&b.nome))
    });

    let mut atribuicoes: Vec<Valor> = Vec::new();
    let mut sem_cobertura: Vec<Valor> = Vec::new();
    for tarefa in &tarefas {
        // Candidatos: dia disponível, habilidade (se exigida) e teto de horas.
        // Escolhe quem está proporcionalmente menos carregado.
        let mut melhor: Option<usize> = None;
        let mut melhor_carga = f64::MAX;
        for (i, c) in cuidadores.iter().enumerate() {
            if !c.dias.contains(&tarefa.dia) { continue; }
            if !tarefa.habilidade.is_empty() && !c.habilidades.contains(&tarefa.habilidade) { continue; }
            if c.horas + tarefa.duracao > c.max_horas + 1e-9 { continue; }
            let carga = if c.max_horas > 0.0 { c.horas / c.max_horas } else { 1.0 };
            if carga < melhor_carga - 1e-9 { melhor_carga = carga; melhor = Some(i); }
        }
        match melhor {
            Some(i) => {
                cuidadores[i].horas += tarefa.duracao;
                cuidadores[i].tarefas.push(format!("{} {} {}", tarefa.dia, tarefa.inicio, tarefa.nome));
                atribuicoes.push(obj(vec![
                    ("tarefa", txt(&tarefa.nome)), ("dia", txt(&tarefa.dia)),
                    ("inicio", txt(&tarefa.inicio)), ("duracao_h", num(tarefa.duracao)),
                    ("cuidador", txt(&cuidadores[i].nome)),
                ]));
            }
            None => sem_cobertura.push(obj(vec![
                ("tarefa", txt(&tarefa.nome)), ("dia", txt(&tarefa.dia)),
                ("inicio", txt(&tarefa.inicio)),
                ("motivo", txt("ninguém disponível com a habilidade e horas livres")),
            ])),
        }
    }

    let total_horas: f64 = cuidadores.iter().map(|c| c.horas).sum();
    let maior = cuidadores.iter().map(|c| c.horas).fold(0.0_f64, f64::max);
    let concentracao = if total_horas > 0.0 { (maior / total_horas * 100.0).round() } else { 0.0 };

    let mut alertas: Vec<Valor> = Vec::new();
    for c in &cuidadores {
        if c.max_horas > 0.0 && c.horas / c.max_horas >= 0.9 {
            alertas.push(txt(&format!(
                "{} está em {:.0}% do teto semanal — planeje respiro antes de virar exaustão.",
                c.nome, c.horas / c.max_horas * 100.0)));
        }
        if c.dias.len() == 7 && c.horas > 0.0 {
            alertas.push(txt(&format!(
                "{} está disponível os 7 dias: garanta ao menos um dia inteiro de folga.", c.nome)));
        }
    }
    if concentracao >= 60.0 && cuidadores.len() > 1 {
        alertas.push(txt(&format!(
            "Uma pessoa concentra {:.0}% das horas. Rede boa distribui: peça ajuda específica e pequena.",
            concentracao)));
    }
    if !sem_cobertura.is_empty() {
        alertas.push(txt("Há tarefas sem cobertura: amplie a rede ou renegocie horários antes da semana começar."));
    }

    let rede: Vec<Valor> = cuidadores.iter().map(|c| obj(vec![
        ("nome", txt(&c.nome)), ("relacao", txt(&c.relacao)),
        ("horas", num((c.horas * 10.0).round() / 10.0)),
        ("max_horas_semana", num(c.max_horas)),
        ("uso_pct", num(if c.max_horas > 0.0 { (c.horas / c.max_horas * 100.0).round() } else { 0.0 })),
        ("tarefas", Valor::Lista(c.tarefas.iter().map(|t| txt(t)).collect())),
    ])).collect();

    Ok(obj(vec![
        ("pessoa_cuidada", txt(pessoa)),
        ("atribuicoes", Valor::Lista(atribuicoes)),
        ("sem_cobertura", Valor::Lista(sem_cobertura)),
        ("rede", Valor::Lista(rede)),
        ("total_horas", num((total_horas * 10.0).round() / 10.0)),
        ("concentracao_pct", num(concentracao)),
        ("alertas", Valor::Lista(alertas)),
        ("observacao_mascarada", txt(&mascarar(dados.get("observacao").map(|v| v.texto()).unwrap_or("")))),
    ]))
}

pub fn demo_dados() -> Valor {
    crate::json::analisar(DEMO_JSON).expect("demo válida")
}

pub const DEMO_JSON: &str = r#"{
  "pessoa_cuidada": "Dona Rosa (fictícia), 82 anos",
  "cuidadores": [
    {"nome": "Marina (filha, fictícia)", "relacao": "filha", "max_horas_semana": 14,
     "dias": ["seg","ter","qua","qui","sex","sab","dom"], "habilidades": ["medicação","banho","companhia"]},
    {"nome": "Paulo (filho, fictício)", "relacao": "filho", "max_horas_semana": 8,
     "dias": ["sab","dom","qua"], "habilidades": ["transporte","companhia","compras"]},
    {"nome": "Cleusa (vizinha, fictícia)", "relacao": "vizinha", "max_horas_semana": 5,
     "dias": ["seg","qua","sex"], "habilidades": ["companhia","compras"]},
    {"nome": "Enf. Rita (fictícia)", "relacao": "profissional", "max_horas_semana": 6,
     "dias": ["ter","qui"], "habilidades": ["medicação","curativo","banho"]}
  ],
  "tarefas": [
    {"nome": "Medicação da manhã", "dia": "seg", "inicio": "08:00", "duracao_h": 0.5, "habilidade": "medicação", "prioridade": 3},
    {"nome": "Banho assistido", "dia": "ter", "inicio": "09:00", "duracao_h": 1.0, "habilidade": "banho", "prioridade": 3},
    {"nome": "Curativo", "dia": "qui", "inicio": "10:00", "duracao_h": 1.0, "habilidade": "curativo", "prioridade": 3},
    {"nome": "Consulta + transporte", "dia": "qua", "inicio": "14:00", "duracao_h": 3.0, "habilidade": "transporte", "prioridade": 3},
    {"nome": "Compras da semana", "dia": "sab", "inicio": "09:00", "duracao_h": 2.0, "habilidade": "compras", "prioridade": 2},
    {"nome": "Companhia e caminhada", "dia": "sex", "inicio": "16:00", "duracao_h": 2.0, "habilidade": "companhia", "prioridade": 1},
    {"nome": "Companhia domingo", "dia": "dom", "inicio": "15:00", "duracao_h": 3.0, "habilidade": "companhia", "prioridade": 1},
    {"nome": "Medicação da noite", "dia": "dom", "inicio": "20:00", "duracao_h": 0.5, "habilidade": "medicação", "prioridade": 3}
  ],
  "observacao": "senha do portão anotada à parte; token: nao-ecoar"
}"#;

pub fn demo_texto() -> String {
    let escala = montar_escala(&demo_dados()).expect("demo");
    let mut linhas = vec![
        "ARA 226 — Cuidadores em Rede · demo (dados fictícios, offline)".to_string(),
        format!("Pessoa cuidada: {}", escala.get("pessoa_cuidada").unwrap().texto()),
    ];
    for a in escala.get("atribuicoes").unwrap().lista() {
        linhas.push(format!("- {} {} · {} → {}",
            a.get("dia").unwrap().texto(), a.get("inicio").unwrap().texto(),
            a.get("tarefa").unwrap().texto(), a.get("cuidador").unwrap().texto()));
    }
    for c in escala.get("rede").unwrap().lista() {
        linhas.push(format!("{}: {:.1}h de {:.0}h ({:.0}%)",
            c.get("nome").unwrap().texto(), c.get("horas").unwrap().num(),
            c.get("max_horas_semana").unwrap().num(), c.get("uso_pct").unwrap().num()));
    }
    linhas.push(format!("Total: {:.1}h · concentração na pessoa mais carregada: {:.0}%",
        escala.get("total_horas").unwrap().num(), escala.get("concentracao_pct").unwrap().num()));
    for alerta in escala.get("alertas").unwrap().lista() {
        linhas.push(format!("⚠ {}", alerta.texto()));
    }
    linhas.join("\n") + "\n"
}
