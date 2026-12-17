<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1247" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1247" width="120"></p>

# ARA 1247 — Panel de Proveedores

**Números y metas de proveedores en un marcador turquesa: puntuación compuesta, metas cumplidas o pendientes, tendencia y ranking — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1247/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1247 visualiza números y metas de proveedores. Cada proveedor recibe notas 0–100 en calidad, entrega, precio y servicio; el panel calcula una puntuación compuesta ponderada (calidad 35%, entrega 30%, precio 20%, servicio 15%), la clasifica en élite / fuerte / vigilar / en riesgo, la compara con la meta del proveedor (meta cumplida, o cuántos puntos faltan), muestra la tendencia frente al período anterior, encuentra la dimensión más débil con una siguiente acción y ordena a todos en un marcador.

- Franja de KPI: compuesto medio, metas cumplidas/pendientes, pedidos seguidos
- Anillo del proveedor seleccionado con barras por dimensión, distancia a la meta y tendencia
- Filas de ranking con barra del compuesto, marca blanca de la meta y sello cumplida/pendiente; filtros todos / meta cumplida / meta pendiente / en riesgo
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1247](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1247 demo
./bin/ara1247 score exemplo/fornecedores.json
./bin/ara1247 grafico assets/grafico.svg
./bin/ara1247 serve   # http://127.0.0.1:12470
make check
```

La CLI también acepta `--lang en|pt|es` en el título de la demo/puntuación.

## Demo determinista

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

## Entrada de ejemplo

Consulta [`exemplo/fornecedores.json`](exemplo/fornecedores.json): datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada proveedor tiene `quality`, `delivery`, `price`, `service` (0–100), una meta `target`, el compuesto `previous` y `orders`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1247","porta":12470}` |
| GET | `/api/demo` | marcador de la demo determinista |
| POST | `/api/score` | puntúa `{"suppliers":[...]}` (notas 0–100) |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren las matemáticas de compuesto/meta/tendencia, el archivo de ejemplo, el determinismo del gráfico, la página trilingüe (las mismas claves i18n en EN/PT/ES, selector de idioma) y los tres README enlazados.

## Privacidad

Funciona solo en `127.0.0.1:12470`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos de proveedores nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Los números dependen por completo de los datos que introduces y de los pesos fijos (calidad 35%, entrega 30%, precio 20%, servicio 15%): datos malos, resultados malos. Este panel organiza números y metas de proveedores; **no** sustituye la evaluación profesional de compras, las auditorías de proveedores ni la revisión de contratos.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
