---
id: TASK-175
titulo: "orden que escriba la Autorrevision en la rama de estado"
tipo: feature
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-175-orden-que-escriba-la-autorrevision-en-la
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 6847802
tokens_revision: 3873339
creado: 2026-12-02
actualizado: 2026-12-09
dependencias: []
---
## Objetivo

La puerta sin-autorrevision-4d despierta en la 2.0.0 y ninguna orden de tc2 escribe ## Autorrevision (TASK-170b).
- rust-wasm-reviewer — fb98ff9f
- code-quality-reviewer — fb98ff9f
- 4D menores — fb98ff9f: usos buscados (linea de doc de AUTORREVISION, el armado de la seccion solo en autorrevision.rs, helpers de estado::prueba ya usados por revision y toma; el despacho de resultado tenia el mismo hueco y lo cubre el mismo test), 3 tests mutados

## Criterios de aceptacion
- [ ] una orden de tc2 anota la linea de autorrevision 4D de la tarea en la rama de estado
- [ ] con esa linea, tc2 review con la puerta activa no rechaza por sin-autorrevision-4d

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T15:43:36Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T15:44:21Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T15:44:22Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T16:13:41Z | review | automatico | persona | 0.22.0 |
- rust-wasm-reviewer — 92c366bd
- code-quality-reviewer — 92c366bd
- 4D — 92c366bd: helper buscado (ciclo::resultado como patron, Lanzada::tarea, Cuerpo::seccion y poner_seccion, el parser leer_linea_4d expuesto como tarea::linea_4d en vez de copiarlo), usos buscados (ninguna orden escribia ## Autorrevision; la skill auto la nombra), criterios citados (C1 y C2 en los doc de tests), 4 tests mutados (8 mutantes; uno sobrevivia y se quito el codigo redundante)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T16:13:41Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 70 | 51591 | 6774457 | 21684 | 7 | 6847802 | - | - |
| 2026-12-09T16:26:34Z | revision | agente:a7febaf5ddda58061 | 32 | 117789 | 1502066 | 11466 | 8 | 1631353 | 1 | rust-wasm-reviewer |
| 2026-12-09T16:26:34Z | revision | agente:ab74b096ff185de26 | 44 | 115465 | 2113924 | 12553 | 8 | 2241986 | 1 | code-quality-reviewer |

## Verificacion ligera

- 2026-12-09T16:26:35Z: ronda 1; commit revisado 1ebdb8f02758ea8e82939478cddfde2414cd2ec4; commit verificado fb98ff9f287e9be50e10398e4e6d2e7fda7e6e53; ficheros: crates/tc2/src/ciclo/autorrevision.rs, crates/tc2/src/lib.rs, crates/tc2/src/tarea/cuerpo.rs; corregidos: MEN-1, MEN-2, MEN-3, MEN-1, MEN-2b, MEN-3; pendientes: MEN-2
