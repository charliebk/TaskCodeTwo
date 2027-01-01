---
formato: 2
id: "TASK-290"
titulo: "Trailers del lote: claves reservadas en el sello y tests del agrupado"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "simple"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-290-trailers-del-lote-claves-reservadas-en"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T18:15:43Z"
  nivel: "carril+complejidad+tamano"
  n: 6
  por_fase: {implementacion: [55, 90], rondas: [0, 0], cierre: [9, 24]}
  total: [71, 143]
  agente: null
tokens_diseno: 1684624
tokens_implementacion: 3155529
tokens_revision: 2137985
creado: "2026-12-29"
actualizado: "2026-12-30"
dependencias: ["TASK-259"]
---
## Objetivo

Seguimiento de la TASK-259 (H1-H3 de su revision): fijo_valido rechaza claves reservadas del sello (Plan-Blob, Operacion y las de trailers) para que el punto de firma cumpla lo que promete el ADR, y tests que fijen el instante mas nuevo del lote y la deduplicacion por k en lotes_a_avisar.

## Criterios de aceptacion

- [ ] Un fijo con clave Plan-Blob u Operacion se rechaza con trailer-invalido sin commit-tree (test)
- [ ] lotes_a_avisar toma el instante del commit mas nuevo del lote (test que mata el mutante min)
- [ ] Una k repetida en un lote no cuenta dos veces (test que mata el mutante de la deduplicacion)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

- Implementado (e877df4c): `fijo_valido` rechaza como trailer fijo, sin distinguir mayusculas, `Plan-Blob` (`PLAN_BLOB`), `Operacion` (de `ANOTACION`, ahora reexportada en `estado/mod.rs`) y las claves de los trailers de blob del mismo sello; mismo rechazo `trailer-invalido` antes de `commit-tree`. Docs de `fijo_valido`, `Sello::Firmado::fijos` y nota TASK-290 en el ADR F11-1.
- Tests nuevos en `git::estado::tests_stdin`: `t290_fijo_con_clave_reservada_no_se_firma`, `t290_lotes_a_avisar_toma_el_instante_mas_nuevo`, `t290_lotes_a_avisar_no_cuenta_dos_veces_una_k_repetida`; ajustado `fijo_con_salto_de_linea_no_se_firma`.
- Mutantes del implementador: 12 de 12 muertos (T1 a-f, T2 a-c, T3 a-c). Verificacion rapida en verde (3036 s).
- Revision rev1 (code-quality-reviewer): verde, sin hallazgos; 6 mutantes del revisor muertos (dos propios: `ANOTACION` sin trim y `partition_point` con `<=`).
- Hallazgo no corregido (fuera de alcance, D5 del plan): no se rechazan claves repetidas entre los propios fijos (p. ej. dos `Lote`; `MarcaLote::leer` toma el primero). Hoy es imposible porque los fijos salen de `MarcaLote::trailers` con claves fijas.

## Autorrevision

- 4D — e877df4c: helper buscado (fijo_valido ampliado, sin segundo predicado; PLAN_BLOB y ANOTACION reutilizadas, ANOTACION reexportada), usos buscados (unica llamada en construir_commit_sellado y el test existente), criterios citados (claves reservadas, instante mas nuevo, k repetida), 12 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 55 | 50 | 5 | 0.11 | 1.11 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 9 | 10 | 1 | 0.13 | 0.87 |
| total | 71 | 60 | 11 | 0.18 | 1.18 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T17:59:50Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T18:04:36Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T18:15:43Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:18:52Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:29:15Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-30T19:29:15Z | diseno | agente:ad536c6f6310c2a56 | 40 | 108327 | 1557185 | 19072 | - | 1684624 | - | - |
| 2026-12-30T19:29:15Z | implementacion | agente:a6f939d962377228d | 66 | 120741 | 3015854 | 18868 | - | 3155529 | - | - |
| 2026-12-30T19:29:15Z | revision | agente:a5b5e63bd03e43f8d | 44 | 120717 | 1999027 | 18197 | - | 2137985 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a5b5e63bd03e43f8d | claude-opus-5-5 |
| agente:a6f939d962377228d | claude-opus-5-5 |
| agente:ad536c6f6310c2a56 | claude-opus-5-5 |
