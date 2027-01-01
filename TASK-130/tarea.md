---
formato: 2
id: "TASK-130"
titulo: "F11-2 Datos del panel: tareas con estado, hito, persona, dependencias, tokens por fase y fechas"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "datos"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-130-f11-2-datos-del-panel-tareas-con-estado"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estado/mod.rs", "desviacion:crates/tc2/src/estado/pendientes.rs", "desviacion:crates/tc2/src/grafo.rs", "desviacion:crates/tc2/src/i18n/catalogo/mod.rs", "desviacion:crates/tc2/src/metricas/fila.rs", "desviacion-mas:5"]}
estimacion:
  calculada: "2026-12-21T12:23:56Z"
  nivel: "carril"
  n: 5
  por_fase: {implementacion: [49, 57], rondas: [0, 0], cierre: [14, 49]}
  total: [71, 95]
  agente: null
tokens_diseno: 2531848
tokens_implementacion: 36206743
tokens_revision: 8116174
creado: "2026-11-18"
actualizado: "2026-12-21"
dependencias: ["TASK-129"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Implementa la capa de datos del contrato de F11-1, con el mismo nucleo situacion/grafo de tc2 roadmap y tc2 next.

Tarea F11-2 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

## Criterios de aceptacion
- [ ] tc2 panel --json devuelve por tarea id, titulo, hito, estado, asignado_a, persona que la cerro (autor del commit de cierre), dependencias, tokens por fase y fechas de alta, inicio y cierre (test)
- [ ] Sobre una copia de Topoplanet da las mismas tareas, terminadas y pendientes que su panel (herramientas/panel) en la misma fecha (test)
- [ ] Lee tanto las carpetas por estado de la 0.16 como la rama de estado de la 2.0 (test)

## Autorrevision

- 4D — 96973691: helper buscado (estado::anotacion_de reutilizado por anotaciones_de, grafo::faltan, Hitos::numeros, fuente::filas), usos buscados (Fila, Abierto, Situacion), criterios citados C1-C3, 8 tests mutados
- 4D ronda 2 — 2b1fcf3f: helper buscado (commit_016 reutilizado como commit_develop), usos buscados (cierres, generado.develop), criterios citados C1, 4 tests mutados

## Resultado

Implementado en la rama `feature/task-130-f11-2-datos-del-panel-tareas-con-estado` (PR #19), commits c04fe89b, fea3ecaa, d262c8a8, 96973691 y 2b1fcf3f:

- `Fila` gana `creado`, `inicio` y `cierre` (UTC; `dia_cierre` se deriva de `cierre`).
- `Abierto` lleva `origen` y `sha`; `fuente::cierres` da `cerrada_por` con el login de la anotacion `finish` mas antigua (nunca el correo); `fuente::commit_develop` cae a `HEAD` sin `develop`.
- `Fuente016` mapea `tareas/ROADMAP.md`; aviso `restos_016` en proyecto mixto; `situacion.falta` desde `grafo::faltan`.
- Modulo `panel` (`datos::componer`, `panel_de`) y `tc2 panel --json` con el contrato v1 del ADR F11-1; i18n es/en; referencia regenerada; adenda al ADR.
- Paridad con Topoplanet (sha feff5953): 1200 tareas, 69 terminadas, 1131 pendientes, igual que su panel (test `#[ignore]` con `TC2_COPIA_TOPOPLANET`).

Verificaciones `tc2 verificar --perfil rapida`: verde en 3107 s y, tras las correcciones, verde en 3201 s.

### Revision por pares (rust-wasm-reviewer, 2 rondas)

- Ronda 1 (96973691): 0 CRITICO, 1 IMPORTANTE, 4 MENOR.
  - H1 IMPORTANTE (disfraz): el filtro `finish` de `cerrada_por` podia anularse sin rojo. Corregido: escenario con `review` y `pausa` de otra persona; el mutante da rojo.
  - H2 MENOR: con dos `finish` ganaba la mas reciente. Corregido: gana la mas antigua, con test.
  - H3 MENOR: `generado.develop` no caia a `HEAD`. Corregido, con test en un repo con `main`.
  - H4 MENOR: la paridad con Topoplanet reimplementa su regla de recuento en el test en vez de ejecutar su panel. No se corrige: se acepta (copia de 7 MB fuera del repo; el test real va `#[ignore]`).
  - H5 MENOR: el desempate de `inicio` no tenia test. Corregido.
- Ronda 2 (2b1fcf3f): 0 CRITICO, 0 IMPORTANTE, 1 MENOR; H1, H2, H3 y H5 cerrados.
  - R2-1 MENOR: el `.rev()` dentro de un commit en `cierres` no tiene test (dos `finish` del mismo ID en un mismo mensaje). No se corrige: no puede darse, porque `finish` va firmado y exige red, asi que nunca viaja como pendiente en otro commit.

### Decisiones tomadas con lo recomendado

Tarea entera sin trocear; `cerrada_por` = login de la anotacion `finish`; tokens por fase en `tareas[]` (no en `metricas[]`) y `null` en lugar de 0; `persona` pasa a `asignado_a`; `proyecto.id` = nombre de la carpeta hasta F11-4; `tc2 panel` sin `--json` da `uso` hasta el servidor de la TASK-240.

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 49 | 70 | 21 | 0.30 | 0.70 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 14 | 60 | 46 | 0.77 | 0.23 |
| total | 71 | 130 | 59 | 0.45 | 0.55 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T12:14:26Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T12:23:32Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T12:23:56Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T14:30:59Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T16:35:50Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-21T16:35:50Z | diseno | agente:a764d0c67483c658c | 38 | 83459 | 1081180 | 12253 | - | 1176930 | - | - |
| 2026-12-21T16:35:50Z | diseno | agente:a9f3964d27a5cd507 | 28 | 63260 | 618304 | 11214 | - | 692806 | - | - |
| 2026-12-21T16:35:50Z | diseno | agente:a5a8dbdb5541a0d06 | 28 | 61886 | 587982 | 12216 | - | 662112 | - | - |
| 2026-12-21T16:35:50Z | implementacion | agente:ab361e39ce77055ca | 274 | 694010 | 35406520 | 105939 | - | 36206743 | - | - |
| 2026-12-21T16:35:50Z | revision | agente:a2d79f2879491bdde | 106 | 398847 | 7678955 | 38266 | - | 8116174 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a2d79f2879491bdde | claude-opus-5-5 |
| agente:a5a8dbdb5541a0d06 | claude-opus-5-5 |
| agente:a764d0c67483c658c | claude-opus-5-5 |
| agente:a9f3964d27a5cd507 | claude-opus-5-5 |
| agente:ab361e39ce77055ca | claude-sonnet-5-5 |
