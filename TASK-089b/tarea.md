---
formato: 2
id: "TASK-089b"
titulo: "formula pura y `tc2 metricas --acierto` (parte b de TASK-089)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-089-f8-6-medicion-del-acierto-de-skills-agen"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 5576509
tokens_revision: 9543285
creado: "2026-12-08"
actualizado: "2026-12-09"
dependencias: ["TASK-089a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-089 (F8-6 Medicion del acierto de skills, agentes y modelo), partes TASK-089a, TASK-089b, TASK-089c en la rama feature/task-089-f8-6-medicion-del-acierto-de-skills-agen.

Toca `metricas/acierto.rs` (nuevo), `metricas/mod.rs`, `i18n/catalogo/metricas.rs`; tests 1, 2, 6 y la mitad de `--acierto` del 3. Parte de los datos de la parte a.

## Criterios de aceptacion
- [x] `tc2 metricas --acierto` da, por cada `(dimension, rol, estrato)`, que skill, agente, modelo o revisora rinde peor para su coste con la formula del plan, o `sin-datos-suficientes` / `sin-contraste` / `sin-diferencia-clara`, en tabla y con `--json`
- [x] Pesos 5/3/1, `N_MIN = 3` y `UMBRAL_CLARO = 1.5` estan fijados por el test `acierto::formula_fija_pesos_y_umbrales`, y el resultado no depende del orden de las tareas
- [x] La salida avisa de que el modelo medido es el anotado, no el usado

## Resultado

- **Implementado:**
  - `metricas/acierto.rs`:
    - la formula con `PESO` 5/3/1/0, `N_MIN = 3` y `UMBRAL_CLARO = 1.5`;
    - `medir`, con los conjuntos `(dimension, rol, estrato)` sobre modelo, agente, skill y revisora y su veredicto `clara` / `sin-diferencia-clara` / `sin-contraste` / `sin-datos-suficientes`;
    - `escapados_de`. Ambas funciones cuentan solo las tareas terminadas.
  - `tc2 metricas --acierto`, en `metricas/mod.rs`:
    - linea con `peor=` (solo culpables con diferencia clara) y `escapados=`;
    - tablas de grupos, veredictos y escapados, y la nota bilingue (modelo anotado, no el usado);
    - `--json` con el hermano `acierto` junto a `ci`;
    - incompatible con `--por-version` (`acierto-y-por-version`) e `--informe` (`acierto-e-informe`).
  - Referencia regenerada.
  - Sobre este repo: `peor=revisora:rust-wasm-reviewer:revision:016/fix/-` (indice 2,28 M frente a 0,80 M).
- **Tests:**
  - 7 unitarios en `acierto`, entre ellos `formula_fija_pesos_y_umbrales` (criterio 2) y `peor_es_el_de_mayor_indice_y_es_determinista`;
  - `peor_de_nombra_solo_diferencias_claras`;
  - `orden_metricas_acierto`, de punta a punta (criterios 1 y 3).
  - Mutantes: 7 en la implementacion y 13 en la ronda 2, todos en rojo salvo uno equivalente.
- **Revision, ronda 1** (cambios-solicitados):
  - IMP-1, las no terminadas entraban en la medicion: corregido.
  - IMP-2 y H1, dimensiones agente, skill y revisora y `peor_de` sin test: corregidos.
  - H2, H3 y H4, empates, desempate, estrato ausente, severidad desconocida y escapados de 1: corregidos. El desempate por valor es un mutante equivalente.
  - MEN-1, redondeo en linea: corregido.
- **Aceptados sin corregir (MENOR):**
  - H5: el test de punta a punta no recorre datos reales;
  - H6: «0,0 M» para medias menores de 50 000 tokens;
  - MEN-2: `peor=` ambiguo si el valor lleva `:` (el JSON separa los campos).
- **Revision, ronda 2:** aprobada por las dos revisoras, sin hallazgos nuevos.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T23:22:18Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T23:23:32Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T23:23:33Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T00:05:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T00:47:15Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T01:28:18Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — d19e046e
- code-quality-reviewer — d19e046e
- 4D — d19e046e: helper buscado (fila_vacia de fila.rs reutilizado en tests, con_datos_y_ci/ci_json/millones/decimal/uso de metricas/mod.rs; ROLES y HallazgoUnico de 089a), usos buscados (opciones de metricas y su motivo de uso; literales de Fila sin tocar), criterios citados (1, 2 y 3 en los doc-comments de los 4 tests), 7 tests mutados (peso, banda 1,5, N_MIN, comparador, ronda 1, indice de diseno, sin-contraste: los 7 en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T00:05:54Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 46 | 148191 | 5405584 | 22688 | 0 | 5576509 | - | - |
| 2026-12-09T00:14:15Z | revision | agente:a180f53aa3f8e8cde | 30 | 104308 | 1334768 | 9648 | 4 | 1448754 | 1 | rust-wasm-reviewer |
| 2026-12-09T00:14:15Z | revision | agente:a351a35992b6af7dd | 40 | 115073 | 1891004 | 12215 | 2 | 2018332 | 1 | code-quality-reviewer |
| 2026-12-09T01:11:11Z | revision | agente:a8407e5877baf9e9b | 30 | 111783 | 1329325 | 13830 | 5 | 1454968 | 2 | rust-wasm-reviewer |
| 2026-12-09T01:11:11Z | revision | agente:a204769a9964203e5 | 82 | 286939 | 4308540 | 25670 | 7 | 4621231 | 2 | code-quality-reviewer |
- rust-wasm-reviewer — 8cc91e43
- code-quality-reviewer — 8cc91e43
- 4D ronda 2 — 8cc91e43: helper buscado (agregado::redondeo, fila_vacia, tarea() de los tests), usos buscados (medir y escapados_de: sus dos llamadores en mod.rs), criterios citados (IMP-1, IMP-2, H1 a H4 en los doc-comments), 13 tests mutados (12 en rojo; el desempate por valor es equivalente)

## Duracion

- Estimada: 85 min
- Real (de la rama abierta al cierre con merge, sin pausas): 125 min
- Paso de la hora: 125 min reales frente a 85 estimados
- Cierre (finish): 1000 s, de 2026-12-09T01:11:38Z a 2026-12-09T01:28:18Z
