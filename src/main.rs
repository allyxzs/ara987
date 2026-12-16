//! CLI do ARA 987 · Justiça Algorítmica.
use std::process::ExitCode;

use ara987::auditoria::{auditar, contestar, relatorio};
use ara987::exemplo::decisoes_exemplo;
use ara987::grafico::grafico_svg;
use ara987::json::analisar_decisoes;
use ara987::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 987 · Justiça Algorítmica — a balança dos dados
Auditoria local e SIMULADA de decisões fictícias: taxas por grupo,
disparidade, regra dos quatro quintos e contestação passo a passo.

Uso:
  ara987 demo                        auditoria da demo (120 decisões fictícias)
  ara987 auditar exemplo/decisoes.json
                                     audita decisões do arquivo JSON
  ara987 contestar D065 [motivo]     contestação simulada de uma decisão da demo
  ara987 grafico [saida.svg]         gráfico SVG (padrão: assets/grafico.svg)
  ara987 serve [porta]               balança web em http://127.0.0.1:9870/
  ara987 --version                   versão
  ara987 --help                      esta ajuda

Formato JSON: [{\"id\":\"D001\",\"grupo\":\"Alfa\",\"aprovado\":true,
  \"qualificado\":true,\"pontuacao\":0.82,\"dado_faltante\":false}]

Simulação rotulada: não decide, não reverte e não julga casos reais.
Nada sai da máquina; só stdlib do Rust, sem crates externas.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto: &[String] = if args.is_empty() { &[] } else { &args[1..] };
    match comando {
        "--help" | "-h" | "help" => { println!("{}", AJUDA); ExitCode::SUCCESS }
        "--version" | "-V" | "version" => { println!("ara987 1.0.0"); ExitCode::SUCCESS }
        "demo" => match auditar(&decisoes_exemplo()) {
            Ok(a) => { print!("{}", relatorio(&a)); ExitCode::SUCCESS }
            Err(e) => erro(&e),
        },
        "auditar" => {
            let Some(caminho) = resto.first() else { return erro("uso: auditar arquivo.json"); };
            let texto = match std::fs::read_to_string(caminho) {
                Ok(t) => t,
                Err(e) => return erro(&format!("não consegui ler '{}': {}", caminho, e)),
            };
            match analisar_decisoes(&texto).and_then(|d| auditar(&d)) {
                Ok(a) => { print!("{}", relatorio(&a)); ExitCode::SUCCESS }
                Err(e) => erro(&e),
            }
        }
        "contestar" => {
            let Some(id) = resto.first() else { return erro("uso: contestar D065 [motivo]"); };
            let motivo = resto[1..].join(" ");
            match contestar(&decisoes_exemplo(), id, &motivo) {
                Ok(c) => {
                    println!("Contestação simulada {} (grupo {})", c.id, c.grupo);
                    println!("Decisão original: {}", c.decisao_original);
                    println!("Desfecho: {}", c.desfecho_simulado);
                    for p in &c.passos { println!("{}", p); }
                    println!("{}", c.explicacao);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "grafico" => {
            let saida = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match auditar(&decisoes_exemplo()) {
                Ok(a) => match std::fs::write(saida, grafico_svg(&a)) {
                    Ok(()) => { println!("gráfico escrito em {}", saida); ExitCode::SUCCESS }
                    Err(e) => erro(&format!("não consegui escrever '{}': {}", saida, e)),
                },
                Err(e) => erro(&e),
            }
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: {}", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e.to_string()),
            }
        }
        outro => erro(&format!("comando desconhecido: {} (tente --help)", outro)),
    }
}
