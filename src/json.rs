//! JSON mínimo (só std): parser e serialização suficientes para o agente.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self { Valor::Objeto(m) => m.get(chave), _ => None }
    }
    pub fn texto(&self) -> &str {
        match self { Valor::Texto(s) => s, _ => "" }
    }
    pub fn num(&self) -> f64 {
        match self { Valor::Num(n) => *n, _ => 0.0 }
    }
    pub fn lista(&self) -> &[Valor] {
        match self { Valor::Lista(l) => l, _ => &[] }
    }
    pub fn serializar(&self) -> String {
        match self {
            Valor::Nulo => "null".into(),
            Valor::Bool(b) => b.to_string(),
            Valor::Num(n) => {
                if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{:.2}", n) }
            }
            Valor::Texto(s) => escapar(s),
            Valor::Lista(l) => format!("[{}]", l.iter().map(|v| v.serializar()).collect::<Vec<_>>().join(",")),
            Valor::Objeto(m) => format!("{{{}}}", m.iter()
                .map(|(k, v)| format!("{}:{}", escapar(k), v.serializar()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn obj(pares: Vec<(&str, Valor)>) -> Valor {
    Valor::Objeto(pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
pub fn txt(s: &str) -> Valor { Valor::Texto(s.to_string()) }
pub fn num(n: f64) -> Valor { Valor::Num(n) }

struct Parser<'a> { bytes: &'a [u8], pos: usize }

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() { self.pos += 1; }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.bytes.get(self.pos) {
            Some(b'{') => {
                self.pos += 1;
                let mut mapa = BTreeMap::new();
                loop {
                    self.espacos();
                    if self.bytes.get(self.pos) == Some(&b'}') { self.pos += 1; break; }
                    let chave = match self.valor()? { Valor::Texto(s) => s, _ => return Err("chave esperada".into()) };
                    self.espacos();
                    if self.bytes.get(self.pos) != Some(&b':') { return Err("':' esperado".into()); }
                    self.pos += 1;
                    let v = self.valor()?;
                    mapa.insert(chave, v);
                    self.espacos();
                    if self.bytes.get(self.pos) == Some(&b',') { self.pos += 1; }
                }
                Ok(Valor::Objeto(mapa))
            }
            Some(b'[') => {
                self.pos += 1;
                let mut lista = Vec::new();
                loop {
                    self.espacos();
                    if self.bytes.get(self.pos) == Some(&b']') { self.pos += 1; break; }
                    lista.push(self.valor()?);
                    self.espacos();
                    if self.bytes.get(self.pos) == Some(&b',') { self.pos += 1; }
                }
                Ok(Valor::Lista(lista))
            }
            Some(b'"') => Ok(Valor::Texto(self.texto()?)),
            Some(b't') => { self.literal("true")?; Ok(Valor::Bool(true)) }
            Some(b'f') => { self.literal("false")?; Ok(Valor::Bool(false)) }
            Some(b'n') => { self.literal("null")?; Ok(Valor::Nulo) }
            Some(_) => self.numero(),
            None => Err("fim inesperado".into()),
        }
    }
    fn literal(&mut self, lit: &str) -> Result<(), String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len(); Ok(())
        } else { Err(format!("literal inválido, esperado {}", lit)) }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("");
        trecho.parse::<f64>().map(Valor::Num).map_err(|_| "número inválido".to_string())
    }
    fn texto(&mut self) -> Result<String, String> {
        self.pos += 1; // aspas
        let mut out = String::new();
        loop {
            match self.bytes.get(self.pos) {
                None => return Err("texto não fechado".into()),
                Some(b'"') => { self.pos += 1; break; }
                Some(b'\\') => {
                    self.pos += 1;
                    match self.bytes.get(self.pos) {
                        Some(b'n') => out.push('\n'),
                        Some(b't') => out.push('\t'),
                        Some(b'r') => out.push('\r'),
                        Some(b'u') => {
                            let hex = std::str::from_utf8(&self.bytes[self.pos + 1..self.pos + 5])
                                .map_err(|_| "unicode inválido")?;
                            let codigo = u32::from_str_radix(hex, 16).map_err(|_| "unicode inválido")?;
                            out.push(char::from_u32(codigo).unwrap_or('?'));
                            self.pos += 4;
                        }
                        Some(&c) => out.push(c as char),
                        None => return Err("escape incompleto".into()),
                    }
                    self.pos += 1;
                }
                Some(_) => {
                    let resto = std::str::from_utf8(&self.bytes[self.pos..]).map_err(|_| "utf8 inválido")?;
                    let c = resto.chars().next().unwrap();
                    out.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
        Ok(out)
    }
}

pub fn analisar(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: entrada.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.espacos();
    if p.pos != entrada.len() { return Err("conteúdo extra após o JSON".into()); }
    Ok(v)
}
