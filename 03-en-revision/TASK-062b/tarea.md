---
id: TASK-062b
titulo: "guía de una página y ensayo cronometrado (parte b de TASK-062)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 896977
tokens_implementacion: 8829472
tokens_revision: null
creado: 2026-12-08
actualizado: 2026-12-08
dependencias: [TASK-062a]
---
## Objetivo

Parte b del troceo de TASK-062 (F8-5 Guia de una pagina y referencia generada desde el codigo), partes TASK-062a, TASK-062b en la rama feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen.

Paso 4, con los tests 1 y 2, el ensayo y el enlace en `README.md`. Parte de la referencia de la parte a.

## Criterios de aceptacion
- [ ] `docs/guia.md` y `docs/guia.en.md` existen, caben en el tope de lineas fijado y se enlazan desde `README.md`
- [ ] Cada comando de las guias pasa el parser real sin error de uso y `taskctl` solo aparece en el aviso de convivencia
- [ ] Un ensayo cronometrado, desde repo preparado hasta tarea terminada sin la espera de CI, queda en `## Resultado` con hora de inicio y fin

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T19:42:59Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T20:02:31Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T20:02:32Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T20:40:46Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T19:56:22Z | diseno | agente:a1e0ec1e82d091d68 | 36 | 64366 | 815155 | 17420 | 29 | 896977 | - | - |
| 2026-12-08T20:40:46Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 60 | 30821 | 8780136 | 18455 | 2 | 8829472 | - | - |

## Autorrevision

- 4D — a497096c: helper buscado (`comun::Fixture`, `comun::correr` y `ruta` reutilizados; el montaje del entorno aislado de `cada_orden_de_la_referencia_existe_en_el_binario` pasa a `entorno_aislado` y lo usan los dos tests, sin copia; no hay partidor con comillas en `crates/`, se crea `partir` local al test), usos buscados (`INTRO` solo lo usa `referencia::markdown`; el entorno aislado lo usaban un solo test), criterios citados (tope y enlaces = criterio 1; parser, control de uso, skills y `taskctl` = criterio 2), 7 tests mutados (`--objetivoo`, `taskctl start` en un bloque, `/autom`, brazo `review` quitado, guia por encima de 100 lineas, viñeta del README borrada, `INTRO` sin enlace: los siete en rojo).
- Riesgo 1 del plan confirmado: `guardar` toma cualquier palabra como ruta, asi que su control con una opcion inexistente no da `uso`; queda en la lista cerrada `SIN_CONTROL` del test con su motivo. Las demas ordenes de las guias si dan `uso` en su control.
- rust-wasm-reviewer — a497096c
- code-quality-reviewer — a497096c

## Resultado

- Criterio 3 (ensayo cronometrado): NO ejecutado; derivado a TASK-071 por la decision 4 del plan (si el repo de pruebas no permite cerrar el ciclo, ensayo parcial y criterio a TASK-071, sin prepararlo aqui). Evidencia, 2026-12-08: el repo de pruebas E2E (`charliebk/taskcodetwo-e2e-github`) solo tiene `README.md` en `develop`; sin `.taskcode/` (no hay `tc2 init`), sin rulesets y sin workflow de revision por IA (`gh api repos/.../contents?ref=develop`, `.../contents/.taskcode` -> 404, `.../rulesets` vacio). Ademas la clave de Anthropic del revisor estaba sin saldo (memoria de identidades E2E) y el plugin no se puede instalar (sin `plugin/.claude-plugin/plugin.json`). No existe hoy un «repo ya preparado» del que partir, asi que ni el tramo parcial tiene sentido: todo paso de la guia exige `tc2 init` hecho. No se marca cumplido.
