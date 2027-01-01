---
formato: 2
id: "TASK-252"
titulo: "operacion CambiarDependencias en la rama de estado (parte b de TASK-250)"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-252-operacion-cambiardependencias-en-la-rama"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/ciclo.rs"]}
estimacion:
  calculada: "2026-12-23T02:23:00Z"
  nivel: "carril+complejidad"
  n: 8
  por_fase: {implementacion: [82, 135], rondas: [0, 0], cierre: [75, 91]}
  total: [175, 225]
  agente: null
tokens_diseno: null
tokens_implementacion: 4362511
tokens_revision: 5065837
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: ["TASK-251"]
---
## Objetivo

Operacion de estado que cambia las dependencias de una tarea planificada o en diseno, con todas las validaciones sobre el estado fresco dentro de aplicar, para la orden tc2 dependencias (TASK-252).

## Criterios de aceptacion

- [ ] CambiarDependencias quita y pone dependencias de una tarea planificada o en diseno con plan sin aprobar en un solo commit de la rama de estado que reescribe solo dependencias y actualizado del tarea.md y actualiza el ROADMAP; si no cambia nada da sin-cambios sin commit
- [ ] Rechaza con motivo y sin escribir: tarea en curso, terminada o descartada, plan ya aprobado, dependencia inexistente o con forma invalida y cambio que crea un ciclo que pasa por la tarea (autodependencia incluida); un ciclo ajeno no la bloquea y poner una descartada solo avisa

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte b de la TASK-250: operacion de estado `ciclo::dependencias::CambiarDependencias` (aun sin orden CLI: TASK-253).

- `aplicar` valida sobre el estado fresco: estado planificada o en-diseno, plan aprobado rechazado (`plan-aprobado`), forma de los ids (`dependencia-invalida`), existencia (`referencia-inexistente`), ciclo que pasa por la tarea con `grafo::ciclo_por` (autodependencia incluida; quitar puro nunca se rechaza por ciclo). Reescribe solo `dependencias` y `actualizado` con `Lanzada::reescribir`; idempotente (`sin-cambios`); `exige_red()=true`; avisa de las descartadas que se ponen (`descartadas()`). El ROADMAP en el mismo commit lo pone la orden (TASK-253) con `transaccion_con_roadmap`.
- Regla comun de existencia en `alta::existe_tarea` y `alta::exigir_existentes`, usada por `new`, `import` y esta operacion.
- Commits a740c13f y 41943bee. 9 tests nuevos, mutados. Dos verificaciones rapidas verdes (2660 s y 2779 s).

### Revision
- Ronda 1 (opus): rojo, 0-1-5. H1 IMPORTANTE duplicacion de la regla de existencia de `alta` (corregido). H2, H3, H4 y H6 MENOR, tests que faltaban y quitar/poner lo mismo (corregidos). H5 MENOR aceptado: si la tarea ya esta en un ciclo, cualquier poner se rechaza (falla cerrado; se sale con un quitar puro); documentado.
- Ronda 2 (opus): verde, 0-0-1. R2-1 MENOR aceptado: la doc del modulo dice que quitar y poner lo mismo no cambia nada, y solo es asi si la dependencia ya estaba (si no estaba, se anade).

### Seguimiento
- Matizar la frase de la doc del modulo (R2-1).
- Ningun test de lib de `alta` caza por si solo una regla de existencia anulada (cobertura anterior).
- Los mensajes reutilizados de importar dicen «No se ha importado nada»; la TASK-253 puede dar textos propios.

## Autorrevision

- 4D — a740c13f: helper buscado (tarea_de, por_estado, Lanzada::reescribir, situacion::calcular, grafo::ciclo_por, mensajes de importar y plan), usos buscados (reescribir ampliado a pub(super)), criterios citados C1 y C2, 6 tests mutados
- 4D ronda 2 — 41943bee: helper buscado (existe_tarea y exigir_existentes en alta), usos buscados (alta, dependencias e importar unificados; git/estado.rs no es la misma regla), criterios citados C1 y C2, 4 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 82 | 54 | 28 | 0.51 | 1.51 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 75 | 58 | 17 | 0.30 | 1.30 |
| total | 175 | 112 | 63 | 0.56 | 1.56 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T02:17:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T02:18:26Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T02:23:00Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T03:17:34Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T04:21:28Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T04:21:28Z | implementacion | agente:aadbdadb7cdfe51eb | 70 | 297609 | 4028168 | 36664 | - | 4362511 | - | - |
| 2026-12-23T04:21:28Z | revision | agente:ac0e40e20feb4b606 | 84 | 303090 | 4728020 | 34643 | - | 5065837 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:aadbdadb7cdfe51eb | claude-sonnet-5-5 |
| agente:ac0e40e20feb4b606 | claude-opus-5-5 |
