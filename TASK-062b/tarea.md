---
formato: 2
id: "TASK-062b"
titulo: "guía de una página y ensayo cronometrado (parte b de TASK-062)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 896977
tokens_implementacion: 8829472
tokens_revision: 12800165
creado: "2026-12-08"
actualizado: "2026-12-08"
dependencias: ["TASK-062a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-062 (F8-5 Guia de una pagina y referencia generada desde el codigo), partes TASK-062a, TASK-062b en la rama feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen.

Paso 4, con los tests 1 y 2, el ensayo y el enlace en `README.md`. Parte de la referencia de la parte a.

## Criterios de aceptacion
- [x] `docs/guia.md` y `docs/guia.en.md` existen, caben en el tope de lineas fijado y se enlazan desde `README.md`
- [x] Cada comando de las guias pasa el parser real sin error de uso y `taskctl` solo aparece en el aviso de convivencia
- [ ] Un ensayo cronometrado, desde repo preparado hasta tarea terminada sin la espera de CI, queda en `## Resultado` con hora de inicio y fin

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T19:42:59Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T20:02:31Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T20:02:32Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T20:40:46Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T20:50:12Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T21:04:37Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T21:30:17Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T21:50:41Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T19:56:22Z | diseno | agente:a1e0ec1e82d091d68 | 36 | 64366 | 815155 | 17420 | 29 | 896977 | - | - |
| 2026-12-08T20:40:46Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 60 | 30821 | 8780136 | 18455 | 2 | 8829472 | - | - |
| 2026-12-08T20:46:27Z | revision | agente:ae3665d8c6fb8e551 | 20 | 99214 | 773933 | 7387 | 1 | 880554 | 1 | rust-wasm-reviewer |
| 2026-12-08T20:46:27Z | revision | agente:a86062fac78d767f0 | 58 | 120255 | 2802690 | 15264 | 3 | 2938267 | 1 | code-quality-reviewer |
| 2026-12-08T20:57:05Z | revision | agente:a0ac0780a74a44f4a | 52 | 135957 | 2748669 | 30727 | 4 | 2915405 | 2 | code-quality-reviewer |
| 2026-12-08T20:57:05Z | revision | agente:a9fecb9ef0f5bf2dd | 26 | 102964 | 1055067 | 15669 | 2 | 1173726 | 2 | rust-wasm-reviewer |
| 2026-12-08T21:10:26Z | revision | agente:a099df4b343609cf4 | 42 | 140747 | 2270532 | 25261 | 9 | 2436582 | 3 | code-quality-reviewer |
| 2026-12-08T21:10:26Z | revision | agente:a219182cbafb032d3 | 34 | 98400 | 1389857 | 13412 | 3 | 1501703 | 3 | rust-wasm-reviewer |
| 2026-12-08T21:33:00Z | revision | agente:ad54a513b4eafa705 | 24 | 101394 | 838182 | 14328 | 3 | 953928 | 4 | - |

## Autorrevision

- 4D — a497096c: helper buscado (`comun::Fixture`, `comun::correr` y `ruta` reutilizados; el montaje del entorno aislado de `cada_orden_de_la_referencia_existe_en_el_binario` pasa a `entorno_aislado` y lo usan los dos tests, sin copia; no hay partidor con comillas en `crates/`, se crea `partir` local al test), usos buscados (`INTRO` solo lo usa `referencia::markdown`; el entorno aislado lo usaban un solo test), criterios citados (tope y enlaces = criterio 1; parser, control de uso, skills y `taskctl` = criterio 2), 7 tests mutados (`--objetivoo`, `taskctl start` en un bloque, `/autom`, brazo `review` quitado, guia por encima de 100 lineas, viñeta del README borrada, `INTRO` sin enlace: los siete en rojo).
- Riesgo 1 del plan confirmado: `guardar` toma cualquier palabra como ruta, asi que su control con una opcion inexistente no da `uso`; queda en la lista cerrada `SIN_CONTROL` del test con su motivo. Las demas ordenes de las guias si dan `uso` en su control.
- rust-wasm-reviewer — a497096c
- code-quality-reviewer — a497096c
- rust-wasm-reviewer — 1db08dd4
- code-quality-reviewer — 1db08dd4
- 4D ronda 2 — 1db08dd4: usos buscados (el paso de escribir el `## Resultado` solo aparece en el paso 5 de las dos guias; la frase «tc2 hace los commits» se corrige en las dos; ninguna orden de `tc2` escribe el `## Resultado`: busqueda en `crates/tc2/src`), la comprobacion de skills se amplia en su sitio, criterios citados (IMP-3 = contenido de la guia, criterio 1; MEN-3 = criterio 2), 2 tests mutados (`/usr/bin/env x` en un bloque: verde, ya no es falso rojo; `/autom TASK-001`: rojo).
- code-quality-reviewer — 395a98a1
- 4D ronda 3 — 395a98a1: usos buscados (`git -C tareas` solo aparece en el paso 5 de las dos guias; las dos corregidas), criterios citados (IMP-4 = contenido de la guia, criterio 1), 0 tests mutados (solo prosa; el test de guias no valida ordenes `git`, motivo en el informe).

## Resultado

- Criterio 1: `docs/guia.md` y `docs/guia.en.md` (100 lineas cada una, tope 100), enlazadas desde `README.md` y desde `INTRO` de la referencia (regenerada). Test `guias_caben_en_el_tope_y_estan_enlazadas`.
- Criterio 2: test `ordenes_de_las_guias_pasan_el_parser`: cada `tc2 ...` de los bloques (tambien indentada) pasa el parser real, con control de uso salvo `guardar` (lista `SIN_CONTROL`); cada `/x` citada o al inicio de linea es skill de `plugin/skills`; `taskctl` solo en el aviso.
- Divergencias con el plan: el camino principal son las ordenes `tc2` y `/auto` es atajo (decision 2, sin manifiesto del plugin); el test ya no exige una linea `/auto`.
- Revision ronda 1: calidad encontro que la guia no decia que `start` crea un worktree donde hay que trabajar (IMP-1) ni que `finish` exige `## Resultado` relleno (IMP-2); corregidos en las dos guias. Son justo lo que el ensayo cronometrado habria detectado.
- Revision ronda 2: IMP-3, `finish` lee el `## Resultado` de la rama de estado publicada y ninguna orden de `tc2` lo escribe; la guia da el paso real (commit y push en `tareas/`) y la orden que falta va a TASK-184 (`tc2 resultado`). MEN-3 (una `/ruta` tomada por skill) corregido.
- Revision ronda 3 (extra): IMP-4, el `git -C tareas` del paso 5 fallaba desde la carpeta de la tarea; la guia dice volver a la raiz del proyecto. MEN-4 aceptado (una skill seguida de `/` no se comprueba; las guias no la usan).
- Revision ronda 4 (extra): IMP-4 verificado; MEN-1 y MEN-2 de redaccion aceptados (guias en el tope; TASK-184 reescribe el paso 5).
- Aceptado sin corregir: las ordenes `tc2` citadas en linea dentro del texto (`tc2 plan guardar ... <fichero>`, `tc2 approve ... --pedir-cambios <fichero>`, `tc2 ayuda <orden>`) no pasan por el test: llevan marcadores como `<orden>` que no son ejecutables; a mano el parser acepta las dos primeras.
- Criterio 3 (ensayo cronometrado): NO ejecutado; derivado a TASK-071 (anadido como criterio en su tarea.md) por la decision 4 del plan (si el repo de pruebas no permite cerrar el ciclo, ensayo parcial y criterio a TASK-071, sin prepararlo aqui). Evidencia, 2026-12-08: el repo de pruebas E2E (`charliebk/taskcodetwo-e2e-github`) solo tiene `README.md` en `develop`; sin `.taskcode/` (no hay `tc2 init`), sin rulesets y sin workflow de revision por IA (`gh api repos/.../contents?ref=develop`, `.../contents/.taskcode` -> 404, `.../rulesets` vacio). Ademas la clave de Anthropic del revisor estaba sin saldo (memoria de identidades E2E) y el plugin no se puede instalar (sin `plugin/.claude-plugin/plugin.json`). No existe hoy un «repo ya preparado» del que partir, asi que ni el tramo parcial tiene sentido: todo paso de la guia exige `tc2 init` hecho. No se marca cumplido.
- rust-wasm-reviewer — 92c71f52
- code-quality-reviewer — 92c71f52
- 4D ronda 1 — 92c71f52: helper buscado (`ordenes_de` y la comprobacion de skills se amplian en su sitio, sin funcion nueva), usos buscados (`ordenes_de` solo la usa `ordenes_de_las_guias_pasan_el_parser`), criterios citados (IMP-1, IMP-2 y MEN-1 de calidad = contenido de la guia, criterio 1; MEN-1 y MEN-2 de rust = criterio 2), 2 tests mutados (orden indentada con opcion falsa y `/autom` al inicio de linea de un bloque: los dos en rojo).

## Rondas extra

- Ronda 3: Carlos (2026-12-08), ronda acotada para verificar IMP-3 y MEN-3, corregidos en 1db08dd4 sin revision independiente.
- Ronda 4: Carlos (2026-12-08), ronda acotada para verificar IMP-4, corregido en 395a98a1.

## Revisores no relanzados

- ronda 4: rust-wasm-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros

## Duracion

- Estimada: 110 min
- Real (de la rama abierta al cierre con merge, sin pausas): 108 min
- Paso de la hora: 108 min reales frente a 110 estimados
- Cierre (finish): 1051 s, de 2026-12-08T21:33:10Z a 2026-12-08T21:50:41Z
