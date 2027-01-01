---
formato: 2
id: "TASK-294"
titulo: "Rellenar los tokens de las tareas cerradas sin coste desde el 2026-12-19"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: null
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-294-rellenar-los-tokens-de-las-tareas"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:token"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2027-01-01T22:05:37Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [60, 64], rondas: [0, 0], cierre: [17, 52]}
  total: [77, 117]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2027-01-01"
dependencias: ["TASK-262"]
---
## Objetivo

Seguimiento de la TASK-262 (D9): 58 tareas cerradas por tc2 desde el 2026-12-19 tienen los tres tokens a null. Con la lectura de subagentes por tarea de la TASK-262 (agentes_de_tarea), rellenar sus filas agente:, tokens por fase y ## Modelos desde las transcripciones de Claude Code antes de que se borren (cleanupPeriodDays, 30 dias por defecto).

## Criterios de aceptacion

- [ ] Orden o modo explicito que rellena tareas terminadas sin coste, idempotente y sin tocar las que ya tienen tokens (test)
- [ ] Relleno aplicado en TaskCodeTwo con el recuento antes y despues documentado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementada la orden `tc2 rellenar-coste [--json] [--simular]` (commit 53bb408b, PR 65). Rellena los tokens por fase, las filas `agente:` de `## Coste` y `## Modelos` de las tareas terminadas con las tres fases de tokens a null. Los datos salen de las transcripciones de los subagentes de Claude Code, y la orden reutiliza `agentes_de_tarea` y `anotar_agentes` de la TASK-262. Las filas quedan fechadas en el último `finish`, sin fila de transición. Todo se escribe en un solo commit de la rama de estado, y la orden es idempotente.

### Relleno aplicado en TaskCodeTwo (2027-01-01)

Lo lanzó el agente con el binario de la rama, tras la revisión en verde.

| paso | línea |
|---|---|
| antes (`--simular`) | `rellenar-coste ok candidatas=61 simulado=si con-agentes=61 agentes=229` |
| aplicar | `rellenar-coste ok candidatas=61 commit=bcee19e787d6 intentos=1 tareas=al-dia rellenadas=61 agentes=229` |
| repetir (idempotencia) | `rellenar-coste sin-cambios candidatas=0` |
| después (`--simular`) | `rellenar-coste ok candidatas=0 simulado=si con-agentes=0 agentes=0` |

- El commit de estado es `bcee19e787d63e47d09242d87fe8f4ef8ce16a8c` (`estado: rellenar-coste`) y toca 61 `tarea.md`.
- Comprobado a mano en la TASK-297: `tokens_diseno: 3831168`, `tokens_implementacion: 10987666` y `tokens_revision: 3226465`, con sus filas `agente:` fechadas en su `finish` (2026-12-31T04:46:30Z).
- Fueron 61 tareas y no las 58 del enunciado. Las 3 de más son TASK-262, TASK-295 y TASK-297, que cerraron después de escribirse la tarea.

### Pruebas

- T1, T2 (unitarios) y T3 (integración).
- 6 mutantes del implementador, todos detectados.
- La verificación rápida salió en verde (2915 s).

### Revisión (ronda 1, verde)

No hubo hallazgos críticos ni importantes. Los tres MENOR se aceptan sin corregir, por ciclo corto:

- **R1:** ningún test fija que una tarea con fila `finish` pero no terminada quede fuera. El código sí lo comprueba (`cierre_de_candidata` exige `TERMINADA`).
- **R2:** la elección del último `finish` cuando hay varias filas no está probada.
- **R3:** la anotación con dueño lleva varios IDs unidos por comas y `AnotacionConDueno::leer` no la entiende. Hoy es inocuo, porque `exige_red()` es `true` y ningún lector la necesita.

### Hallazgo lateral, no corregido

El `tc2` instalado en la máquina es la `0.1.0-rc.1`, anterior a la TASK-262. Por eso la TASK-295 y la TASK-297 cerraron sin tokens. Mientras no se actualice, cada `finish` reabrirá el hueco. `tc2 rellenar-coste` lo puede volver a cerrar en cualquier momento.

## Autorrevision

- 4D — 53bb408b: helper buscado (agentes_de_tarea, anotar_agentes, tokens_por_fase, subagente de tests movido a comun), usos buscados (finish, modelos), criterios citados (D1-D8), 6 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 60 | 60 | 0 | 0.01 | 1.01 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 17 | 17 | 0 | 0.03 | 1.03 |
| total | 77 | 76 | 1 | 0.01 | 1.01 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2027-01-01T20:41:46Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2027-01-01T20:53:54Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2027-01-01T22:05:37Z | start | automatico | agente | 0.1.0-rc.1 |
| 2027-01-01T23:12:30Z | review | automatico | agente | 0.1.0-rc.1 |
| 2027-01-01T23:29:00Z | finish | automatico | persona | 0.1.0-rc.1 |
