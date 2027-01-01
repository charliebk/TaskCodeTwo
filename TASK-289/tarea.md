---
formato: 2
id: "TASK-289"
titulo: "finish confirmado: test del confirmador real por el binario y rechazos en la referencia"
tipo: "fix"
sprint: 0
etiquetas: ["panel", "seguridad"]
complejidad: "simple"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-289-finish-confirmado-test-del-confirmador"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T16:33:27Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [56, 90], rondas: [0, 0], cierre: [9, 10]}
  total: [65, 143]
  agente: null
tokens_diseno: 4997608
tokens_implementacion: 6608149
tokens_revision: 4605865
creado: "2026-12-29"
actualizado: "2026-12-30"
dependencias: ["TASK-258"]
---
## Objetivo

Seguimiento de la TASK-258 (H1 y observaciones de su revision): volver a fijar que finish --confirmar so lanzado por el binario usa el confirmador real (tarea con rama en el fixture, motivo del canario), documentar en la ayuda de finish los rechazos sin-punta, version-cambiada y carril-no-soportado, y rechazar el hotfix confirmado antes de pedir el gesto.

## Criterios de aceptacion

- [ ] Un test por el binario con tarea con rama da el motivo del canario en finish --confirmar so (test, comprobado por mutacion en lib.rs)
- [ ] La ayuda de finish y docs/referencia nombran los rechazos del camino confirmado
- [ ] Un hotfix con --confirmar so se rechaza sin pedir el gesto (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

- Implementado (bde89835): helper `carril_confirmado` en `terminar/mod.rs`, usado en `leer(tras)` de `terminar_confirmado_con_tokens` (tras el fetch, despues de `sin-punta`) y en `paso` (comprobacion tras el gesto). Un hotfix con `--confirmar so` sale `carril-no-soportado` sin gesto ni token.
- `QUE_FINISH` (es y en) y `docs/referencia*.md` nombran `sin-punta`, `version-cambiada` y `carril-no-soportado`; nota TASK-289 en el ADR F11-1.
- Tests: T1 `t289_finish_confirmar_so_por_el_binario_llega_al_confirmador_real`, T2 `t289_ayuda_de_finish_nombra_los_rechazos_confirmados`, T3a (amplia `t258_finish_confirmado_de_un_hotfix_no_integra`), T3b `..._durante_el_gesto_no_integra` y T3c `..._antes_de_lanzar_no_pide_el_gesto` (no previsto en el plan: el mutante `if tras` -> `if !tras` sobrevivia a T3a).
- Mutantes del implementador: 8 de 8 muertos (a, b y c en `lib.rs`; M1-M5). Verificacion rapida en verde (2947 s).
- Revision rev1 (code-quality-reviewer): verde, 0 CRITICO, 0 IMPORTANTE, 1 MENOR aceptado sin corregir (ciclo corto): H1, ningun test fija que una rama `lote/*` con `--confirmar so` salga `carril-no-soportado` antes del gesto (mutante F sobrevive).
- Divergencia conocida, aceptada: con `--confirmar so`, una tarea ya terminada cuya rama sea `hotfix/*` o `lote/*` sale ahora `carril-no-soportado` (codigo 3, sin gesto ni escritura) en vez de un cierre idempotente.
- Observaciones sin hallazgo: la nota del ADR no cita T3c; T3b y T3c repiten unas 8 lineas de `cambiar_estado` en los tests.

## Autorrevision

- 4D — bde89835: helper buscado (rechazo_de_rama, HOTFIX_CONFIRMADO reutilizados en carril_confirmado; paso usa el mismo helper), usos buscados (paso y leer(tras) de terminar_confirmado_con_tokens), criterios citados (CA del confirmador real, ayuda con los tres rechazos, hotfix antes del gesto), 8 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 56 | 54 | 2 | 0.03 | 1.03 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 9 | 24 | 15 | 0.62 | 0.38 |
| total | 65 | 78 | 13 | 0.16 | 0.84 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T13:05:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T13:12:02Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T16:33:27Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T17:36:13Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T17:59:48Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-30T17:59:48Z | diseno | agente:a9223f4ec48060922 | 78 | 182012 | 4787667 | 27851 | - | 4997608 | - | - |
| 2026-12-30T17:59:48Z | implementacion | agente:a3987a178a4b44afc | 102 | 163094 | 6413811 | 31142 | - | 6608149 | - | - |
| 2026-12-30T17:59:48Z | revision | agente:a168f17a509022dfe | 76 | 147093 | 4436172 | 22524 | - | 4605865 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a168f17a509022dfe | claude-opus-5-5 |
| agente:a3987a178a4b44afc | claude-opus-5-5 |
| agente:a9223f4ec48060922 | claude-opus-5-5 |
