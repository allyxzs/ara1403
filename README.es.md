<p align="center"><img src="assets/demo.gif" alt="ARA 1403 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1403 logo" width="120"></p>

# ARA 1403 — Cazador de Eclipses

**Eclipses solares y lunares de 2025–2030 en un escenario de sombras superpuestas — fechas reales, cuentas atrás y lista de seguridad ocular, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1403/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1403 planifica la observación de eclipses desde un catálogo curado de 22 eclipses solares y lunares principales (2025–2030, fechas y tipos reales, región general de visibilidad). Elige una fecha inicial y un filtro de tipo (todos / solar / lunar) y cuenta los días hasta cada eclipse, destaca el próximo en número grande, explica el ciclo de Saros (223 meses sinódicos = 6.585,32 días; la misma serie regresa ~18 años y 11 días después, desplazada ~120° de longitud) y muestra la lista de seguridad correcta para cada tipo.

- Escenario de sombras superpuestas: desliza el disco oscuro sobre el sol rosa y mira subir el porcentaje de cobertura
- Tarjetas de cuenta atrás con números grandes, solar en rosa `#fb7185`, lunar en violeta
- Seguridad primero: solar = gafas de eclipse certificadas (ISO 12312-2), nunca mirar directamente, las gafas de sol no protegen; lunar = seguro a simple vista
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1403](assets/print.png)

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1403 demo
./bin/ara1403 demo --lang es
./bin/ara1403 plan exemplo/consulta.json
./bin/ara1403 grafico assets/grafico.svg
./bin/ara1403 serve   # http://127.0.0.1:14030
make check
```

## Demo determinista

Fecha de referencia fija 2026-12-18, totalmente sin conexión:

```text
ARA 1403 — Eclipse Scout (from 2026-12-18, kind=all)
- 2027-02-06 solar annular in   50 days · Chile, Argentina, Atlantic, southern Africa · Saros next ~2045-02-16
- 2027-08-02 solar total   in  227 days · North Africa and the Middle East (incl. Egypt) · Saros next ~2045-08-12
- 2028-01-12 lunar partial in  390 days · Americas, Europe, Africa, Asia · Saros next ~2046-01-22
14 upcoming · 8 solar · 6 lunar
next: 2027-02-06 solar annular in 50 days · safety: certified_glasses, never_direct, no_sunglasses, supervise_children, check_filter
Saros: 223 synodic months = 6585.32 days (18y 11d ~8h); solar = certified glasses, never direct; lunar = naked-eye safe.
```

## Ejemplo de entrada

Mira [`exemplo/consulta.json`](exemplo/consulta.json): `{"from": "2026-12-18", "kind": "all"}` — `kind` puede ser `all`, `solar` o `lunar`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1403","porta":14030}` |
| GET | `/api/demo` | plan de la demo determinista (desde 2026-12-18) |
| POST | `/api/plan` | plan para `{"from":"AAAA-MM-DD","kind":"all\|solar\|lunar"}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:14030`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Eclipses principales seleccionados, con regiones **generales** de visibilidad. Los horarios locales exactos, la magnitud, la franja de totalidad y la visibilidad desde tu calle requieren efemérides oficiales (p. ej. NASA / IMCCE) — consúltalas antes de viajar. La seguridad ocular no es opcional: nunca mires el Sol sin gafas de eclipse certificadas; las gafas de sol comunes, el vidrio ahumado y la película no protegen. Los eclipses lunares son seguros a simple vista.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
