//! JSON mínimo (só stdlib): leitura das decisões e escrita das respostas.
use crate::auditoria::{Auditoria, Contestacao, Decisao};

pub fn escapar(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

fn campo_str(obj: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let pos = obj.find(&chave)? + chave.len();
    let resto = obj[pos..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut o = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(o),
            '\\' => match chars.next()? {
                'n' => o.push('\n'),
                't' => o.push('\t'),
                outro => o.push(outro),
            },
            c => o.push(c),
        }
    }
    None
}

fn campo_bool(obj: &str, campo: &str) -> Option<bool> {
    let chave = format!("\"{}\"", campo);
    let pos = obj.find(&chave)? + chave.len();
    let resto = obj[pos..].trim_start().strip_prefix(':')?.trim_start();
    if resto.starts_with("true") { Some(true) }
    else if resto.starts_with("false") { Some(false) }
    else { None }
}

fn campo_num(obj: &str, campo: &str) -> Option<f64> {
    let chave = format!("\"{}\"", campo);
    let pos = obj.find(&chave)? + chave.len();
    let resto = obj[pos..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

/// Aceita `[{...}, ...]` ou `{"decisoes":[{...}]}` com campos simples.
pub fn analisar_decisoes(texto: &str) -> Result<Vec<Decisao>, String> {
    let mut v = Vec::new();
    for trecho in texto.split('{').skip(1) {
        let obj = trecho.split('}').next().unwrap_or("");
        if !obj.contains("\"grupo\"") { continue; }
        v.push(Decisao {
            id: campo_str(obj, "id").ok_or("decisão sem id")?,
            grupo: campo_str(obj, "grupo").ok_or("decisão sem grupo")?,
            aprovado: campo_bool(obj, "aprovado").ok_or("decisão sem aprovado")?,
            qualificado: campo_bool(obj, "qualificado").unwrap_or(false),
            pontuacao: campo_num(obj, "pontuacao").unwrap_or(0.5),
            dado_faltante: campo_bool(obj, "dado_faltante").unwrap_or(false),
        });
    }
    if v.is_empty() {
        return Err("nenhuma decisão encontrada no JSON".into());
    }
    Ok(v)
}

pub fn campo_texto(corpo: &str, campo: &str) -> Option<String> { campo_str(corpo, campo) }

pub fn auditoria_json(a: &Auditoria) -> String {
    let grupos: Vec<String> = a.grupos.iter().map(|g| format!(
        "{{\"grupo\":\"{}\",\"total\":{},\"aprovados\":{},\"taxa_aprovacao\":{:.4},\"tpr\":{:.4},\"fpr\":{:.4},\"precisao\":{:.4}}}",
        escapar(&g.grupo), g.total, g.aprovados, g.taxa_aprovacao,
        g.taxa_verdadeiro_positivo, g.taxa_falso_positivo, g.precisao
    )).collect();
    let alertas: Vec<String> = a.alertas.iter().map(|x| format!("\"{}\"", escapar(x))).collect();
    format!(
        "{{\"simulacao\":true,\"total\":{},\"grupos\":[{}],\"razao_disparidade\":{:.4},\"diferenca_paridade\":{:.4},\"diferenca_oportunidade\":{:.4},\"passa_quatro_quintos\":{},\"veredito\":\"{}\",\"alertas\":[{}]}}",
        a.total, grupos.join(","), a.razao_disparidade, a.diferenca_paridade,
        a.diferenca_oportunidade, a.passa_quatro_quintos, escapar(&a.veredito), alertas.join(",")
    )
}

pub fn contestacao_json(c: &Contestacao) -> String {
    let passos: Vec<String> = c.passos.iter().map(|p| format!("\"{}\"", escapar(p))).collect();
    format!(
        "{{\"simulacao\":true,\"id\":\"{}\",\"grupo\":\"{}\",\"decisao_original\":\"{}\",\"desfecho_simulado\":\"{}\",\"passos\":[{}],\"explicacao\":\"{}\"}}",
        escapar(&c.id), escapar(&c.grupo), escapar(&c.decisao_original),
        escapar(&c.desfecho_simulado), passos.join(","), escapar(&c.explicacao)
    )
}
