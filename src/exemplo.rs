//! Decisões fictícias fixas da demo (120 casos, 3 grupos inventados).
use crate::auditoria::Decisao;

/// (grupo, TP, FP, FN, TN) — contagens escolhidas para a balança pender:
/// Alfa aprova 75,0%, Beta 50,0%, Gama 70,0% => razão 0,667.
const ESPEC: [(&str, usize, usize, usize, usize); 3] = [
    ("Alfa", 27, 3, 5, 5),
    ("Beta", 18, 2, 10, 10),
    ("Gama", 22, 6, 6, 6),
];

pub fn decisoes_exemplo() -> Vec<Decisao> {
    let mut v = Vec::new();
    let mut n = 0usize;
    for (grupo, tp, fp, fnn, tn) in ESPEC {
        let blocos = [(tp, true, true), (fp, true, false), (fnn, false, true), (tn, false, false)];
        for (qtd, aprovado, qualificado) in blocos {
            for i in 0..qtd {
                n += 1;
                // Pontuação determinística: aprovados acima do limiar 0,50,
                // negados abaixo; alguns negados perto do limiar (contestáveis).
                let pontuacao = if aprovado {
                    0.55 + ((i * 7) % 40) as f64 / 100.0
                } else if i % 4 == 0 {
                    0.46 + (i % 3) as f64 / 100.0
                } else {
                    0.20 + ((i * 5) % 22) as f64 / 100.0
                };
                v.push(Decisao {
                    id: format!("D{:03}", n),
                    grupo: grupo.to_string(),
                    aprovado,
                    qualificado,
                    pontuacao,
                    dado_faltante: !aprovado && i % 5 == 2,
                });
            }
        }
    }
    v
}
