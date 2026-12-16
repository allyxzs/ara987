# ⚖️ ARA 987 · Justiça Algorítmica

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> **Algoritmos justos, auditáveis e contestáveis** — uma balança de tribunal onde os pesos são os dados.

Auditoria **local, simulada e rotulada** de decisões fictícias: taxas de aprovação por grupo inventado (Alfa/Beta/Gama), razão de disparidade, regra dos quatro quintos, diferença de oportunidade (TPR) e um caminho de **contestação passo a passo**. Nada aqui decide, reverte ou julga casos reais.

![print da balança](assets/print.png)

## O que faz

- **Audita** 120 decisões fictícias fixas (ou o seu JSON no mesmo formato): casos, aprovados, taxa, TPR, FPR e precisão por grupo.
- **Pesa a disparidade**: menor/maior taxa, diferença de paridade e de oportunidade; alerta quando a razão cai abaixo de 0,800 (quatro quintos).
- **Contesta (simulado)**: protocolo, explicação da pontuação, conferência de dado faltante, revisão humana e resposta fundamentada — o desfecho muda conforme o caso fictício.
- **Balança interativa** em `127.0.0.1:9870`: o travessão inclina conforme a disparidade medida.

## Demo conferida

```text
ARA 987 · Justiça Algorítmica — auditoria simulada (dados fictícios)
Referência fixa da demo: 2026-12-16 · grupos inventados Alfa/Beta/Gama

Decisões auditadas: 120

grupo   casos  aprov.  taxa    TPR     FPR     precisão
Alfa       40      30   75,0%   84,4%   37,5%   90,0%
Beta       40      20   50,0%   64,3%   16,7%   90,0%
Gama       40      28   70,0%   78,6%   50,0%   78,6%

Razão de disparidade (menor/maior taxa): 0,667
Diferença de paridade: 0,250
Diferença de oportunidade (TPR): 0,201
Quatro quintos (>= 0,800): NÃO passa

Veredito: ALERTA (simulado): disparidade relevante — investigar causas antes de usar o sistema
- alerta: razão de disparidade 0,667 abaixo de 0,800 (regra dos quatro quintos)
- alerta: diferença de oportunidade 0,201: qualificados de um grupo são aprovados bem menos

Simulação rotulada: métricas descrevem este conjunto fictício.
Disparidade não prova discriminação nem ausência dela prova justiça;
é sinal para investigar dados, rótulos, limiar e contexto com pessoas.
```

![gráfico](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem crates externas — só a biblioteca padrão.

```sh
./bin/ara987 demo                                   # auditoria da demo
./bin/ara987 auditar exemplo/decisoes.json          # seu arquivo JSON
./bin/ara987 contestar D065 dado incorreto          # contestação simulada
./bin/ara987 grafico assets/grafico.svg             # gráfico determinístico
./bin/ara987 serve                                  # http://127.0.0.1:9870/
make check                                          # testes + gráfico + comandos
```

Formato de entrada: `[{"id":"D001","grupo":"Alfa","aprovado":true,"qualificado":true,"pontuacao":0.82,"dado_faltante":false}]`

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara987","porta":9870,...}` |
| `GET /api/demo` | auditoria completa da demo em JSON |
| `POST /api/auditar` | auditoria das decisões enviadas no corpo |
| `POST /api/contestar` | `{"id":"D065","motivo":"..."}` → trilha da contestação simulada |

## Testes

```sh
cargo test   # núcleo, demo, gráfico determinístico e servidor (health/demo/POST/página)
```

## Privacidade e limites honestos

- Roda só em `127.0.0.1`, sem rede externa, contas ou telemetria; nenhum dado sai da máquina.
- **Simulação rotulada**: grupos e decisões são inventados. Disparidade num conjunto não prova discriminação, e ausência dela não prova justiça — métricas são sinal para investigar dados, rótulos, limiar e contexto **com pessoas**, inclusive as afetadas.
- Não substitui auditoria profissional, assessoria jurídica nem participação social.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
