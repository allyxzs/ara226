<p align="center"><img src="assets/demo.gif" alt="ARA 226 em ação" width="880"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 226" width="96"></p>

# ARA 226 — Cuidadores em Rede

> **Cuidar de alguém não precisa — nem deve — ser tarefa de uma pessoa só.**

Apoio e coordenação para quem cuida: monta a escala semanal da rede
(família, vizinhos, profissionais) respeitando dias, habilidades e o teto
de horas de cada pessoa. **Local e privado**, Rust só com a biblioteca
padrão, zero crates.

![Print da interface](assets/print.png)

## O que faz

- **Escala automática**: tarefas por prioridade, atribuídas a quem está
  disponível no dia, tem a habilidade e está proporcionalmente menos
  carregado — nunca acima do teto semanal combinado.
- **Tarefas sem cobertura** aparecem explicitamente, com o motivo, antes de
  a semana começar (não no meio dela).
- **Alertas de sobrecarga**: quem está perto do teto, quem está disponível
  os 7 dias sem folga e concentração de horas numa pessoa só.
- **Rede em nós**: carga de cada cuidador vs. teto, com respiro em pauta.
- Segredos na observação (senha/token) são **mascarados** na saída.

## Demo (saída real, determinística e offline)

```
ARA 226 — Cuidadores em Rede · demo (dados fictícios, offline)
Pessoa cuidada: Dona Rosa (fictícia), 82 anos
- seg 08:00 · Medicação da manhã → Marina (filha, fictícia)
- ter 09:00 · Banho assistido → Enf. Rita (fictícia)
- qua 14:00 · Consulta + transporte → Paulo (filho, fictício)
- qui 10:00 · Curativo → Enf. Rita (fictícia)
- dom 20:00 · Medicação da noite → Marina (filha, fictícia)
- sab 09:00 · Compras da semana → Paulo (filho, fictício)
- sex 16:00 · Companhia e caminhada → Cleusa (vizinha, fictícia)
- dom 15:00 · Companhia domingo → Marina (filha, fictícia)
Marina (filha, fictícia): 4.0h de 14h (29%)
Paulo (filho, fictício): 5.0h de 8h (63%)
Cleusa (vizinha, fictícia): 2.0h de 5h (40%)
Enf. Rita (fictícia): 2.0h de 6h (33%)
Total: 13.0h · concentração na pessoa mais carregada: 38%
⚠ Marina (filha, fictícia) está disponível os 7 dias: garanta ao menos um dia inteiro de folga.
```

## Carga da rede

![Gráfico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara226 demo
./bin/ara226 escala exemplo/rede-exemplo.json
./bin/ara226 grafico assets/grafico.svg
./bin/ara226 serve        # http://127.0.0.1:2260
make check                # testes + gráfico byte a byte
```

## API local (127.0.0.1:2260)

- `GET /api/health` → `{"ok": true, "agente": "ara226", "porta": 2260}`
- `GET /api/demo` → demo + escala de exemplo
- `POST /api/escala` com `{"pessoa_cuidada": "...", "cuidadores": [...], "tarefas": [...]}`

## Testes

9 testes de integração (cargo test): atribuição por habilidade/dia, teto de
horas, distribuição equilibrada, mascaramento, JSON, gráfico/página e
servidor HTTP (health/demo/POST/página).

## Privacidade e ressalva de saúde

Nada sai da máquina; dados de exemplo são fictícios. É uma ferramenta de
**organização da rede de apoio** — não substitui orientação médica, de
enfermagem, fisioterapia ou assistência social, nem avalia o estado de
saúde de quem é cuidado ou de quem cuida. Em emergência, procure o serviço
de saúde.

## Licença

MIT © 2026 allyxzs
