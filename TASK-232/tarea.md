---
formato: 2
id: "TASK-232"
titulo: "fricciones parte b: rondas locales y linea 4D de la autorrevision (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-232-fricciones-parte-b-rondas-locales-y"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M03", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/hallazgos.rs", "desviacion:crates/tc2/src/i18n/catalogo/revision.rs", "desviacion:crates/tc2/src/lib.rs", "diluvio:786/750"]}
estimacion:
  calculada: "2026-12-20T17:13:27Z"
  nivel: "carril"
  n: 5
  por_fase: {implementacion: [65, 89], rondas: [0, 0], cierre: [63, 81]}
  total: [141, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: 31771838
tokens_revision: 9691306
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte b: fricciones 13 y 15.

## Criterios de aceptacion

- [ ] tc2 autorrevision acepta una linea 4D con detalle y, si la rechaza, dice que formato espera (test)
- [ ] En modo local, la segunda revision guarda ronda=2 y los abiertos de la ronda anterior se pasan al revisor sin CI (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado (parte b de la antigua TASK-225, fricciones 13 y 15):
- Linea 4D: `leer_linea_4d` devuelve `Result<_, Parte4d>`. N vale tras `(`. El diagnostico `LINEA_4D_INVALIDA` dice la parte que falla y trae un ejemplo. El motivo sigue siendo `linea-4d-invalida`.
- Ronda local sin CI: `tc2 hallazgos ronda --tarea TASK-NNN --local` saca la ronda anterior de los `InformeTarea` guardados (`informes_de_la_tarea` compartida con `informes_de_ultima_ronda`, `anterior_local` desempatada por ascendencia). Sin `--rutas`, los ficheros cambiados salen de `desde_incremental` y `git::ficheros_entre`; si git falla, se rechaza con `diff-no-leido`.
- `review --informe` rechaza `ronda-repetida` frente a informes de otros commits, salvo la ronda ligera.
- Vineta `delegar=local` de la skill auto. Referencia es/en regenerada.
- R2-M1 heredado de la TASK-231: `quitar_hermano_json` solo actua si `avisos_persona` es la ultima clave.

Verificacion rapida en verde: 2902 s (6228fe69) y 2726 s (38804a43).

Revision (rust-wasm-reviewer, opus):
- R1 (6228fe69): 0-2-2.
  - H1: desempate de informes de la misma ronda por orden de ruta. Corregido por ascendencia, con fallo en cerrado.
  - H2: ningun test sobre los ficheros cambiados. Corregido con un test con git real.
  - H3 y H4: tests debiles. Corregidos.
- R2 (38804a43): verde, con 2 MENOR aceptados (ciclo corto) y apuntados para seguimiento:
  - H5: ningun test ejecuta el cierre real de `es_ancestro` (orden.rs:721).
  - H6: el respaldo sin ascendencia elige por numero de abiertos, no por gravedad (ronda.rs:266). Solo se da con informes empatados y una ascendencia que git no puede decidir.

Desviaciones aceptadas por la revision: parte solo en el diagnostico, `anterior_local`, `ficheros_entre` de dos puntos, `ronda-repetida` solo contra otros commits y el helper `comun::veredicto_local_con`.

## Autorrevision

- 4D — 6228fe69: helper buscado (leer_linea_4d ampliada en su sitio, informes_de_la_tarea extraida de informes_de_ultima_ronda, ronda::decidir reutilizada), usos buscados (linea_4d, autorrevision_4d, informes_de_ultima_ronda, quitar_hermano_json), criterios citados (1, 2, R2-M1 de la 231), 6 tests mutados
- 4D ronda 2 — 38804a43: helper buscado (git::es_ancestro reutilizado como oraculo de anterior_local, sin segundo desempate), usos buscados (llamadas a anterior_local en orden.rs y revision/mod.rs), criterios citados (H1, H2, H3, H4), 5 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 65 | 106 | 41 | 0.38 | 0.62 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 63 | 73 | 10 | 0.13 | 0.87 |
| total | 141 | 178 | 37 | 0.21 | 0.79 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:09Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:29Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T17:13:27Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T19:10:39Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T20:33:04Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T20:33:04Z | implementacion | agente:ab189bc04f49b5b63 | 308 | 1123346 | 30551321 | 96863 | - | 31771838 | - | - |
| 2026-12-20T20:33:04Z | revision | agente:ad148b23e8e28dfff | 130 | 362221 | 9283484 | 45471 | - | 9691306 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:ab189bc04f49b5b63 | claude-sonnet-5-5 |
| agente:ad148b23e8e28dfff | claude-opus-5-5 |
