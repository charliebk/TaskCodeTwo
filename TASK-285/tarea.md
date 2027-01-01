---
formato: 2
id: "TASK-285"
titulo: "finish exige persona siempre"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-285-finish-exige-persona-siempre"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:identidad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T12:03:39Z"
  nivel: "carril"
  n: 16
  por_fase: {implementacion: [90, 107], rondas: [0, 0], cierre: [58, 85]}
  total: [141, 180]
  agente: null
tokens_diseno: 9509603
tokens_implementacion: 6699065
tokens_revision: 3813528
creado: "2026-12-27"
actualizado: "2026-12-29"
dependencias: ["TASK-263"]
---
## Objetivo

Cerrar el seguimiento de la adenda TASK-245 de F11-1: tc2 finish exige la identidad persona por cualquier camino, no solo en el confirmado. Es bloqueante de la consola del agente embebida (contencion C1 del ADR F11-2).

## Criterios de aceptacion

- [ ] finish lanzado sin TTY y sin --confirmar so se rechaza con identidad rol=persona (test)
- [ ] finish de la persona por terminal sigue igual (test)
- [ ] finish --confirmar so sin cambios (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

**Implementado** (commit 7f1b85c9, PR 50):
- `finish` exige la persona por cualquier camino: `identidad::exigir_persona` es la primera sentencia de `terminar::paso`, antes de `git::traer`, la configuracion y la lectura del estado. El agente se rechaza con codigo 3, `motivo=identidad rol=persona`, sin escribir nada.
- `FINISH_SIN_PERSONA` y `QUE_FINISH` reescritos en es/en con RR-04; referencia regenerada.
- Tests: helpers `ana_persona` y `lanzar_finish` (sin tocar `ana()` ni `lanzar`); `equipo.rs` cierra como persona; tres tests nuevos n19 (terminal del agente sin escribir, E2E sin TTY con codigo 3, la persona cierra igual).
- ADR: adenda TASK-285 en F11-2 y remision en F11-1 (adenda TASK-245, punto 5).

**Verificacion**: `tc2 verificar --perfil rapida` en verde (2943 s); 4 mutantes del implementador y 2 del revisor, todos en rojo.

**Revision** (ronda 1, code-quality-reviewer, independiente): VERDE, 0 hallazgos. Observaciones fuera del diff, no corregidas: la linea 84 de F11-2 (hechos de partida historicos) sigue diciendo que el finish de terminal no exige persona, lo corrige la adenda; `QUE_FINISH` repite la idea del rechazo del agente (redundante, no incorrecto).

**Fuera de alcance (declarado)**: `lote fin` sigue cerrando sin exigir persona (D4), porque depende del merge del PR por la persona en GitHub.

**Riesgo 1** (que el vigilante no pueda cerrar): el cierre de esta misma tarea por el vigilante es la prueba real.

## Autorrevision

- 4D — 7f1b85c9: helper buscado (identidad::exigir_persona, comun::terminar::lanzar_como, tarea_en), usos buscados (lanzar en tests/terminar.rs y equipo.rs), criterios citados (N19, RR-04, F11-2 C1), 4 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 90 | 60 | 30 | 0.50 | 1.50 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 58 | 17 | 41 | 2.36 | 3.36 |
| total | 141 | 77 | 64 | 0.82 | 1.82 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T01:53:52Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T02:04:41Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T12:03:39Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T13:08:36Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T13:25:52Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-29T13:25:52Z | diseno | agente:a9ef62d067f7d26c5 | 138 | 194172 | 9276382 | 38911 | - | 9509603 | - | - |
| 2026-12-29T13:25:52Z | implementacion | agente:a1a19153d60ef34bc | 100 | 174021 | 6498056 | 26888 | - | 6699065 | - | - |
| 2026-12-29T13:25:52Z | revision | agente:a111df8a260d9bc07 | 62 | 149335 | 3649202 | 14929 | - | 3813528 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a111df8a260d9bc07 | claude-opus-5-5 |
| agente:a1a19153d60ef34bc | claude-opus-5-5 |
| agente:a9ef62d067f7d26c5 | claude-opus-5-5 |
