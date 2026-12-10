---
id: TASK-176
titulo: "avisos de desviacion y diluvio de la Regla 4D"
tipo: feature
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-176-avisos-de-desviacion-y-diluvio-de-la-reg
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 5486507
tokens_revision: 1846885
creado: 2026-12-02
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

Parte 4 de TASK-170, apartada por Carlos: desviacion y diluvio solo como aviso, sin bloquear.

## Criterios de aceptacion
- [ ] tc2 review avisa, sin bloquear, de un diff que se desvia del plan aprobado
- [ ] tc2 review avisa, sin bloquear, de un diff que pasa del umbral de diluvio
- [ ] ningun aviso cambia el codigo de salida

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T23:17:33Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T23:20:46Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T23:20:48Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T23:52:35Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T00:16:06Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — a171b939
- 4D — a171b939: helper buscado (numstat de diff_paso extraido a git::numstat; avisos por sel.avisos; Vista::leer y ruta_plan_final), usos buscados (numstat solo en diff_paso; Duracion estimada sin parser previo), criterios citados (C1-C3 en el plan), 8 tests mutados (8 mutantes muertos)
- rust-wasm-reviewer — 5498a328
- 4D ronda 1 — 5498a328: usos buscados (casa y rutas_del_plan solo en alcance.rs; numstat en diff_paso y avisos_4d), 2 tests nuevos mutados (5 mutantes muertos)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T23:52:35Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 56 | 32544 | 5434299 | 19608 | 3 | 5486507 | - | - |
| 2026-12-10T00:15:52Z | revision | agente:ad6a63e61becfda9c | 38 | 108071 | 1722121 | 16655 | 1 | 1846885 | 1 | rust-wasm-reviewer |
