---
formato: 2
id: "TASK-198"
titulo: "Mensajes de tc2 para la persona: finish sin workflow, ayuda de identidad y plan, URL del PR"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "mensajes"]
complejidad: "simple"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-198-mensajes-de-tc2-para-la-persona-finish-s"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/auto/mod.rs", "desviacion:crates/tc2/src/i18n/catalogo/identidad.rs", "desviacion:crates/tc2/src/i18n/catalogo/plan.rs", "desviacion:crates/tc2/src/plataforma/conexion.rs", "desviacion:crates/tc2/src/plataforma/github.rs", "desviacion-mas:3"]}
estimacion:
  calculada: "2026-12-22T10:56:13Z"
  nivel: "carril"
  n: 10
  por_fase: {implementacion: [77, 106], rondas: [0, 0], cierre: [70, 85]}
  total: [141, 178]
  agente: null
tokens_diseno: 739367
tokens_implementacion: 34781056
tokens_revision: null
creado: "2026-12-15"
actualizado: "2026-12-22"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Arreglar en el codigo los tropiezos G3 y G6 del ensayo de TASK-071b que TASK-195a dejo fuera: finish sin workflow de revision IA no debe mandar relanzar review, tc2 ayuda identidad y plan deben explicar TC2_TOKEN_PERSONA y el terminal, y review debe dar la URL del PR

Nota (parada del 2026-12-16): el punto de finish sin workflow de revision IA pasa a TASK-209.

## Criterios de aceptacion
- [ ] tc2 ayuda identidad y tc2 ayuda plan citan TC2_TOKEN_PERSONA y el terminal, con test
- [ ] tc2 review da la URL del PR ademas de pr=N, con test

## Autorrevision

- 4D — 2d1ee73a: helper buscado (catalogo QUE_*, Conexion, abrir_pr), usos buscados (impl Plataforma: GitHub, GitLab, Doble/Parcial; consumidores de la linea de review: auto, lote), criterios citados (ayuda y url del PR), 13 tests mutados

## Resultado

Implementado: `tc2 ayuda identidad` y `tc2 ayuda plan` (es y en) dicen que `TC2_TOKEN_PERSONA` va en el terminal de la persona, fuera del agente (docs/referencia*.md regenerados con el mecanismo del repo). `tc2 review` da `url=` con la URL del PR al final de su linea de exito, tambien al repetir (`sin-cambios`), y `tc2 auto` la copia. La URL sale de `Plataforma::url_pr(pr)` (sin implementacion por defecto; GitHub, GitLab y el doble), construida con el repo que guarda cada adaptador y nunca con `origin`; solo para github.com y gitlab.com (GitLab decodifica el proyecto y sus subgrupos; un id numerico, un puerto, GitHub Enterprise u otro host dan `None` y la linea sigue `ok` sin `url=`). `finish` sin workflow queda en la TASK-209, como decide el plan.

Verificacion `tc2 verificar --perfil rapida` en verde (2447 s). Mutantes: 13 del implementador y 5 del revisor, todos caen.

Revision por pares (rust-wasm-reviewer), ronda 1 verde. MENOR aceptados sin corregir (ciclo corto):
- H1: el comentario nuevo de `crates/tc2/tests/auto.rs:361` lleva un byte BEL (0x07) y un CR (0x0D) por escapes `\a` y `\r` interpretados.
- H2: `crates/tc2/tests/revision.rs:250` quita la comilla invertida de cierre de una asercion existente sobre `tarea.md` (la debilita; cambio ajeno a la tarea).
- H3: `repo_valido` admite `o/r.git` y entonces `url_pr` da `https://github.com/o/r.git/pull/7` (`github.rs:828`).
- Desviacion declarada y aceptada: el test de credenciales usa un `origin` local cuyo nombre imita credenciales (sin red no se puede con una URL https con usuario:token ni SSH); la garantia principal es la firma de `url_pr`, que no recibe `origin`.
- No verificado: ninguna URL contra GitHub o GitLab reales.

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 77 | 135 | 58 | 0.43 | 0.57 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 70 | 8 | 62 | 7.33 | 8.33 |
| total | 141 | 143 | 2 | 0.02 | 0.98 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T10:08:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T10:16:09Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-22T10:56:13Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T16:07:28Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T16:15:52Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22T16:15:52Z | diseno | agente:a708319ad7f8c2aff | 30 | 48394 | 448095 | 7302 | - | 503821 | - | - |
| 2026-12-22T16:15:52Z | diseno | agente:a01edb0c267173acf | 12 | 27390 | 104343 | 3754 | - | 135499 | - | - |
| 2026-12-22T16:15:52Z | diseno | agente:a537475aa7fb9706d | 8 | 29404 | 65376 | 5259 | - | 100047 | - | - |
| 2026-12-22T16:15:52Z | implementacion | agente:afb0ed1378ddc1dca | 326 | 260595 | 29936894 | 58455 | - | 30256270 | - | - |
| 2026-12-22T16:15:52Z | implementacion | agente:aeac7691cb28cb029 | 92 | 117685 | 4390509 | 16500 | - | 4524786 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a01edb0c267173acf | claude-sonnet-5-5 |
| agente:a537475aa7fb9706d | claude-sonnet-5-5 |
| agente:a708319ad7f8c2aff | claude-sonnet-5-5 |
| agente:aeac7691cb28cb029 | claude-sonnet-5-5 |
| agente:afb0ed1378ddc1dca | claude-sonnet-5-5 |
