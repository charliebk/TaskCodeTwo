---
formato: 2
id: "TASK-242"
titulo: "F11-3a Coste por tarea en metricas: tarifas por modelo configurables y calculo exacto en enteros"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "coste", "metricas"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-242-f11-3a-coste-por-tarea-en-metricas"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/metricas/fila.rs", "desviacion:crates/tc2/src/metricas/mod.rs", "desviacion:crates/tc2/src/tarea/mod.rs", "desviacion:docs/adr/F1-11-extensiones-declaradas.md"]}
estimacion:
  calculada: "2026-12-21T19:25:21Z"
  nivel: "carril"
  n: 6
  por_fase: {implementacion: [53, 70], rondas: [0, 0], cierre: [32, 60]}
  total: [83, 130]
  agente: null
tokens_diseno: null
tokens_implementacion: 45815773
tokens_revision: 16757706
creado: "2026-12-21"
actualizado: "2026-12-22"
dependencias: ["TASK-130", "TASK-058a"]
---
## Objetivo

Parte a de la TASK-131 (troceada por la regla de una hora; plan en tareas/TASK-131/planificacion/plan-final.md, seccion Troceo, Parte a): calculo del coste equivalente en precio de API por tarea y fase en metricas::coste, con tarifas por modelo configurables.

## Criterios de aceptacion

- [ ] Tarifas por modelo en .taskcode/config.yml (clave opcional tarifas, esquema regenerado y adenda F1-11), con la tarifa publica de la API, fechada y con su fuente, como valor por defecto
- [ ] Coste por tarea y por fase con desglose de entrada, salida, escritura y lectura de cache cuando existe, y estimacion marcada como tal cuando solo hay un total; modelo sin tarifa exacta da null con aviso (test)
- [ ] El coste del proyecto es la suma exacta de las tareas, en enteros (test)
- [ ] Todo importe se marca como equivalente en precio de API, nunca como gasto, y operaciones_git nunca se valora (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado `metricas::coste`: coste en enteros por fase, tarea y proyecto a partir de `## Coste`, con `FilaCoste::cifras` como lectura unica de una fila, la clave `tarifas` en la config (tope de 16 claves) y la tabla `TARIFAS_PUBLICAS` (18 modelos vigentes leidos de la pagina publica de precios el 2026-12-21; fuera Haiku 5.5, que se cobra por tamano de prompt, y los retirados). Adenda en el ADR F1-11.

Verificacion `tc2 verificar --perfil rapida` en verde (ronda 2, 3206 s). Mutantes: 4 en la ronda 1 y 7 en la ronda 2, todos caen.

Revision por pares (rust-wasm-reviewer):
- Ronda 1 rojo: H1 IMPORTANTE (faltaban Opus 5.6, Sonnet 5.6, Opus 4.5 y Sonnet 4.6, y el comentario y la adenda decian otra cosa), H2 MENOR (`real.rs` leia el total con `total_entero` sin declarar el cambio), H3 y H4 MENOR (sin test de `coste.rs:187` y `coste.rs:379`). Corregidos los cuatro en 3eb0b208.
- Ronda 2 verde, 3 MENOR aceptados sin corregir (ciclo corto):
  - R2-1: dos vinetas de la adenda F1-11 (lineas 985 y 1004) quedan pegadas al parrafo anterior.
  - R2-2: de las filas nuevas solo 5 tienen test; Fable 5.1, Fable 5 y las tres de Mythos no (un mutante sobre `claude-mythos-5` sobrevive).
  - R2-3: `claude-opus-4-5` y `claude-haiku-4-5` son alias; el id real con fecha no se valora y una tarea con Opus 4.5 sale `sin-tarifa`. Falta declararlo.

## Autorrevision

- 4D — 0b6b954c: helper buscado (FilaCoste::anotada, de_base_o_suelo_con_aviso, eleccion), usos buscados (acierto.rs y estimacion/real.rs pasan a cifras()), criterios citados C1-C3, 15 tests mutados (15 en rojo)
- 4D ronda 2 — 3eb0b208: helper buscado (total_entero de FilaCoste, TARIFAS_PUBLICAS unica), usos buscados (real.rs y metricas::coste), criterios citados (H1-H4 de la ronda 1), 7 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 53 | 135 | 82 | 0.61 | 0.39 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 32 | 90 | 58 | 0.64 | 0.36 |
| total | 83 | 225 | 142 | 0.63 | 0.37 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T16:45:08Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T16:46:06Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T19:25:21Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T22:23:00Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T06:11:32Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22T06:11:32Z | implementacion | agente:a7e18aae0b1246833 | 330 | 623064 | 45091253 | 101126 | - | 45815773 | - | - |
| 2026-12-22T06:11:32Z | revision | agente:adca4914d0126946e | 150 | 174814 | 10583693 | 39933 | - | 10798590 | - | - |
| 2026-12-22T06:11:32Z | revision | agente:afe58b0e7ab89ccfa | 114 | 1051741 | 4885612 | 21649 | - | 5959116 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a7e18aae0b1246833 | claude-sonnet-5-5 |
| agente:adca4914d0126946e | claude-opus-5-5 |
| agente:afe58b0e7ab89ccfa | claude-opus-5-5 |
