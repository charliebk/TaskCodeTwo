---
formato: 2
id: "TASK-226"
titulo: "F9-3 parte a: registro de pasos, FORMATO_ACTUAL y planificacion de la cadena 2.x (troceo de TASK-065)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-226-f9-3-parte-a-registro-de-pasos-formato"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "diluvio:755/600"]}
estimacion:
  calculada: "2026-12-20T01:30:41Z"
  nivel: "repo"
  n: 239
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: 4832392
tokens_revision: 2192489
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: ["TASK-064c"]
---
## Objetivo

Primera parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Registro ordenado de pasos N a N+1 sobre el formato de la config, constante config::FORMATO_ACTUAL y planificacion de la cadena con --simular, sin escribir. Plan de referencia: el plan-final de TASK-065, seccion Parte a.

## Criterios de aceptacion

- [ ] Un proyecto en formato N planifica todos los pasos intermedios en orden hasta FORMATO_ACTUAL y un hueco en la tabla es error (test)
- [ ] --simular informa de los pasos sin escribir nada y da el mismo hash en dos llamadas (test)
- [ ] En la version actual dice nada que hacer y no escribe (test)
- [ ] Un formato mayor que FORMATO_ACTUAL sigue rechazandose sin tocar nada y un proyecto 0.16 sigue la ruta 0.16 a 2.0 (test de regresion)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte a de F9-3 (troceo de TASK-065): `config::FORMATO_ACTUAL` (2) y `FORMATO_PRIMERO`, `Motivo::FormatoAnterior` para que un proyecto 2.x no se tome por uno de la 0.16 cuando la constante suba; `migrar/cadena.rs` con `Paso`, `Cadena`, tabla `REAL` vacia, `ruta` y `convertir`; `actualizar --simular` planifica la cadena (acciones `paso-formato` y `config-formato`) sin escribir, con hash estable; `--plan` de un plan de cadena se rechaza con `cadena-sin-aplicar` (la aplicacion es la TASK-227). Desviaciones declaradas: campo `dueno` en `Accion` (las acciones de la cadena salen como `taskcodetwo`), variante `ErrorCadena::Mal` y `sin-cambios` directo con cadena inyectada.

Tests nuevos: C1 `ruta_encadena_en_orden`, `hueco_y_paso_mal_formado_son_error`, `tabla_real_cubre_formato_actual`, `convertir_*`; C2 `simular_cadena_sin_escribir`, `paso_fallido_y_hueco_no_dan_plan`; C3/C4 `cadena_al_dia_sin_cambios_y_formato_mayor_rechazado`, `clasificar_formatos`, `formato_de_lee_solo_el_numero`. 7 mutantes, 7 en rojo. Regresion `tests/actualizar_proyecto.rs` 46/46 sin tocarlos.

Revision por pares (opus, independiente, reproduciendo en clon): 0 CRITICO, 0 IMPORTANTE, 3 MENOR aceptados sin corregir (ciclo corto) y pasados a la TASK-227, que toca el mismo codigo:
- H1: ningun test fija el `hash=` ni el `formato=` de la accion `config-formato` (2 mutantes sobreviven).
- H2: ningun test fija la frontera entre la ruta 0.16 y la cadena (`0..cadena.actual` no se detecta).
- H3: una tabla mal formada (`ErrorCadena::Mal`) se informa como `salto-no-soportado` con un texto que no es cierto.

Verificacion rapida en verde en 99a30ea3 (2383 s).

## Autorrevision

- 4D — 99a30ea3: helper buscado, usos buscados, criterios citados, 7 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 57 | 12 | 0.21 | 0.79 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 14 | 22 | 1.50 | 2.50 |
| total | 95 | 71 | 24 | 0.34 | 1.34 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:02Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:06:54Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T01:30:41Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T02:59:37Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T03:14:02Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T03:14:02Z | implementacion | agente:ad5b60d1bfe616fdb | 76 | 165036 | 4624030 | 43250 | - | 4832392 | - | - |
| 2026-12-20T03:14:02Z | revision | agente:ab86ed48b2ab42f5f | 40 | 132315 | 2040733 | 19401 | - | 2192489 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:ab86ed48b2ab42f5f | claude-opus-5-5 |
| agente:ad5b60d1bfe616fdb | claude-sonnet-5-5 |
