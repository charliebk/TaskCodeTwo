---
formato: 2
id: "TASK-071b"
titulo: "ensayo cronometrado de la guia y marketplace (parte b de TASK-071)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 159061
tokens_implementacion: 10873619
tokens_revision: 3210385
creado: "2026-12-13"
actualizado: "2026-12-13"
dependencias: ["TASK-071a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-071 (F9-9a Prueba de instalacion en maquinas limpias), partes TASK-071a, TASK-071b en la rama feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas.

Objetivo: un subagente sin contexto sigue solo `docs/guia.md` desde un repo E2E preparado hasta tarea terminada (con la aprobacion del PR de Carlos), con inicio y fin en UTC, ordenes, esperas restadas y tiempo neto; el marketplace queda como hallazgo N6 con su tarea de seguimiento, y el `## Resultado` lleva la tabla sistema × canal.

## Criterios de aceptacion
- [x] Ensayo de `docs/guia.md` con un subagente sin contexto: inicio y fin en UTC, ordenes, esperas restadas y tiempo neto en `## Resultado` — parcial: llega a PR aprobado, no a tarea terminada (`finish` parado, G3)
- [x] Hallazgo del marketplace (N6) con evidencia y tarea de seguimiento creada
- [x] `## Resultado` con la tabla sistema × canal (ejecutable, linea, marketplace) y cada celda «verificado en <runner>» o «no verificado — <motivo>»

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T13:13:27Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T13:15:43Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T13:15:44Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T13:29:57Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T13:33:59Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T13:36:07Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T13:15:43Z | diseno | agente:a45493482da631067 | 14 | 33530 | 113416 | 12101 | 9 | 159061 | - | - |
| 2026-12-13T13:29:57Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 124 | 50139 | 9082880 | 26151 | 9 | 9159294 | - | - |
| 2026-12-13T13:29:57Z | implementacion | agente:a2880bf2dc963a057 | 50 | 87123 | 1615684 | 11468 | 3 | 1714325 | - | - |
| 2026-12-13T13:33:48Z | revision | agente:ac3c4652485ebc526 | 46 | 97575 | 2142322 | 17497 | 2 | 2257440 | 1 | - |
| 2026-12-13T13:35:35Z | revision | agente:aa0b7a29b4f8d8a1c | 20 | 89301 | 850198 | 13426 | 8 | 952945 | 2 | - |

## Resultado

### Ensayo de `docs/guia.md` (2026-12-13, Windows 11, esta maquina)

Un subagente sin contexto (sonnet) siguio solo `docs/guia.md` en un clon de
`charliebk/taskcodetwo-e2e-github`, con `tc2` de develop y la identidad del
agente (GitHub App) por variables de entorno. Registro con horas UTC de cada
orden en `evidencia/registro-ensayo.md` y esperas en `evidencia/esperas.txt`.

**Resultado: no completado. Llega a PR abierto y aprobado; `finish` se para con `motivo=regla-4d-sin-informe`.**

- Inicio: 2026-12-13T13:17:46Z. Fin: 2026-12-13T13:28:28Z (ultimo intento de `finish`, hora dada por el subagente en su informe; el registro acaba en 13:28:20). Total: 642 s.
- Esperas de persona (del alto del subagente a su reanudacion), restadas:
  1. 13:18:33 → 13:21:58 (205 s): `tc2 identidad` en un terminal de Carlos.
  2. 13:22:20 → 13:24:26 (126 s): `tc2 approve` en un terminal de Carlos (con clave de firma creada para el ensayo).
  3. 13:24:50 → 13:28:08 (198 s): aprobacion del PR #31 por Carlos.
- Tiempo neto del agente: 642 − 529 = **113 s**.
- Preparacion, fuera del cronometro: el repo E2E no estaba «ya preparado» (sin `config.yml`, sin reglas, sin workflow); se hizo `tc2 init` sin puertas y se versiono la config en develop. Al terminar se revirtio (d7165f2) y se cerro el PR #31 sin mergear.

Ordenes, en orden (salidas en el registro): `tc2 doctor` (rc=3, 6 fallos),
`tc2 identidad` (rechazada: terminal y TC2_TOKEN_PERSONA), `tc2 new` (ok,
TASK-005), `tc2 plan TASK-005` (rechazada: `identidad cache=falta`), `tc2 ayuda
identidad`, `tc2 ayuda plan`, — espera 1 —, `tc2 plan TASK-005` (ok), `tc2 plan
guardar TASK-005 plan-final.md ../plan.md` (ok), `tc2 approve TASK-005`
(rechazada: solo persona, RR-04), — espera 2 —, `tc2 start TASK-005` (ok),
`tc2 guardar "Corrige el enlace de la licencia" README.md LICENSE` (ok), `tc2
review TASK-005` (ok, pr=31, `revision-ia=sin-revisor`), — espera 3 —, `tc2
resultado TASK-005 ../resultado.md` (ok), `tc2 finish TASK-005` (rc=3,
`regla-4d-sin-informe`), `tc2 review TASK-005` (`sin-cambios`), `tc2 finish
TASK-005` (rc=3).

Hallazgos sobre la guia (no se corrigen aqui; ver TASK-195):
- G1. `tc2 identidad` no es una comprobacion: guarda la persona y exige terminal interactivo y `TC2_TOKEN_PERSONA`; sin ella `plan` se rechaza. La guia no lo dice. Ni un agente ni la linea `!` de Claude Code cuentan como terminal (probado).
- G2. `tc2 approve` exige a la persona en su terminal con token y clave de firma de Git (`gpg.format`, `user.signingkey`); la guia no menciona la clave.
- G3. `finish` exige el informe de la revision IA; sin el workflow en el repo (`init` no lo instala: N4) la tarea no se puede cerrar y la salida propone relanzar `review`, que no lo arregla.
- G4. Con el repo sin preparar, `doctor` da 6 fallos y la guia no dice si parar o seguir.
- G5. `plan` deja la peticion en `planificacion/brainstorm/` y `plan-final.md` trae una plantilla con «Reutilizacion (Regla 4D)» obligatoria; la guia no lo dice.
- G6. Menores: el ejemplo de `guardar` solo lista `README.md`; no dice desde que carpeta lanzar `review` (en el worktree hubo que usar `../../../../bin/tc2`); `review` da `pr=31` sin URL; `tc2 ayuda identidad|plan` no explican el token de persona.

### Marketplace (N6)

`git ls-files plugin` da solo `plugin/bin/tc2`, `plugin/bin/tc2.cmd`,
`plugin/bin/tc2.ps1` y `plugin/skills/auto/SKILL.md`: no hay
`.claude-plugin/plugin.json`, marketplace ni `cli.lock`. El lanzador falla en
`plugin/bin/tc2:238` con «no hay cli.lock junto al lanzador». Seguimiento:
TASK-193 «Plugin instalable desde el marketplace (N6)».

### Tabla sistema × canal

| Sistema | Ejecutable | Linea | Marketplace |
|---|---|---|---|
| Windows x64 | verificado en windows-latest (run 49107490333) | verificado en windows-latest (run 49107490333) | no verificado — N6, TASK-193 |
| macOS arm64 | verificado en macos-latest (run 49107490333) | verificado en macos-latest (run 49107490333) | no verificado — N6, TASK-193 |
| Linux x64 | verificado en ubuntu-latest y contenedor ubuntu:24.04 (run 49107490333) | verificado en ubuntu-latest y contenedor ubuntu:24.04 (run 49107490333) | no verificado — N6, TASK-193 |
| Windows arm64 | verificado en windows-11-arm solo por instaladores-ensayo (run 49107490333), sin quitar gh/node; primera-tarea no corre ahi (TASK-194) | igual que ejecutable | no verificado — N6, TASK-193 |
| macOS x64 | verificado en macos-15-intel solo por instaladores-ensayo (run 49107490333), sin quitar gh/node; primera-tarea no corre ahi (TASK-194) | igual que ejecutable | no verificado — N6, TASK-193 |
| Linux arm64 | verificado en ubuntu-24.04-arm y alpine solo por instaladores-ensayo (run 49107490333), sin quitar gh/node; primera-tarea no corre ahi (TASK-194) | igual que ejecutable | no verificado — N6, TASK-193 |

«Verificado» en ejecutable y linea es contra la release de ensayo servida en
127.0.0.1 (no hay release publicada). El ensayo de la guia uso un `tc2.exe` de
develop copiado a mano: no verifica ningun canal de instalacion en esta maquina.

### Revision
- Ronda 1 (code-quality-reviewer, cambios-solicitados): IMP-1 (Windows x64 «verificado en esta maquina» sin pasar por ningun canal) corregido; MEN-1 (filas fuera de la matriz sub-afirmadas), MEN-2 (criterio 1 parcial) y MEN-3 (registro del ensayo a `evidencia/`) corregidos; MEN-4 (TASK-195 sin criterio propio para G4-G6) aceptado.
- Ronda 2 (verificacion acotada, aprobada): MEN-5 aceptado — en las celdas Ejecutable de Windows arm64, macOS x64 y Linux arm64 la prueba mas directa del binario es `humo` (sha256 y arranque, verde en el mismo run), no `instaladores-ensayo`.

### Seguimiento
- TASK-193: plugin instalable (N6).
- TASK-194: MENORES de `primera-tarea.sh` (MEN-1, 2, 4 y 5 de la 071a).
- TASK-195: la guia con lo que exige a la persona (G1-G6).

## Autorrevision
- code-quality-reviewer — 13542009
- 4D — 13542009: helper buscado (docs/guia.md, repo E2E y App del agente existentes, run 49107490333 de la 071a: reutilizados; sin codigo ni scripts nuevos), usos buscados (tareas abiertas de seguimiento antes de crear TASK-193..195: ninguna cubria N6, los MENOR de 071a ni la guia), criterios citados (1: ensayo con horas UTC, esperas y neto; 2: N6 con git ls-files y plugin/bin/tc2:238; 3: tabla con cada celda verificado/no verificado), 2 comprobaciones mutadas (aritmetica neto+esperas=total: 113+529=642; linea del grep 238 frente a la 243 de la auditoria)

- code-quality-reviewer — a3ea5609
- 4D ronda 2 — a3ea5609: helper buscado (run 49107490333 como unica fuente de las celdas, sin la maquina local), usos buscados (las 6 filas de la tabla y la nota de debajo), criterios citados (IMP-1 y MEN-1..3 de la ronda 1), 1 comprobacion mutada (celda de Windows x64 con 'esta maquina': contradice que el ensayo uso tc2.exe copiado)

## Verificacion de documentacion

- 2026-12-13T13:35:40Z: la tarea solo cambia documentacion (12 fichero(s) dentro de rutas_documentacion de "develop"); no se ejecuta `cargo xtask verificar --perfil rapida`, sin comprobacion de documentacion declarada

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 20 min
- Cierre (finish): 5 s, de 2026-12-13T13:36:02Z a 2026-12-13T13:36:07Z
