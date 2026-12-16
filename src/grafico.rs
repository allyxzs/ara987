//! Gráfico SVG determinístico: taxa de aprovação por grupo fictício
//! e a linha dos quatro quintos (80% da maior taxa).
use crate::auditoria::Auditoria;

pub fn grafico_svg(a: &Auditoria) -> String {
    let maior = a.grupos.iter().map(|g| g.taxa_aprovacao).fold(0.0f64, f64::max);
    let limiar = maior * 0.8;
    let cores = ["#8a6d2f", "#5d4a7a", "#2f6d5a", "#7a3b2e", "#33526e"];
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"440\" viewBox=\"0 0 760 440\">\n");
    s.push_str("<rect width=\"760\" height=\"440\" fill=\"#f4efe3\"/>\n");
    s.push_str("<text x=\"40\" y=\"44\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#2b2418\">Taxa de aprovação por grupo (simulado)</text>\n");
    s.push_str("<text x=\"40\" y=\"68\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#6b5d43\">ARA 987 · Justiça Algorítmica · grupos fictícios · referência 2026-12-16</text>\n");
    // eixo e grade
    for i in 0..=4 {
        let y = 360.0 - i as f64 * 65.0;
        s.push_str(&format!("<line x1=\"80\" y1=\"{:.1}\" x2=\"700\" y2=\"{:.1}\" stroke=\"#d8cdb2\"/>\n", y, y));
        s.push_str(&format!("<text x=\"70\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"12\" fill=\"#6b5d43\">{}%</text>\n", y + 4.0, i * 25));
    }
    let largura = 620.0 / a.grupos.len().max(1) as f64;
    for (i, g) in a.grupos.iter().enumerate() {
        let x = 100.0 + i as f64 * largura;
        let h = g.taxa_aprovacao * 260.0;
        s.push_str(&format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" stroke=\"#2b2418\"/>\n",
            x, 360.0 - h, largura * 0.55, h, cores[i % cores.len()]));
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"15\" fill=\"#2b2418\">{:.1}%</text>\n",
            x + largura * 0.275, 348.0 - h, g.taxa_aprovacao * 100.0));
        s.push_str(&format!("<text x=\"{:.1}\" y=\"384\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#2b2418\">Grupo {}</text>\n",
            x + largura * 0.275, g.grupo));
        s.push_str(&format!("<text x=\"{:.1}\" y=\"404\" text-anchor=\"middle\" font-size=\"12\" fill=\"#6b5d43\">{} de {} aprovados</text>\n",
            x + largura * 0.275, g.aprovados, g.total));
    }
    let y_lim = 360.0 - limiar * 260.0;
    s.push_str(&format!("<line x1=\"80\" y1=\"{:.1}\" x2=\"700\" y2=\"{:.1}\" stroke=\"#a33327\" stroke-width=\"2\" stroke-dasharray=\"7 5\"/>\n", y_lim, y_lim));
    s.push_str(&format!("<text x=\"700\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"12\" fill=\"#a33327\">quatro quintos: {:.1}%</text>\n", y_lim - 8.0, limiar * 100.0));
    s.push_str("</svg>\n");
    s
}
