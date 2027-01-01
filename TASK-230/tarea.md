---
formato: 2
id: "TASK-230"
titulo: "doctor parte c: atajo de las guias y test de revisado_en_ci (troceo de TASK-210)"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "doctor"]
complejidad: "simple"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-230-doctor-parte-c-atajo-de-las-guias-y-test"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:merge"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:merge"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:merge"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-20T11:25:11Z"
  nivel: "repo"
  n: 244
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 61]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: 1005316
tokens_revision: 992863
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: ["TASK-229"]
---
## Objetivo

Troceo de TASK-210 por decision de Carlos (2026-12-19). Parte 210c: criterios 4 y 5 de TASK-210; toca las mismas guias que la parte b, asi que va despues. Plan de referencia: el plan-final de TASK-210, seccion Troceo.

## Criterios de aceptacion

- [ ] El Atajo de docs/guia.md y docs/guia.en.md dice que en modo_revision: local /auto para tambien en el merge de la persona (MEN-3 de calidad de TASK-209e)
- [ ] Test del atajo de idempotencia de revisado_en_ci en finish: informe Ci verde ya guardado, tarea aun en-revision y plataforma Nada cierra; anularlo da rojo (MEN-1 de rust de TASK-209d)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte c del troceo de TASK-210: el "Atajo" de `docs/guia.md` y `docs/guia.en.md` dice que con `modo_revision: local` `/auto` para tambien en el merge de la persona (MEN-3 de TASK-209e), comprobado por `guias_dicen_lo_que_exige_a_la_persona`; y test nuevo `finish_en_ci_tras_merge_a_mano_con_el_informe_ya_guardado_no_conecta` del atajo de idempotencia de `revisado_en_ci` (MEN-1 de TASK-209d): informe Ci verde guardado, tarea en-revision y plataforma `Nada` cierra; anular el atajo da rojo. Sin cambios en `src/`.

Revision por pares (sonnet, independiente, reproduciendo en clon; mato el test anulando el atajo y quitando la clausula de cada guia): 0-0-1. H1 MENOR aceptado sin corregir (ciclo corto): la clausula puede leerse como que solo en local hay parada en merge, cuando `merge-pr` es parada de `/auto` en todos los modos; es cierta pero imprecisa.

Verificacion rapida en verde en f267ecf9 (2674 s). Mutantes: 2 del implementador y 3 del revisor, todos en rojo.

## Autorrevision

- 4D — f267ecf9: helper buscado, usos buscados, criterios citados, 2 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 50 | 5 | 0.11 | 0.89 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 6 | 30 | 4.65 | 5.65 |
| total | 95 | 57 | 38 | 0.67 | 1.67 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:48Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:05:45Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T11:25:11Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T12:15:39Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T12:22:01Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T12:22:01Z | implementacion | agente:afb3477a39da22dbf | 28 | 85722 | 913422 | 6144 | - | 1005316 | - | - |
| 2026-12-20T12:22:01Z | revision | agente:a8955b145a95cbd2e | 26 | 92892 | 892543 | 7402 | - | 992863 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a8955b145a95cbd2e | claude-sonnet-5-5 |
| agente:afb3477a39da22dbf | claude-sonnet-5-5 |
