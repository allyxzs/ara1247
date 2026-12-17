<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1247" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1247" width="120"></p>

# ARA 1247 — Painel de Fornecedores

**Números e metas de fornecedores num placar turquesa: score composto, metas atingidas ou faltando, tendência e ranking — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1247/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1247 visualiza números e metas de fornecedores. Cada fornecedor recebe notas 0–100 em qualidade, entrega, preço e atendimento; o painel calcula um score composto ponderado (qualidade 35%, entrega 30%, preço 20%, atendimento 15%), classifica em elite / forte / atenção / em risco, compara com a meta do fornecedor (meta atingida, ou quantos pontos faltam), mostra a tendência em relação ao período anterior, encontra a dimensão mais fraca com uma próxima ação e ordena todos num placar.

- Faixa de KPIs: score médio, metas atingidas/faltando, pedidos acompanhados
- Anel do fornecedor selecionado com barras por dimensão, distância da meta e tendência
- Linhas de ranking com barra do composto, marca branca da meta e selo atingida/faltando; filtros todos / meta atingida / meta faltando / em risco
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1247](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1247 demo
./bin/ara1247 score exemplo/fornecedores.json
./bin/ara1247 grafico assets/grafico.svg
./bin/ara1247 serve   # http://127.0.0.1:12470
make check
```

A CLI também aceita `--lang en|pt|es` no título da demo/pontuação.

## Demo determinística

```text
ARA 1247 — Supplier Scoreboard (demo, 2026-12-17)
1. Prisma Packaging   composite  93.20 elite   target  90.0 met +3.20 trend +2.20 (up) weakest price -> renegotiate_price
2. Vetor Components   composite  89.80 strong  target  88.0 met +1.80 trend +3.60 (up) weakest price -> renegotiate_price
3. Lume Electronics   composite  86.35 strong  target  84.0 met +2.35 trend +3.65 (up) weakest price -> renegotiate_price
4. Orion Metals       composite  83.50 strong  target  85.0 missing 1.50 trend -1.00 (down) weakest delivery -> fix_delivery
5. Mare Logistics     composite  79.95 watch   target  80.0 missing 0.05 trend +3.55 (up) weakest delivery -> fix_delivery
6. Serra Plastics     composite  62.30 at_risk target  75.0 missing 12.70 trend -9.00 (down) weakest delivery -> fix_delivery
6 suppliers · mean composite 82.52 · goals met 3/6 · 1 at risk · 877 orders · best Prisma Packaging · worst Serra Plastics
```

## Entrada de exemplo

Veja [`exemplo/fornecedores.json`](exemplo/fornecedores.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Cada fornecedor tem `quality`, `delivery`, `price`, `service` (0–100), uma meta `target`, o composto `previous` e `orders`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1247","porta":12470}` |
| GET | `/api/demo` | placar da demo determinística |
| POST | `/api/score` | pontua `{"suppliers":[...]}` (notas 0–100) |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem a matemática de composto/meta/tendência, o arquivo de exemplo, o determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES, seletor de idioma) e os três READMEs linkados.

## Privacidade

Roda só em `127.0.0.1:12470`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados de fornecedores nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Os números dependem totalmente dos dados que você insere e dos pesos fixos (qualidade 35%, entrega 30%, preço 20%, atendimento 15%) — dado ruim entra, resultado ruim sai. Este painel organiza números e metas de fornecedores; ele **não** substitui avaliação profissional de compras, auditorias de fornecedores nem revisão de contratos.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
