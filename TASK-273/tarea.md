---
formato: 2
id: "TASK-273"
titulo: "Reparto en cadenas por persona (modulo reparto)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-273-reparto-en-cadenas-por-persona-modulo"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "diluvio:939/750"]}
estimacion:
  calculada: "2026-12-28T15:46:39Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [53, 60], rondas: [0, 0], cierre: [9, 45]}
  total: [69, 141]
  agente: null
tokens_diseno: 6199872
tokens_implementacion: 17895684
tokens_revision: 3163497
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: ["TASK-263"]
---
## Objetivo

zonas en el plan, modulo puro reparto con reparto::proponer, tc2 next --personas N y campo reparto del contrato con esperas[] y solapes[] (ADR F11-2, pieza 6).

## Criterios de aceptacion

- [ ] Esperas cruzadas y solapes por zonas (test)
- [ ] Sin zonas avisa de que choca con todas (test)
- [ ] Misma salida en next --personas N y en el contrato (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado el reparto en cadenas por persona (ADR F11-2, pieza 6):

- `reparto.rs`, modulo puro: `proponer(piezas, n)` reparte por listas con tiempo simulado. Respeta las dependencias, no pone a la vez dos tareas con zonas que se solapan y marca las esperas entre cadenas, los solapes de zonas entre cadenas y `choca_con_todas` (tareas sin zonas, que van solas y con aviso `AVISO_CHOCA_CON_TODAS`). Si la persona que termino una dependencia esta libre, la tarea sigue con ella; si no, la que lleva mas tiempo libre.
- `zonas_del_plan` lee la seccion `## Zonas` del `plan-final.md`, validada con `glob::compilar`; `solape::zonas_solapan` compara por prefijo de componentes.
- `situacion::reparto` es la unica fuente para `tc2 next --personas N` (1 a 20) y para el campo aditivo `Panel.reparto` (N = max(1, personas.yml)). Duracion: mediana de la estimacion, si no la `Duracion estimada` del plan, si no 55 min.
- `que_trae` de la peticion de plan pide la seccion de zonas. Referencia regenerada.
- 9 tests nuevos (y dos ampliados), cada uno comprobado por mutacion. Verificacion rapida en verde (2801 s) sobre 4185767a.

Desviaciones del plan, aceptadas en revision:

- El escenario del test del criterio 1 es distinto del del plan: el del plan no producia ningun solape entre cadenas distintas.
- Las claves `cadena-1..N` llevan digitos (precedente `estimacion-p80`), y los tests de `--personas` comprueban el JSON a mano en vez de `comun::contrato`.
- Los avisos en texto salen por `con_avisos` (stdout, como el de frescura) y en JSON en `avisos_persona`, no por stderr.
- Las zonas van como seccion del plan y no como campo de la tarea (D1): se aparta en la forma del ADR F1-17; queda para una adenda.

Revision:

- Ronda 1 (da49e75e), rojo: R1-I1 IMPORTANTE, la cadena lineal saltaba de persona y sacaba esperas innecesarias (corregido en 4185767a). R1-M1 MENOR, sin test de «en marcha primero» (corregido, `en_marcha_primero`). R1-M2 MENOR, sin test de la precedencia de la estimacion (corregido).
- Ronda 2 (4185767a), verde: R1-I1 cerrado. Dos MENOR aceptados sin corregir (ciclo corto): R2-M1, ningun test fija que la persona de la dependencia tenga que estar libre (en una bifurcacion podria solaparse); R2-M2, ningun test fija el desempate por la persona de numero menor.
- Un test de `tests/soporte.rs` esperaba el texto de uso antiguo de `next`; se corrigio en da49e75e antes de la revision.

## Autorrevision

- 4D — da49e75e: helper buscado (solape, glob::compilar, Estimacion::leer, con_avisos), usos buscados (texto de uso de next en tests), criterios citados, 7 tests mutados
- 4D ronda 2 — 4185767a: helper buscado (fin de dependencias en proponer), usos buscados (aserciones del reparto en tests), criterios citados, 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 53 | 104 | 51 | 0.49 | 0.51 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 9 | 59 | 50 | 0.85 | 0.15 |
| total | 69 | 163 | 94 | 0.58 | 0.42 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T14:24:57Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T14:35:06Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T15:46:39Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T17:40:30Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T18:49:52Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-28T18:49:52Z | diseno | agente:acc9badd55150884d | 82 | 212811 | 5942944 | 44035 | - | 6199872 | - | - |
| 2026-12-28T18:49:52Z | implementacion | agente:aab10073dbb86c32d | 186 | 486519 | 17328308 | 80671 | - | 17895684 | - | - |
| 2026-12-28T18:49:52Z | revision | agente:a6786b083a378cb14 | 32 | 151245 | 1797341 | 15412 | - | 1964030 | - | - |
| 2026-12-28T18:49:52Z | revision | agente:a855198c3d7cac311 | 30 | 92742 | 1096856 | 9839 | - | 1199467 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a6786b083a378cb14 | claude-opus-5-5 |
| agente:a855198c3d7cac311 | claude-opus-5-5 |
| agente:aab10073dbb86c32d | claude-opus-5-5 |
| agente:acc9badd55150884d | claude-opus-5-5 |
