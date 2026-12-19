---
formato: 2
id: "TASK-178"
titulo: "candidatos 4D en el prompt del revisor IA de CI"
tipo: "feature"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-178-candidatos-4d-en-el-prompt-del-revisor-i"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 8549660
tokens_revision: 11874865
creado: "2026-12-02"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Apartado de TASK-170: el revisor IA en CI no recibe los candidatos de tc2 hallazgos candidatos.

## Criterios de aceptacion
- [x] el prompt del revisor IA de CI incluye la seccion Candidatos 4D de la rama
- [x] sin candidatos o con fallo de git el prompt se genera igual

## Resultado

- `tc2 hallazgos candidatos --head <ref>`: lee los candidatos de ese commit, con el merge-base, el diff y los renombrados contra el, sin checkout. El revisor IA de CI sigue sin sacar nunca el arbol del PR.
- `tc2 hallazgos prompt --candidatos <md>`: añade «Candidatos 4D de la rama» antes del diff, en una cerca de dato no fiable, y avisa de que los candidatos son de todo el PR. Sin candidatos, o con un fichero vacio, no hay seccion (`candidatos=no`).
- `revision-ia.yml` saca los candidatos una vez con `--head "$HEAD_SHA"` desde la base, con `|| :`, y solo pasa `--candidatos` si salio la seccion. El lint de xtask exige esas piezas.

Revision:
- Ronda 1:
  - IMPORTANTES corregidos: la cerca de los candidatos no tenia test (los dos revisores), y el lint no protegia el criterio 2 del workflow (calidad).
  - MENORES corregidos: `candidatos=si` se decide con `Partes::candidatos()`, y el texto avisa de que son de todo el PR (no se filtran por revisora).
- Ronda 2 (calidad aprobada; rust aprobada con correcciones):
  - corregido: el texto de la seccion tiene test;
  - aceptado: el lint comprueba piezas y no su orden.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T03:16:05Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T03:17:18Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T03:17:20Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T04:11:35Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T04:23:39Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T05:27:24Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — d83b47e9
- code-quality-reviewer — d83b47e9
- 4D — d83b47e9: helper buscado (candidatos_en, texto_de_rama, renombres, dato::bloque, runs_del_job reutilizados con un parametro), usos buscados (texto_de_rama y renombres solo en leer_candidatos; Partes en orden.rs, mod.rs y prompt.rs), criterios citados (TASK-178 en cada cambio), 6 tests mutados
- rust-wasm-reviewer — c10e45a1
- code-quality-reviewer — c10e45a1
- 4D ronda 1 — c10e45a1: usos buscados (Partes::candidatos en componer y en la linea de prompt; piezas del lint solo en rondas_en_el_workflow), test de la cerca y 4 mutaciones del lint, 6 tests mutados
- 4D menores — sha: be4966f6: texto de la seccion solo en componer, 1 test mutado

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T04:11:35Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 76 | 62606 | 8459205 | 27773 | 8 | 8549660 | - | - |
| 2026-12-10T04:23:37Z | revision | agente:a83fe32d2398f6ccd | 38 | 123001 | 1860966 | 13770 | 2 | 1997775 | 1 | rust-wasm-reviewer |
| 2026-12-10T04:23:37Z | revision | agente:adcaf09f89443547f | 36 | 115337 | 1698401 | 13233 | 4 | 1827007 | 1 | code-quality-reviewer |
| 2026-12-10T05:03:06Z | revision | agente:a047af10352075abe | 90 | 154642 | 5543776 | 34180 | 14 | 5732688 | 2 | rust-wasm-reviewer |
| 2026-12-10T05:03:06Z | revision | agente:abee0406a1a3c7818 | 48 | 121046 | 2178655 | 17646 | 5 | 2317395 | 2 | code-quality-reviewer |

## Verificacion ligera

- 2026-12-10T05:03:07Z: ronda 2; commit revisado 6357edca3a8b77d203444d8706daaeb23dafccc9; commit verificado be4966f62958498f40689b8e39fbe531530602a7; ficheros: crates/tc2/src/hallazgos/prompt.rs; corregidos: MEN-4; pendientes: ninguno

## Duracion

- Estimada: 50 min
- Real (de la rama abierta al cierre con merge, sin pausas): 130 min
- Paso de la hora: 130 min reales frente a 50 estimados
- Cierre (finish): 1446 s, de 2026-12-10T05:03:18Z a 2026-12-10T05:27:24Z
