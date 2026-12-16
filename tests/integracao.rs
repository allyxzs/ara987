use ara987::auditoria::{auditar, contestar, Decisao};
use ara987::exemplo::decisoes_exemplo;
use ara987::grafico::grafico_svg;
use ara987::json::analisar_decisoes;
use ara987::web::rotear;

fn quase(a: f64, b: f64) -> bool { (a - b).abs() < 0.0005 }

#[test]
fn demo_tem_120_decisoes_e_tres_grupos() {
    let a = auditar(&decisoes_exemplo()).unwrap();
    assert_eq!(a.total, 120);
    assert_eq!(a.grupos.len(), 3);
    assert!(a.grupos.iter().all(|g| g.total == 40));
}

#[test]
fn taxas_da_demo_batem_com_o_desenho() {
    let a = auditar(&decisoes_exemplo()).unwrap();
    assert!(quase(a.grupos[0].taxa_aprovacao, 0.75)); // Alfa
    assert!(quase(a.grupos[1].taxa_aprovacao, 0.50)); // Beta
    assert!(quase(a.grupos[2].taxa_aprovacao, 0.70)); // Gama
}

#[test]
fn disparidade_dispara_quatro_quintos() {
    let a = auditar(&decisoes_exemplo()).unwrap();
    assert!(quase(a.razao_disparidade, 0.6667));
    assert!(!a.passa_quatro_quintos);
    assert!(a.veredito.contains("ALERTA"));
}

#[test]
fn tpr_e_fpr_calculados() {
    let a = auditar(&decisoes_exemplo()).unwrap();
    assert!(quase(a.grupos[0].taxa_verdadeiro_positivo, 27.0 / 32.0));
    assert!(quase(a.grupos[1].taxa_falso_positivo, 2.0 / 12.0));
    assert!(quase(a.diferenca_oportunidade, 27.0 / 32.0 - 18.0 / 28.0));
}

#[test]
fn grupos_iguais_passam_sem_alerta() {
    let mut v = Vec::new();
    for grupo in ["X", "Y"] {
        for i in 0..40 {
            v.push(Decisao { id: format!("{}-{}", grupo, i), grupo: grupo.into(),
                aprovado: i < 20, qualificado: i < 25, pontuacao: 0.6, dado_faltante: false });
        }
    }
    let a = auditar(&v).unwrap();
    assert!(quase(a.razao_disparidade, 1.0));
    assert!(a.passa_quatro_quintos);
    assert!(a.alertas.is_empty());
}

#[test]
fn validacao_rejeita_vazio_duplicado_e_pontuacao() {
    assert!(auditar(&[]).is_err());
    let d = Decisao { id: "A".into(), grupo: "G".into(), aprovado: true,
        qualificado: true, pontuacao: 1.5, dado_faltante: false };
    assert!(auditar(&[d.clone()]).is_err());
    let ok = Decisao { pontuacao: 0.5, ..d };
    assert!(auditar(&[ok.clone(), ok]).is_err());
}

#[test]
fn contestacao_tem_passos_e_desfecho() {
    let decisoes = decisoes_exemplo();
    let negado = decisoes.iter().find(|d| !d.aprovado).unwrap();
    let c = contestar(&decisoes, &negado.id, "dado incorreto").unwrap();
    assert_eq!(c.decisao_original, "negado");
    assert!(c.passos.len() >= 5);
    assert!(c.desfecho_simulado.contains("simulado"));
    assert!(contestar(&decisoes, "D999", "").is_err());
}

#[test]
fn json_de_exemplo_e_lido() {
    let texto = std::fs::read_to_string("exemplo/decisoes.json").unwrap();
    let v = analisar_decisoes(&texto).unwrap();
    assert_eq!(v.len(), 12);
    assert!(auditar(&v).is_ok());
    assert!(analisar_decisoes("[]").is_err());
}

#[test]
fn grafico_e_deterministico_e_rotulado() {
    let a = auditar(&decisoes_exemplo()).unwrap();
    let s1 = grafico_svg(&a);
    assert_eq!(s1, grafico_svg(&a));
    assert!(s1.contains("simulado"));
    assert!(s1.contains("quatro quintos"));
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let (st, _, corpo) = rotear("GET", "/api/health", "");
    assert!(st.starts_with("200"));
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"porta\":9870"));
    let (st, _, corpo) = rotear("GET", "/api/demo", "");
    assert!(st.starts_with("200") && corpo.contains("razao_disparidade"));
    let (st, _, corpo) = rotear("POST", "/api/contestar", "{\"id\":\"D065\",\"motivo\":\"x\"}");
    assert!(st.starts_with("200") && corpo.contains("desfecho_simulado"));
    let (st, _, corpo) = rotear("POST", "/api/auditar",
        "[{\"id\":\"A1\",\"grupo\":\"Alfa\",\"aprovado\":true,\"qualificado\":true,\"pontuacao\":0.9}]");
    assert!(st.starts_with("200") && corpo.contains("\"total\":1"));
    let (st, tipo, corpo) = rotear("GET", "/", "");
    assert!(st.starts_with("200") && tipo.contains("text/html"));
    assert!(corpo.contains("Balança") || corpo.contains("balança") || corpo.contains("Justiça Algorítmica"));
    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
    assert!(rotear("DELETE", "/api/demo", "").0.starts_with("405"));
}
