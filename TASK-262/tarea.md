---
formato: 2
id: "TASK-262"
titulo: "Diagnosticar el hueco de tokens de las tareas cerradas desde el 2026-12-19"
tipo: "fix"
sprint: 11
etiquetas: []
complejidad: null
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-262-diagnosticar-el-hueco-de-tokens-de-las"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:token"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/terminar.rs", "desviacion:crates/tc2/src/tarea/mod.rs"]}
estimacion:
  calculada: "2026-12-30T22:15:32Z"
  nivel: "carril"
  n: 21
  por_fase: {implementacion: [64, 106], rondas: [0, 0], cierre: [24, 81]}
  total: [128, 178]
  agente: null
tokens_diseno: 9161543
tokens_implementacion: 35167808
tokens_revision: 6835685
creado: "2026-12-26"
actualizado: "2026-12-31"
dependencias: []
---
## Objetivo

La TASK-213 midio 38 de 276 tareas terminadas de TaskCodeTwo con tokens null desde el 2026-12-19 (y usd_micro null en todas por falta de tarifa o modelo). Averiguar la causa y corregir el registro de coste para que el dashboard no se aplane.

## Criterios de aceptacion

- [ ] Causa documentada con evidencia y corregida, o motivo para no corregir
- [ ] Las tareas cerradas tras el arreglo registran tokens de todas sus fases (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

**Causa del hueco de tokens.** Desde el apagado de TaskCode en este repo (TASK-040b, 2026-12-19) nadie escribia el coste de los subagentes: el hook de la 0.16/0.23 que anotaba sesiones y subagentes dejo de correr y tc2 no tenia sustituto. Las tareas cerradas desde entonces quedaron con tokens a null.

**Arreglo.** `finish` lee los subagentes de la tarea en las transcripciones de Claude Code:

- `transcripcion::agentes_de_tarea` recorre los `agent-*.jsonl` de la carpeta del proyecto y se queda con los que nombran solo la tarea (`nombra_solo`) dentro de la ventana de la tarea.
- `anotar_filas` / `anotar_agentes` y `Terminar::con_agentes` suman su uso; la linea de `finish` lleva `agentes=` (cuenta, `omitido:con-tokens` si se paso `--tokens`, o el motivo de omision).
- Escaner comun de IDs `ids_citados` en `estimacion/historico.rs`, usado por `ids_del_asunto` y `nombra_solo` (acepta minusculas): un solo lector del concepto TASK-NNN.
- `primera_linea` con tope de 1 MiB para no leer transcripciones enteras.
- La skill `auto` repite la regla del ID en cada punto que lanza subagentes.

Prueba en seco con la TASK-288: 4 agentes encontrados. Commits 204963c1 y 02959e17; 25 mutantes muertos en total. `tc2 verificar --perfil rapida` en verde en las dos rondas (2944 s y 3107 s).

**Revision.**

- Ronda 1 (204963c1): rojo. IMP-1 IMPORTANTE (duplicacion del escaner de IDs entre `nombra_solo` e `ids_del_asunto`), corregido en 02959e17 y cerrado en la ronda 2. MEN-1 (sin test de `agentes=omitido:con-tokens`), MEN-2 (agente repetido), MEN-3 (senuelo xTASK-001), MEN-4 (lectura sin tope) y MEN-5 (skill auto sin la regla del ID): corregidos en 02959e17 con sus tests; el registro de hallazgos los conserva abiertos porque la respuesta de la ronda 2 solo cerro IMP-1.
- Ronda 2 (02959e17): verde. N1 MENOR, no corregido: un jsonl que empiece con una linea en blanco deja de contar, porque `primera_linea` entrega la primera linea fisica. Claude Code no escribe asi sus transcripciones; se acepta (ciclo corto).

**Seguimiento.** TASK-294: rellenar los tokens de las 58 tareas cerradas sin coste con este lector, antes de que se borren las transcripciones (hacia el 18-01).

## Autorrevision

- 4D — 204963c1: helper buscado (sumar_uso, modelo_de, ruta_de_agente y Filtro::dentro reutilizados; anotar_tokens_de_finish generalizado en anotar_filas; fila_de_coste, anadir_modelos, de_palabra), usos buscados (los dos caminos de finish por paso, metricas::coste, lanzar_como de los tests), criterios citados (causa documentada y corregida, tokens de todas las fases), 18 tests mutados
- 4D ronda 2 — 02959e17: helper buscado (escaner comun ids_citados con limite_antes; ids_del_asunto y nombra_solo lo usan), usos buscados (los dos lectores de TASK-NNN, skill auto en cada punto que lanza subagentes), criterios citados (IMP-1 y MEN-1..5), 7 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 64 | 56 | 8 | 0.15 | 1.15 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 24 | 61 | 37 | 0.61 | 0.39 |
| total | 128 | 117 | 11 | 0.09 | 1.09 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T21:27:30Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T21:39:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T22:15:32Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T23:24:19Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-31T02:42:40Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-31T02:42:40Z | diseno | agente:a172c7f46286db032 | 132 | 197876 | 8917040 | 46495 | - | 9161543 | - | - |
| 2026-12-31T02:42:40Z | implementacion | agente:a7ad6b08583953fcc | 306 | 573997 | 34499180 | 94325 | - | 35167808 | - | - |
| 2026-12-31T02:42:40Z | revision | agente:a82ec0716547cad47 | 78 | 168333 | 5132142 | 33098 | - | 5333651 | - | - |
| 2026-12-31T02:42:40Z | revision | agente:a699441f43e7d7540 | 36 | 99210 | 1390894 | 11894 | - | 1502034 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a172c7f46286db032 | claude-opus-5-5 |
| agente:a699441f43e7d7540 | claude-opus-5-5 |
| agente:a7ad6b08583953fcc | claude-opus-5-5 |
| agente:a82ec0716547cad47 | claude-opus-5-5 |
