//! Núcleo de auditoria: métricas de equidade sobre decisões fictícias.
//! Grupos são rótulos inventados (Alfa/Beta/Gama); nenhum dado real.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Decisao {
    pub id: String,
    pub grupo: String,
    pub aprovado: bool,
    /// Rótulo de referência fictício (a pessoa "merecia" aprovação).
    pub qualificado: bool,
    pub pontuacao: f64,
    pub dado_faltante: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MetricasGrupo {
    pub grupo: String,
    pub total: usize,
    pub aprovados: usize,
    pub taxa_aprovacao: f64,
    pub taxa_verdadeiro_positivo: f64,
    pub taxa_falso_positivo: f64,
    pub precisao: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Auditoria {
    pub total: usize,
    pub grupos: Vec<MetricasGrupo>,
    /// menor taxa / maior taxa (1,0 = paridade perfeita).
    pub razao_disparidade: f64,
    pub diferenca_paridade: f64,
    pub diferenca_oportunidade: f64,
    /// Regra dos quatro quintos: razão >= 0,8 não dispara o alerta clássico.
    pub passa_quatro_quintos: bool,
    pub veredito: String,
    pub alertas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Contestacao {
    pub id: String,
    pub grupo: String,
    pub decisao_original: String,
    pub desfecho_simulado: String,
    pub passos: Vec<String>,
    pub explicacao: String,
}

pub fn validar(decisoes: &[Decisao]) -> Result<(), String> {
    if decisoes.is_empty() {
        return Err("nenhuma decisão para auditar".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for d in decisoes {
        if d.id.trim().is_empty() || d.grupo.trim().is_empty() {
            return Err("decisão sem id ou sem grupo".into());
        }
        if !(0.0..=1.0).contains(&d.pontuacao) {
            return Err(format!("pontuação fora de 0..1 em {}", d.id));
        }
        if !ids.insert(d.id.clone()) {
            return Err(format!("id duplicado: {}", d.id));
        }
    }
    Ok(())
}

pub fn auditar(decisoes: &[Decisao]) -> Result<Auditoria, String> {
    validar(decisoes)?;
    // BTreeMap: ordem alfabética estável dos grupos (determinístico).
    let mut por_grupo: BTreeMap<&str, Vec<&Decisao>> = BTreeMap::new();
    for d in decisoes {
        por_grupo.entry(d.grupo.as_str()).or_default().push(d);
    }
    let mut grupos = Vec::new();
    for (grupo, itens) in &por_grupo {
        let total = itens.len();
        let aprovados = itens.iter().filter(|d| d.aprovado).count();
        let tp = itens.iter().filter(|d| d.aprovado && d.qualificado).count();
        let fp = itens.iter().filter(|d| d.aprovado && !d.qualificado).count();
        let fnn = itens.iter().filter(|d| !d.aprovado && d.qualificado).count();
        let tn = itens.iter().filter(|d| !d.aprovado && !d.qualificado).count();
        grupos.push(MetricasGrupo {
            grupo: grupo.to_string(),
            total,
            aprovados,
            taxa_aprovacao: aprovados as f64 / total as f64,
            taxa_verdadeiro_positivo: if tp + fnn > 0 { tp as f64 / (tp + fnn) as f64 } else { 0.0 },
            taxa_falso_positivo: if fp + tn > 0 { fp as f64 / (fp + tn) as f64 } else { 0.0 },
            precisao: if aprovados > 0 { tp as f64 / aprovados as f64 } else { 0.0 },
        });
    }
    let maior = grupos.iter().map(|g| g.taxa_aprovacao).fold(0.0f64, f64::max);
    let menor = grupos.iter().map(|g| g.taxa_aprovacao).fold(1.0f64, f64::min);
    let razao = if maior > 0.0 { menor / maior } else { 1.0 };
    let tpr_max = grupos.iter().map(|g| g.taxa_verdadeiro_positivo).fold(0.0f64, f64::max);
    let tpr_min = grupos.iter().map(|g| g.taxa_verdadeiro_positivo).fold(1.0f64, f64::min);
    let passa = razao >= 0.8;
    let mut alertas = Vec::new();
    if !passa {
        alertas.push(format!(
            "razão de disparidade {} abaixo de 0,800 (regra dos quatro quintos)",
            fmt3(razao)
        ));
    }
    if tpr_max - tpr_min > 0.1 {
        alertas.push(format!(
            "diferença de oportunidade {}: qualificados de um grupo são aprovados bem menos",
            fmt3(tpr_max - tpr_min)
        ));
    }
    for g in &grupos {
        if g.total < 30 {
            alertas.push(format!("grupo {} tem só {} casos: métrica instável", g.grupo, g.total));
        }
    }
    let veredito = if alertas.iter().any(|a| a.contains("quatro quintos")) {
        "ALERTA (simulado): disparidade relevante — investigar causas antes de usar o sistema"
    } else if alertas.is_empty() {
        "SEM ALERTA (simulado): taxas próximas entre os grupos fictícios"
    } else {
        "ATENÇÃO (simulado): sinais a investigar, sem disparidade clássica"
    }
    .to_string();
    Ok(Auditoria {
        total: decisoes.len(),
        grupos,
        razao_disparidade: razao,
        diferenca_paridade: maior - menor,
        diferenca_oportunidade: tpr_max - tpr_min,
        passa_quatro_quintos: passa,
        veredito,
        alertas,
    })
}

/// Contestação simulada e rotulada: nunca reverte decisão real, apenas
/// mostra o caminho de revisão que um sistema contestável deveria oferecer.
pub fn contestar(decisoes: &[Decisao], id: &str, motivo: &str) -> Result<Contestacao, String> {
    validar(decisoes)?;
    let d = decisoes
        .iter()
        .find(|d| d.id == id)
        .ok_or_else(|| format!("decisão {} não encontrada", id))?;
    let mut passos = vec![
        format!("1. protocolo registrado (motivo: {})", if motivo.trim().is_empty() { "não informado" } else { motivo.trim() }),
        format!("2. explicação da decisão: pontuação {:.2}, limiar fictício 0,50", d.pontuacao),
        "3. conferência dos dados de entrada e de possíveis erros".to_string(),
        "4. revisão por pessoa responsável, com poder de reverter".to_string(),
        "5. resposta fundamentada e registrada na trilha de auditoria".to_string(),
    ];
    let (desfecho, explicacao) = if d.aprovado {
        ("sem objeto: decisão já favorável (simulado)",
         "A contestação é registrada, mas não há prejuízo a rever neste caso fictício.")
    } else if d.dado_faltante {
        passos.insert(2, "2b. dado faltante detectado: pedir complementação antes de julgar".into());
        ("corrigir dado e reavaliar (simulado)",
         "Havia dado faltante; o caminho justo é completar a informação e rodar de novo, não manter a negativa.")
    } else if d.pontuacao >= 0.45 {
        ("revisão humana recomendada (simulado)",
         "Pontuação perto do limiar: margem pequena demais para negativa automática sem olhar humano.")
    } else {
        ("manter com explicação detalhada (simulado)",
         "Longe do limiar e sem dado faltante; mantém-se a decisão fictícia, mas a pessoa recebe os fatores e como melhorar.")
    };
    Ok(Contestacao {
        id: d.id.clone(),
        grupo: d.grupo.clone(),
        decisao_original: if d.aprovado { "aprovado".into() } else { "negado".into() },
        desfecho_simulado: desfecho.into(),
        passos,
        explicacao: explicacao.into(),
    })
}

pub fn fmt3(v: f64) -> String { format!("{:.3}", v).replace('.', ",") }
pub fn pct(v: f64) -> String { format!("{:.1}%", v * 100.0).replace('.', ",") }

pub fn relatorio(a: &Auditoria) -> String {
    let mut s = String::new();
    s.push_str("ARA 987 · Justiça Algorítmica — auditoria simulada (dados fictícios)\n");
    s.push_str("Referência fixa da demo: 2026-12-16 · grupos inventados Alfa/Beta/Gama\n\n");
    s.push_str(&format!("Decisões auditadas: {}\n\n", a.total));
    s.push_str("grupo   casos  aprov.  taxa    TPR     FPR     precisão\n");
    for g in &a.grupos {
        s.push_str(&format!(
            "{:<7} {:>5}  {:>6}  {:>6}  {:>6}  {:>6}  {:>6}\n",
            g.grupo, g.total, g.aprovados, pct(g.taxa_aprovacao),
            pct(g.taxa_verdadeiro_positivo), pct(g.taxa_falso_positivo), pct(g.precisao)
        ));
    }
    s.push_str(&format!(
        "\nRazão de disparidade (menor/maior taxa): {}\nDiferença de paridade: {}\nDiferença de oportunidade (TPR): {}\nQuatro quintos (>= 0,800): {}\n\nVeredito: {}\n",
        fmt3(a.razao_disparidade), fmt3(a.diferenca_paridade),
        fmt3(a.diferenca_oportunidade),
        if a.passa_quatro_quintos { "passa" } else { "NÃO passa" },
        a.veredito
    ));
    for alerta in &a.alertas {
        s.push_str(&format!("- alerta: {}\n", alerta));
    }
    s.push_str("\nSimulação rotulada: métricas descrevem este conjunto fictício.\nDisparidade não prova discriminação nem ausência dela prova justiça;\né sinal para investigar dados, rótulos, limiar e contexto com pessoas.\n");
    s
}
