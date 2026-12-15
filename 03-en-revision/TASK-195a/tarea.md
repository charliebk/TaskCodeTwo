---
id: TASK-195a
titulo: "guia y test en el repo (parte a de TASK-195)"
tipo: fix
sprint: 0
etiquetas: [documentacion, guia]
complejidad: simple
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 482852
tokens_implementacion: 6239129
tokens_revision: 2607186
creado: 2026-12-13
actualizado: 2026-12-14
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-195 (Guia de una pagina: lo que exige a la persona (ensayo de TASK-071b)), partes TASK-195a, TASK-195b en la rama fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per.

Las dos guías y el test `guias_dicen_lo_que_exige_a_la_persona`.

Objetivo de la tarea entera:

> Que docs/guia.md diga lo que el ensayo de TASK-071b encontro: tc2 identidad y tc2 approve exigen a la persona en un terminal con TC2_TOKEN_PERSONA (approve tambien una clave de firma de Git), finish exige el informe de la revision IA del workflow, y que hacer si doctor falla

## Criterios de aceptacion

- [x] docs/guia.md y docs/guia.en.md explican tc2 identidad (terminal, TC2_TOKEN_PERSONA, cache) antes de tc2 plan (G1), con test en crates/tc2/tests/referencia.rs
- [x] docs/guia.md y docs/guia.en.md dicen que tc2 approve necesita gpg.format y user.signingkey de Git (G2), con test
- [x] docs/guia.md y docs/guia.en.md dicen que finish exige el workflow de revision IA y que hacer sin el, enlazando docs/ci/revision-ia.md (G3, N4), con test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-14T23:47:15Z | plan | automatico | persona | 0.22.0 |
| 2026-12-14T23:50:51Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-14T23:50:53Z | start | automatico | persona | 0.22.0 |
| 2026-12-14T23:55:04Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 989e3425
- code-quality-reviewer — 989e3425
- 4D — 989e3425: helper buscado (GUIAS, ruta y el patron de la C2 de TASK-184 en referencia.rs; sin lector nuevo), usos buscados (docs/guia.md y guia.en.md; regla4d/alcance.rs y primera-tarea.sh solo las nombran), criterios citados (G1, G2 y G3 del ensayo de TASK-071b; textos de identidad.rs:100, plan.rs:94, git.rs:66 y ciclo.rs:131; motivo identidad cache=falta del ensayo), 7 tests mutados (sin TC2_TOKEN_PERSONA, sin la firma, sin el motivo, sin el enlace, sin cache=falta en ingles, sin user.signingkey en ingles, identidad movida tras plan: rojo los 7)
- 4D menores — f06f0050: usos buscados (los dos textos en las dos guias; el tramo de finish y el ancla solo en el test nuevo), 3 tests mutados (ancla rota, frase de finish tras un encabezado ###, identidad tras plan: rojo los 3 con su mensaje)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-14T23:50:32Z | diseno | agente:ae93802c3bfb08266 | 26 | 56044 | 414929 | 11853 | 23 | 482852 | - | - |
| 2026-12-14T23:55:04Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 40 | 24822 | 6202393 | 11874 | 12 | 6239129 | - | - |
| 2026-12-14T23:59:25Z | revision | agente:ab94e17055abf7969 | 22 | 95976 | 837197 | 10518 | 2 | 943713 | 1 | rust-wasm-reviewer |
| 2026-12-14T23:59:25Z | revision | agente:acad779f9912acd45 | 36 | 105058 | 1547494 | 10885 | 1 | 1663473 | 1 | code-quality-reviewer |

## Verificacion ligera

- 2026-12-15T00:00:35Z: ronda 1; commit revisado 013bf6263707395e0ea7115809feae0539c2a454; commit verificado f06f0050dbf11be28ef9a1ca5c70ac853fdac828; ficheros: crates/tc2/tests/referencia.rs, docs/guia.en.md, docs/guia.md; corregidos: MEN-3, MEN-4, MEN-5, MEN-6, MEN-7, MEN-1, MEN-2; pendientes: ninguno
