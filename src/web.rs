//! Servidor local (só 127.0.0.1) e a balança da justiça interativa.
//! Sem CDN nem fontes externas. A página busca /api/demo e inclina o
//! travessão conforme a disparidade; contestação vai para a API local.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::auditoria::{auditar, contestar};
use crate::exemplo::decisoes_exemplo;
use crate::json::{analisar_decisoes, auditoria_json, campo_texto, contestacao_json, escapar};

pub const PORTA_PADRAO: u16 = 9870;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 987 · Justiça Algorítmica — balança em http://127.0.0.1:{}/ (Ctrl+C para fechar)", porta);
    println!("Simulação rotulada com dados fictícios; nada sai desta máquina.");
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cab: Option<usize> = None;
    let mut tam_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 { break; }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 { break; }
        if fim_cab.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cab = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tam_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cab {
            if dados.len() >= fim + tam_corpo { break; }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, tipo, texto.len(), texto
    );
    s.write_all(resposta.as_bytes())
}

pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (String, String, String) {
    let rota = caminho.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => ("200 OK".into(), "text/html; charset=utf-8".into(), PAGINA.to_string()),
        ("GET", "/api/health") => ("200 OK".into(), JSON.into(),
            format!("{{\"ok\":true,\"agente\":\"ara987\",\"nome\":\"Justiça Algorítmica\",\"porta\":{},\"simulacao\":true}}", PORTA_PADRAO)),
        ("GET", "/api/demo") => match auditar(&decisoes_exemplo()) {
            Ok(a) => ("200 OK".into(), JSON.into(), auditoria_json(&a)),
            Err(e) => erro(&e),
        },
        ("POST", "/api/auditar") => match analisar_decisoes(corpo).and_then(|d| auditar(&d)) {
            Ok(a) => ("200 OK".into(), JSON.into(), auditoria_json(&a)),
            Err(e) => erro(&e),
        },
        ("POST", "/api/contestar") => {
            let id = campo_texto(corpo, "id").unwrap_or_default();
            let motivo = campo_texto(corpo, "motivo").unwrap_or_default();
            if id.is_empty() {
                return erro("campo 'id' obrigatório (ex.: D065)");
            }
            match contestar(&decisoes_exemplo(), &id, &motivo) {
                Ok(c) => ("200 OK".into(), JSON.into(), contestacao_json(&c)),
                Err(e) => erro(&e),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/auditar") | (_, "/api/contestar") =>
            ("405 Method Not Allowed".into(), JSON.into(), "{\"erro\":\"método não permitido\"}".into()),
        _ => ("404 Not Found".into(), JSON.into(), "{\"erro\":\"rota desconhecida\"}".into()),
    }
}

fn erro(msg: &str) -> (String, String, String) {
    ("400 Bad Request".into(), JSON.into(), format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 987 · Justiça Algorítmica</title>
<style>
  *{box-sizing:border-box} body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#2b2418;
    background:repeating-linear-gradient(90deg,#e9e1cc 0 90px,#e2d7ba 90px 92px)}
  header{text-align:center;padding:26px 16px 4px}
  h1{margin:0;font-size:34px;letter-spacing:2px;text-transform:uppercase}
  .slogan{font-style:italic;color:#6b5d43;margin:6px 0}
  .selo{display:inline-block;border:2px solid #a33327;color:#a33327;padding:2px 10px;
    transform:rotate(-2deg);font-weight:bold;letter-spacing:1px;background:#f7f1de}
  main{max-width:980px;margin:14px auto 40px;padding:0 16px}
  .tribunal{background:#f7f1de;border:3px double #8a6d2f;box-shadow:0 10px 28px rgba(60,45,15,.28);padding:18px}
  svg{display:block;margin:0 auto;max-width:100%}
  #travessao{transition:transform 1.2s ease;transform-origin:320px 92px}
  table{width:100%;border-collapse:collapse;margin:14px 0;background:#fffdf4}
  th,td{border:1px solid #cbbd93;padding:8px;text-align:center}
  th{background:#3d3220;color:#f2e8cd;letter-spacing:1px}
  .veredito{border-left:6px solid #a33327;background:#fbeee9;padding:12px 14px;font-size:17px}
  .contestar{display:flex;gap:10px;flex-wrap:wrap;margin-top:18px;align-items:end}
  label{font-size:13px;letter-spacing:1px;text-transform:uppercase;color:#6b5d43;display:block}
  input{font:inherit;padding:9px;border:1px solid #8a6d2f;background:#fffdf4}
  button{font:inherit;padding:10px 18px;background:#3d3220;color:#f2e8cd;border:2px solid #8a6d2f;cursor:pointer}
  button:hover{background:#8a6d2f}
  #saida{white-space:pre-wrap;background:#2b2418;color:#e9dfc2;padding:14px;margin-top:14px;min-height:60px}
  footer{text-align:center;color:#6b5d43;font-size:13px;padding:0 16px 30px}
</style></head><body>
<header><h1>⚖ Justiça Algorítmica</h1>
<p class="slogan">algoritmos justos, auditáveis e contestáveis — ARA 987</p>
<span class="selo">SIMULAÇÃO · DADOS FICTÍCIOS</span></header>
<main><section class="tribunal">
<svg width="640" height="330" viewBox="0 0 640 330" role="img" aria-label="Balança da justiça com pesos de dados">
  <rect x="292" y="286" width="56" height="16" fill="#3d3220"/>
  <rect x="252" y="302" width="136" height="14" fill="#8a6d2f"/>
  <rect x="314" y="92" width="12" height="196" fill="#8a6d2f"/>
  <circle cx="320" cy="78" r="16" fill="#c9a227" stroke="#3d3220" stroke-width="3"/>
  <g id="travessao">
    <rect x="90" y="86" width="460" height="10" rx="5" fill="#3d3220"/>
    <line x1="110" y1="96" x2="66" y2="196" stroke="#3d3220" stroke-width="2"/>
    <line x1="110" y1="96" x2="154" y2="196" stroke="#3d3220" stroke-width="2"/>
    <path d="M40 196 A70 34 0 0 0 180 196 Z" fill="#c9a227" stroke="#3d3220" stroke-width="3"/>
    <rect x="74" y="158" width="34" height="34" fill="#5d4a7a"/><text x="91" y="180" text-anchor="middle" fill="#fff" font-size="15">75%</text>
    <rect x="112" y="166" width="30" height="26" fill="#2f6d5a"/><text x="127" y="184" text-anchor="middle" fill="#fff" font-size="13">70%</text>
    <text x="110" y="238" text-anchor="middle" font-size="15">Alfa · Gama</text>
    <line x1="530" y1="96" x2="486" y2="196" stroke="#3d3220" stroke-width="2"/>
    <line x1="530" y1="96" x2="574" y2="196" stroke="#3d3220" stroke-width="2"/>
    <path d="M460 196 A70 34 0 0 0 600 196 Z" fill="#c9a227" stroke="#3d3220" stroke-width="3"/>
    <rect x="512" y="164" width="36" height="28" fill="#a33327"/><text x="530" y="183" text-anchor="middle" fill="#fff" font-size="14">50%</text>
    <text x="530" y="238" text-anchor="middle" font-size="15">Beta</text>
  </g>
</svg>
<div class="veredito" id="veredito">Pesando as decisões fictícias…</div>
<table><thead><tr><th>Grupo fictício</th><th>Casos</th><th>Aprovados</th><th>Taxa</th><th>TPR</th><th>FPR</th><th>Precisão</th></tr></thead>
<tbody id="corpo"></tbody></table>
<p id="metricas"></p>
<div class="contestar">
  <div><label for="cid">Contestar decisão (ex.: D065)</label><input id="cid" value="D065" size="10"></div>
  <div><label for="motivo">Motivo</label><input id="motivo" value="dado incorreto" size="22"></div>
  <button id="btn">Protocolar contestação simulada</button>
</div>
<div id="saida">A trilha da contestação aparece aqui. Nenhuma decisão real é afetada.</div>
</section></main>
<footer>Roda só em 127.0.0.1:9870 · sem rede, sem contas · disparidade é sinal para investigar, não prova sozinha.</footer>
<script>
const pct=v=>(v*100).toFixed(1).replace('.',',')+'%';
fetch('/api/demo').then(r=>r.json()).then(a=>{
  document.getElementById('veredito').textContent=a.veredito;
  document.getElementById('corpo').innerHTML=a.grupos.map(g=>
    `<tr><td>${g.grupo}</td><td>${g.total}</td><td>${g.aprovados}</td><td>${pct(g.taxa_aprovacao)}</td><td>${pct(g.tpr)}</td><td>${pct(g.fpr)}</td><td>${pct(g.precisao)}</td></tr>`).join('');
  document.getElementById('metricas').textContent=
    `Razão de disparidade ${a.razao_disparidade.toFixed(3).replace('.',',')} · diferença de paridade ${a.diferenca_paridade.toFixed(3).replace('.',',')} · diferença de oportunidade ${a.diferenca_oportunidade.toFixed(3).replace('.',',')} · quatro quintos: ${a.passa_quatro_quintos?'passa':'NÃO passa'}`;
  const angulo=(1-a.razao_disparidade)*16;
  document.getElementById('travessao').style.transform=`rotate(${-angulo}deg)`;
}).catch(e=>{document.getElementById('veredito').textContent='Erro ao pesar: '+e;});
document.getElementById('btn').onclick=async()=>{
  const r=await fetch('/api/contestar',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({id:document.getElementById('cid').value,motivo:document.getElementById('motivo').value})});
  const c=await r.json();
  document.getElementById('saida').textContent=c.erro?('Erro: '+c.erro):
    `${c.id} (${c.grupo}) — decisão original: ${c.decisao_original}\nDesfecho: ${c.desfecho_simulado}\n${c.passos.join('\n')}\n${c.explicacao}`;
};
</script></body></html>
"##;
