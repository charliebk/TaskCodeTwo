---
formato: 2
id: "TASK-251"
titulo: "grafo comparte el detector de ciclos (parte a de TASK-250)"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "simple"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-251-grafo-comparte-el-detector-de-ciclos"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M04", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T01:23:10Z"
  nivel: "carril"
  n: 11
  por_fase: {implementacion: [74, 135], rondas: [0, 0], cierre: [60, 91]}
  total: [169, 225]
  agente: null
tokens_diseno: null
tokens_implementacion: 1782245
tokens_revision: 438889
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: []
---
## Objetivo

Mover el detector de ciclos privado de importar/fichero.rs a grafo.rs, con una forma que devuelva solo el ciclo que pasa por una tarea dada, para que la orden tc2 dependencias (TASK-250b) lo reutilice sin duplicarlo.

## Criterios de aceptacion

- [ ] grafo.rs expone el detector de ciclos (todo el grafo y con raiz en una tarea) e importar lo usa; el detector privado de importar/fichero.rs desaparece
- [ ] Los tests de import con ciclos siguen en verde sin cambiar sus expectativas, y hay tests del detector con raiz: ciclo que pasa por la raiz, ciclo ajeno que no cuenta y autodependencia

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte a de la TASK-250: el detector de ciclos pasa de `importar/fichero.rs` a `grafo.rs` (`pub(crate) ciclo`, cuerpo identico) y se anade `grafo::ciclo_por(aristas, raiz)`, que devuelve solo un ciclo que pasa por la raiz (autodependencia incluida; un ciclo ajeno no cuenta). `importar` usa el de `grafo`; el privado desaparece. `ciclo_por` lleva un `expect(dead_code)` temporal que la TASK-252 quita al usarla.

- Commit 8a85db12. 3 tests nuevos de `ciclo_por`, mutados; los asserts de ciclo del test de import se movieron a `grafo::tests::ciclo_cerrado_o_ninguno`. Verificacion rapida verde (2651 s).

### Revision (ronda 1, sonnet): verde, 0-0-1
- M1 MENOR (aceptado): la guarda `if raiz >= aristas.len()` de `ciclo_por` es redundante (`aristas.get(raiz)` ya da `None`), por eso su mutante sobrevive; faltan tests de aristas a indices inexistentes, diamantes y varios ciclos (el revisor los comprobo a mano: correcto).

## Autorrevision

- 4D — 8a85db12: helper buscado (ciclo privado de importar movido a grafo, ciclo_por nuevo), usos buscados (ciclo( solo en importar/fichero.rs), criterios citados C1 y C2, 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 74 | 53 | 21 | 0.39 | 1.39 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 60 | 6 | 54 | 9.47 | 10.47 |
| total | 169 | 59 | 110 | 1.86 | 2.86 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T01:22:14Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T01:22:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T01:23:10Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T02:16:26Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T02:22:10Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T02:22:10Z | implementacion | agente:a70c10e935e1862ab | 44 | 93805 | 1674826 | 13570 | - | 1782245 | - | - |
| 2026-12-23T02:22:10Z | revision | agente:a4deffc484a2c7fcc | 12 | 78262 | 355481 | 5134 | - | 438889 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a4deffc484a2c7fcc | claude-sonnet-5-5 |
| agente:a70c10e935e1862ab | claude-sonnet-5-5 |
