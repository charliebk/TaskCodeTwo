---
formato: 2
id: "TASK-235"
titulo: "check carril parte a: puerta del plan aprobado en tc2 carril (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-235-check-carril-parte-a-puerta-del-plan"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-21T02:41:43Z"
  nivel: "carril+complejidad+tamano"
  n: 6
  por_fase: {implementacion: [85, 107], rondas: [0, 0], cierre: [70, 81]}
  total: [135, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: 31749509
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-21"
dependencias: ["TASK-180a"]
---
## Objetivo

Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte a: busqueda del approve en git/estado.rs, --base/--rama/--firma en tc2 carril, puerta con cuenta_como_aprobacion y Plan-Blob; hotfix y riesgo alto salen en rojo con motivo hasta la parte c.

## Criterios de aceptacion

- [ ] el check carril sale en rojo en funcionalidad o riesgo alto sin la aprobacion del plan (test de fixture)
- [ ] con las puertas cumplidas el check carril sale en verde (test de fixture)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado (PR #17, commits bb99302c..f881fb78):

- `tc2 carril --base <ref> --rama <rama> [--firma <json>]` impone la puerta del plan: `aprobacion_vigente` (git/estado.rs) busca el commit de la rama de estado con el trailer `Plan-Blob:` del `plan-final.md` actual (linea entera) y anotacion `approve` de esa tarea o `approve-hito` de su sprint cuyo commit escribio `<id>/tarea.md`; la firma de ese commit se cruza por `sha` con el JSON de la plataforma (`firmas_de_json` en plataforma/github.rs, `CommitApi` con `sha`) y `cuenta_como_aprobacion` (persona de la lista, firma verificada, sin web-flow ni Bot). Tope de 4 MiB para `--firma`.
- Sin `--base`: `puertas=sin-evaluar` (compatibilidad). En rojo: `rechazada motivo=puerta puertas=[falta:sin-aprobacion|falta:firma-no-vale|falta:firma-sin-leer|firma-de-otro-commit|no-se-pudo-comprobar|tarea-no-leida|sin-tarea|sin-fila|falta:revision-ia-sin-imponer]`, conservando las claves del carril y `aprobaciones=<sha>` si falta la firma. Riesgo alto con dos o mas personas: `falta:d6a-sin-imponer`.
- `tareas_de` recorre las partes a-z sin cortar en un hueco; una parte que no se lee da `tarea-no-leida`.
- Ayudantes de plan firmado movidos de tests/aprobar.rs a tests/comun/remoto.rs (Regla 4D). Catalogo es/en y referencia es/en.
- Tests: 18 en tests/carril.rs (repo real, approve firmado con clave SSH de fixture, firma de plataforma como JSON de fixture), 19 mutantes en rojo entre implementacion y rondas.

Revision independiente (opus, rust-wasm-reviewer):

- Ronda 1: 1 CRITICO, 1 IMPORTANTE, 6 MENOR, todos corregidos. H1 CRITICO: un approve-hito avalaba cualquier tarea con el mismo Plan-Blob (se ata al sprint). H2 IMPORTANTE: con --base una --tarea ilegible daba verde (ahora rojo `tarea-no-leida`). H3-H6 tests que faltaban (approve de otra tarea, trailer en linea entera, una persona en riesgo alto, tope de 4 MiB); H7 `map_while(.ok())` cortaba las partes en silencio; H8 codificacion de un comentario de tests/aprobar.rs.
- Ronda 2: 1 CRITICO (H1b): el sprint no dice que tareas entraron en el lote; una tarea creada o movida al sprint despues del approve heredaba la aprobacion. Corregido: el commit approve-hito tiene que haber escrito `<id>/tarea.md`.
- Ronda 3: sin hallazgos. Un approve-hito como commit raiz falla cerrado con error.

No corregido: la condicion `a.id == sprint` queda redundante tras H1b (inocua); una linea en blanco quitada entre `aprobacion_vigente` y `static TEMPORALES`. Si varias partes tienen distinto tipo, la fila se elige por la primera release/hotfix (sin test).

Verificacion: `tc2 verificar --perfil rapida` en verde tres veces (2648 s, 2656 s y 2591 s).

## Autorrevision

- 4D — 0c5ea963: helper buscado (firma_commit, objeto_de, AnotacionConDueno, ayudantes de aprobar a comun), usos buscados (CommitApi, declarado_de), criterios citados, 10 tests mutados
- 4D ronda 2 — cca0e8b0: helper buscado (planificada_con en comun), usos buscados (aprobacion_vigente, tareas_de), criterios citados, 8 tests mutados
- 4D ronda 3 — f881fb78: helper buscado (git::ficheros_entre reutilizado), usos buscados (aprobacion_vigente), criterios citados, 1 test mutado

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 85 | 59 | 26 | 0.44 | 1.44 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 70 | 111 | 41 | 0.37 | 0.63 |
| total | 135 | 170 | 35 | 0.21 | 0.79 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:29Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:08:43Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T02:41:43Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T04:28:49Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T07:59:49Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-21T07:59:49Z | implementacion | agente:acfe88c68116b08a6 | 308 | 1284532 | 30357745 | 106924 | - | 31749509 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:acfe88c68116b08a6 | claude-sonnet-5-5 |
