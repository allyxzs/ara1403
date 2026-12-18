<p align="center"><img src="assets/demo.gif" alt="ARA 1403 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1403 logo" width="120"></p>

# ARA 1403 — Caçador de Eclipses

**Eclipses solares e lunares de 2025–2030 num palco de sombras sobrepostas — datas reais, contagens regressivas e checklist de segurança ocular, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1403/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1403 planeja a observação de eclipses a partir de um catálogo curado de 22 eclipses solares e lunares principais (2025–2030, datas e tipos reais, região geral de visibilidade). Escolha uma data inicial e um filtro de tipo (todos / solar / lunar) e ele conta os dias até cada eclipse, destaca o próximo em número grande, explica o ciclo de Saros (223 meses sinódicos = 6.585,32 dias; a mesma série retorna ~18 anos e 11 dias depois, deslocada ~120° de longitude) e mostra o checklist de segurança certo para cada tipo.

- Palco de sombras sobrepostas: deslize o disco escuro sobre o sol rosa e veja a porcentagem de cobertura subir
- Cartões de contagem com números grandes, solar em rosa `#fb7185`, lunar em violeta
- Segurança primeiro: solar = óculos de eclipse certificados (ISO 12312-2), nunca olhar direto, óculos de sol não protegem; lunar = seguro a olho nu
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1403](assets/print.png)

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1403 demo
./bin/ara1403 demo --lang pt
./bin/ara1403 plan exemplo/consulta.json
./bin/ara1403 grafico assets/grafico.svg
./bin/ara1403 serve   # http://127.0.0.1:14030
make check
```

## Demo determinística

Data de referência fixa 2026-12-18, totalmente offline:

```text
ARA 1403 — Eclipse Scout (from 2026-12-18, kind=all)
- 2027-02-06 solar annular in   50 days · Chile, Argentina, Atlantic, southern Africa · Saros next ~2045-02-16
- 2027-08-02 solar total   in  227 days · North Africa and the Middle East (incl. Egypt) · Saros next ~2045-08-12
- 2028-01-12 lunar partial in  390 days · Americas, Europe, Africa, Asia · Saros next ~2046-01-22
14 upcoming · 8 solar · 6 lunar
next: 2027-02-06 solar annular in 50 days · safety: certified_glasses, never_direct, no_sunglasses, supervise_children, check_filter
Saros: 223 synodic months = 6585.32 days (18y 11d ~8h); solar = certified glasses, never direct; lunar = naked-eye safe.
```

## Exemplo de entrada

Veja [`exemplo/consulta.json`](exemplo/consulta.json): `{"from": "2026-12-18", "kind": "all"}` — `kind` pode ser `all`, `solar` ou `lunar`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1403","porta":14030}` |
| GET | `/api/demo` | plano da demo determinística (a partir de 2026-12-18) |
| POST | `/api/plan` | plano para `{"from":"AAAA-MM-DD","kind":"all\|solar\|lunar"}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:14030`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Eclipses principais selecionados, com regiões **gerais** de visibilidade. Horários locais exatos, magnitude, faixa de totalidade e visibilidade da sua rua exigem efemérides oficiais (ex.: NASA / IMCCE) — confira antes de viajar. Segurança ocular não é opcional: nunca olhe para o Sol sem óculos de eclipse certificados; óculos de sol comuns, vidro defumado e filme não protegem. Eclipses lunares são seguros a olho nu.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
