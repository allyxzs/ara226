//! Gráfico SVG determinístico: horas por cuidador vs. teto semanal.
use crate::nucleo::{demo_dados, montar_escala};

pub fn grafico_svg() -> String {
    let escala = montar_escala(&demo_dados()).expect("demo");
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"400\" viewBox=\"0 0 920 400\">\n\
         <rect width=\"920\" height=\"400\" fill=\"#071a0d\"/>\n\
         <text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"24\" fill=\"#ecfccb\">Cuidadores em Rede — carga da semana</text>\n");
    let mut y = 92;
    for c in escala.get("rede").unwrap().lista() {
        let nome = c.get("nome").unwrap().texto();
        let horas = c.get("horas").unwrap().num();
        let teto = c.get("max_horas_semana").unwrap().num();
        let largura_teto = teto * 34.0;
        let largura = horas * 34.0;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#bef264\">{}</text>\n",
            y + 16, nome));
        s.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"{:.1}\" height=\"20\" rx=\"10\" fill=\"#1a2e12\" stroke=\"#3f6212\"/>\n",
            y, largura_teto));
        s.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"{:.1}\" height=\"20\" rx=\"10\" fill=\"#a3e635\"/>\n",
            y, largura));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#d9f99d\">{:.1}h / {:.0}h</text>\n",
            342.0 + largura_teto, y + 16, horas, teto));
        y += 58;
    }
    s.push_str("<text x=\"36\" y=\"372\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#84cc16\">Barra cheia = teto combinado. Quem cuida também precisa de respiro.</text>\n</svg>\n");
    s
}
