---
formato: 2
id: "TASK-286"
titulo: "reasignar solo por persona: el agente nunca asigna"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-286-reasignar-solo-por-persona-el-agente"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M02", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T14:30:02Z"
  nivel: "carril"
  n: 17
  por_fase: {implementacion: [89, 107], rondas: [0, 0], cierre: [52, 85]}
  total: [141, 180]
  agente: null
tokens_diseno: 3170725
tokens_implementacion: 7046005
tokens_revision: 3937411
creado: "2026-12-27"
actualizado: "2026-12-29"
dependencias: ["TASK-263"]
---
## Objetivo

Quitar al agente del dueno el camino de tc2 reasignar (D3a de la TASK-081, ciclo/liberar.rs), segun la decision 6 de Carlos en el ADR F11-2. liberar de la tarea propia por su agente y start sobre una tarea libre siguen permitidos.

## Criterios de aceptacion

- [ ] reasignar lanzado por el agente del dueno se rechaza con requiere-persona (test)
- [ ] La persona duena reasigna por TTY (test)
- [ ] liberar de la propia por su agente sigue permitido (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

**Implementado** (commit 95d93062, PR 51):
- `reasignar` lanzado por el agente se rechaza con `requiere-persona` tambien sobre la tarea propia y sobre una libre (regla en `Reasignar::aplicar`, tras estado, «ya la lleva» y `permiso`), con codigo 3 y sin escribir. La persona reasigna por TTY; `liberar` de la propia por su agente sigue permitido.
- Texto nuevo `REASIGNAR_SIN_PERSONA` y `QUE_REASIGNAR` en el catalogo es/en; referencia regenerada.
- `quita_el_progreso` extraida en `lib.rs` con unitario (D4), porque M4 ya no podia cubrirlo por el binario.
- Tests: c3, c8, uso_y_json, c5 de estimacion, m4 de progreso y dos unitarios ajustados; nuevos `n20_el_agente_nunca_asigna`, `n20_el_agente_no_reasigna_la_propia_y_si_la_libera` (propia y libre) y `quita_el_progreso_solo_al_soltar_la_tarea`.
- ADR: adenda TASK-286 en F11-2 (y nota en la linea 80); F1-2 remite a ella.

**Divergencias con el plan**: el n20 de integracion prueba tambien una tarea libre; `uso_y_json` toma la huella tras el fetch; c8 comprueba ademas `motivo=sin-publicar`.

**Verificacion**: `tc2 verificar --perfil rapida` en verde (3057 s); 8 mutantes del implementador y 4 del revisor, todos en rojo.

**Revision** (ronda 1, code-quality-reviewer, independiente): VERDE, 0 CRITICO, 0 IMPORTANTE, 1 MENOR.
- M1 (MENOR, aceptado sin corregir por ciclo corto): el diagnostico `REASIGNAR_SIN_PERSONA` sugiere siempre `tc2 liberar {id}`, que no aplica con una tarea propia en-revision (estado-no-valido) ni con una libre (sin-cambios). Es solo una pista; el rechazo es correcto.
- Observaciones sin hallazgo: el criterio 2 se prueba con `Quien::Persona` inyectado (como en TASK-285); `uso_y_json` ya no cubre el JSON de un reasignar correcto; F11-2 linea 361 conserva contexto historico.

**Residuos declarados**: `--confirmar so` en reasignar queda para N2/N11; A5/RN-06 (TTY fabricado) lo contiene C1.

## Autorrevision

- 4D — 95d93062: helper buscado (Dejar::permiso, Fallo::de_tarea, como_persona, identidad::exigir_persona descartado por motivo), usos buscados (reasignar en tests liberar/estimacion/progreso y lib.rs:740), criterios citados (N20, decision 6 F11-2, D3a TASK-081), 8 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 89 | 53 | 36 | 0.67 | 1.67 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 52 | 10 | 42 | 3.96 | 4.96 |
| total | 141 | 64 | 77 | 1.21 | 2.21 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T13:26:52Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T13:32:35Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T14:30:02Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T15:37:58Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T15:48:27Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-29T15:48:27Z | diseno | agente:aefa2539d0c8a10e9 | 58 | 151369 | 2992607 | 26691 | - | 3170725 | - | - |
| 2026-12-29T15:48:27Z | implementacion | agente:aab669a3d59f3dbd5 | 108 | 350244 | 6663014 | 32639 | - | 7046005 | - | - |
| 2026-12-29T15:48:27Z | revision | agente:ae76b1e3ecfcba9c8 | 60 | 158860 | 3761091 | 17400 | - | 3937411 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:aab669a3d59f3dbd5 | claude-opus-5-5 |
| agente:ae76b1e3ecfcba9c8 | claude-opus-5-5 |
| agente:aefa2539d0c8a10e9 | claude-opus-5-5 |
