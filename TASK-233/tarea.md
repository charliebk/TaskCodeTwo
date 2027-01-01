---
formato: 2
id: "TASK-233"
titulo: "fricciones parte c: tokens por fase y tipo chore (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-233-fricciones-parte-c-tokens-por-fase-y"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/metricas.rs"]}
estimacion:
  calculada: "2026-12-20T20:33:47Z"
  nivel: "carril"
  n: 6
  por_fase: {implementacion: [77, 106], rondas: [0, 0], cierre: [68, 81]}
  total: [141, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: 12532367
tokens_revision: 5652009
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte c: fricciones 6 y 16.

## Criterios de aceptacion

- [ ] finish registra los tokens por fase cuando los recibe y el resumen F8-7 los muestra (test)
- [ ] tc2 new acepta --tipo chore con su carril (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado (parte c de la antigua TASK-225, fricciones 16 y 6):
- `finish --tokens diseno=N,implementacion=N,revision=N` registra los tokens de los subagentes por fase en el mismo commit del cierre (`Terminar::con_tokens`, `anotar_tokens_de_finish` todo o nada, `fila_de_coste` extraida de `aplicar_a`). Una forma mala da `uso motivo=tokens-invalidos` sin escribir; fuera de rango da `tokens=omitido:fuera-de-rango`; sobre una tarea terminada, `omitido:ya-terminada`.
- El resumen F8-7 muestra los tokens por fase (`tokens_por_fase`), en texto y en JSON.
- Tipo `chore` en `TIPOS`, con carril `fix` y rama `chore/task-NNN-...`.
- `USO_FINISH`, referencia es/en y vineta de cierre de la skill auto.

Desviacion de alcance: los regex de `chore` en .github/workflows y docs/ci/carril.md, con su test de lint, salieron de la tarea (236e65de). Tocar .github subia el carril a riesgo-alto y `auto` paraba con `vuelve-a-plan`, sin poder replanificar una tarea en curso (friccion 22). Van en la TASK-238.

Verificacion rapida en verde: 2729 s (cdbbb66e) y 2851 s (236e65de).

Revision (rust-wasm-reviewer, opus), R1 sobre 236e65de: verde, 0-0-4. Los cuatro MENOR se aceptan (ciclo corto):
- H1: comentario sobre el orden de las fases.
- H2: falta un test de un `finish` repetido sin `--tokens` que no lleve `tokens=`.
- H3: falta un test de que `--tokens` rechace `verificacion` y `operaciones_git`.
- H4: falta un test de la frontera exacta de `ENTERO_SEGURO`.

Observaciones sin hallazgo: `diseno=0` escribe una fila con total 0, y la linea por fase incluye `operaciones_git` (bytes).

## Autorrevision

- 4D — cdbbb66e: helper buscado (fila_de_coste extraida de aplicar_a, tokens_de y ENTERO_SEGURO reutilizados, tokens_json), usos buscados (TIPOS, Carril::declarado, terminar_en, tests que comparan la salida de finish), criterios citados (1, 2), 9 tests mutados
- 4D — 236e65de: helper buscado (fila_de_coste extraida de aplicar_a, tokens_de y ENTERO_SEGURO, tokens_json), usos buscados (TIPOS, Carril::declarado, terminar_en, tests de la salida de finish), criterios citados (1, 2 sin la CI que pasa a TASK-238), 8 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 77 | 107 | 30 | 0.28 | 0.72 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 68 | 20 | 48 | 2.34 | 3.34 |
| total | 141 | 127 | 14 | 0.11 | 1.11 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:15Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:38Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T20:33:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T23:12:08Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T23:32:31Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T23:32:31Z | implementacion | agente:a62ce76d2a1658b2e | 164 | 408503 | 12074617 | 49083 | - | 12532367 | - | - |
| 2026-12-20T23:32:31Z | revision | agente:a74eb776d4fb130c1 | 86 | 170570 | 5451459 | 29894 | - | 5652009 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a62ce76d2a1658b2e | claude-sonnet-5-5 |
| agente:a74eb776d4fb130c1 | claude-opus-5-5 |
