//! Página do ARA 226: verde escuro + lima, escala semanal e rede em nós.
use crate::nucleo::{demo_dados, montar_escala};

pub fn pagina() -> String {
    let escala = montar_escala(&demo_dados()).expect("demo");
    let mut cartoes = String::new();
    for c in escala.get("rede").unwrap().lista() {
        let tarefas: Vec<String> = c.get("tarefas").unwrap().lista().iter()
            .map(|t| format!("<li>{}</li>", t.texto())).collect();
        cartoes.push_str(&format!(
            "<article class=\"no\"><h3>{}</h3><p class=\"rel\">{}</p>\
             <p><span class=\"grande\">{:.1}h</span> de {:.0}h ({:.0}%)</p>\
             <div class=\"barra\"><i style=\"width:{:.0}%\"></i></div><ul>{}</ul></article>",
            c.get("nome").unwrap().texto(), c.get("relacao").unwrap().texto(),
            c.get("horas").unwrap().num(), c.get("max_horas_semana").unwrap().num(),
            c.get("uso_pct").unwrap().num(), c.get("uso_pct").unwrap().num(),
            tarefas.join("")));
    }
    let mut linhas = String::new();
    for a in escala.get("atribuicoes").unwrap().lista() {
        linhas.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            a.get("dia").unwrap().texto(), a.get("inicio").unwrap().texto(),
            a.get("tarefa").unwrap().texto(), a.get("cuidador").unwrap().texto()));
    }
    let alertas: Vec<String> = escala.get("alertas").unwrap().lista().iter()
        .map(|a| format!("<li>{}</li>", a.texto())).collect();

    format!(r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 226 — Cuidadores em Rede</title><style>
body{{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(1000px 520px at 15% -10%,#14532d,#071a0d 62%);color:#ecfccb}}
main{{max-width:1100px;margin:auto;padding:28px}}h1{{font-size:40px;margin:4px 0}}.sub{{color:#bef264}}
.pilula{{display:inline-block;border:1px solid #a3e635;color:#d9f99d;border-radius:999px;padding:3px 12px}}
.rede{{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:14px;margin:18px 0}}
.no{{background:rgba(20,40,14,.72);border:1px solid #3f6212;border-radius:22px;padding:18px;backdrop-filter:blur(8px)}}
.no h3{{margin:0;color:#ecfccb}}.rel{{color:#a3e635;margin:2px 0}}.grande{{font-size:34px;font-weight:800;color:#a3e635}}
.barra{{height:10px;background:#1a2e12;border-radius:99px;overflow:hidden}}.barra i{{display:block;height:100%;background:linear-gradient(90deg,#65a30d,#a3e635)}}
table{{width:100%;border-collapse:collapse;background:rgba(20,40,14,.72);border-radius:18px;overflow:hidden}}
td,th{{padding:11px 14px;border-bottom:1px solid #365314;text-align:left}}th{{color:#bef264}}
textarea{{width:100%;background:#0a1f0e;color:#ecfccb;border:1px solid #3f6212;border-radius:14px;padding:12px}}
button{{background:#a3e635;color:#071a0d;border:0;border-radius:999px;padding:12px 22px;font-weight:700;cursor:pointer}}
pre{{white-space:pre-wrap;background:#0a1f0e;border-radius:14px;padding:14px}}
</style></head><body><main>
<span class="pilula">ARA 226 · local e privado · 127.0.0.1:2260</span>
<h1>Cuidadores em Rede</h1>
<p class="sub">Apoio e coordenação para quem cuida de alguém — escala justa, teto de horas e respiro, sem uma pessoa só carregando tudo.</p>
<section class="rede">{cartoes}</section>
<h2>Escala da semana (demo fictícia)</h2>
<table><tr><th>Dia</th><th>Hora</th><th>Tarefa</th><th>Quem</th></tr>{linhas}</table>
<h2>Alertas da rede</h2><ul>{alertas}</ul>
<h2>Montar minha escala</h2>
<p class="sub">Cole o JSON da sua rede (cuidadores, dias, habilidades, tarefas). Nada sai da máquina.</p>
<textarea id="entrada" rows="8">{{"pessoa_cuidada":"exemplo","cuidadores":[{{"nome":"Ana","relacao":"filha","max_horas_semana":10,"dias":["seg","qua"],"habilidades":["companhia"]}}],"tarefas":[{{"nome":"Companhia","dia":"seg","inicio":"15:00","duracao_h":2,"habilidade":"companhia","prioridade":1}}]}}</textarea>
<p><button id="montar">Montar escala</button></p><pre id="saida"></pre>
<p class="sub">Organização da rede de apoio — não substitui orientação médica, de enfermagem ou de assistência social.</p>
<script>
document.getElementById("montar").addEventListener("click",async()=>{{
 const r=await fetch("/api/escala",{{method:"POST",headers:{{"Content-Type":"application/json"}},body:document.getElementById("entrada").value}});
 document.getElementById("saida").textContent=JSON.stringify(await r.json(),null,2);
}});
</script></main></body></html>"#, cartoes = cartoes, linhas = linhas, alertas = alertas.join(""))
}
