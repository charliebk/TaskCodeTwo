---
formato: 2
id: "TASK-261"
titulo: "Orden de tc2 para reescribir criterios de una tarea con permiso de la persona"
tipo: "feature"
sprint: 11
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-261-orden-de-tc2-para-reescribir-criterios"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:palabra:firma"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/tarea/mod.rs", "desviacion:docs/guia.en.md", "diluvio:929/900"]}
estimacion:
  calculada: "2026-12-27T21:37:38Z"
  nivel: "carril"
  n: 18
  por_fase: {implementacion: [72, 135], rondas: [0, 0], cierre: [57, 91]}
  total: [131, 213]
  agente: null
tokens_diseno: 9702429
tokens_implementacion: 40886553
tokens_revision: 11747859
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: []
---
## Objetivo

Friccion de la TASK-213 (hallazgo 44): tc2 no tiene orden para cambiar los criterios de aceptacion de una tarea planificada y tareas/ no se edita a mano; la eleccion de vistas de Carlos solo se puede aplicar al planificar las TASK-133, 134 y 135. Tambien la ronda extra de la TASK-245 se escribio a mano (hallazgo 43).

## Criterios de aceptacion

- [ ] Una orden de tc2 reescribe los criterios de una tarea no empezada, con commit firmado y rol persona o decision anotada (test)
- [ ] Una orden de tc2 anota una ronda extra en ## Rondas extra con quien la autoriza (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Dos ordenes nuevas de la rama de estado, solo de persona (RR-04): por TTY con `exigir_persona` o con `--confirmar so`. No hay via de «decision anotada».

- `tc2 criterios TASK-NNN --criterio ...` reescribe los criterios de una tarea `planificada` o `en-diseno`, sin plan aprobado y sin ronda abierta. Una ronda abierta se rechaza con `motivo=ronda-abierta` y el arreglo `approve --pedir-cambios`. Hace un commit firmado y deja el resto del `tarea.md` byte a byte.
- `tc2 ronda-extra TASK-NNN "<motivo>"` anade `- Ronda extra autorizada por @login el fecha — motivo` en `## Rondas extra`. Funciona en tareas `en-curso` o `en-revision`, y `tope_efectivo` sube en 1.
- Con `--confirmar so`, la firma ata la version del `tarea.md` mas el texto nuevo. Si cambia durante el gesto, se rechaza con `version-cambiada`.

Regla 4D: se extrajeron estos helpers y se sustituyeron todos sus usos:
- `alta::criterios_listos`
- `tarea::lista_de_criterios`
- `Cuerpo::anadir_linea`
- las constantes `CRITERIOS`, `RONDAS_EXTRA` y `RONDA_EXTRA`
- `ciclo::en_seco_y_publicada`
- `ciclo::con_persona`
- `operacion::version_de_tarea` y `exigir_version`

`verificar_firma` paso a `tests/comun`. Hay 8 tests nuevos, todos comprobados por mutacion (13 mutaciones, 0 supervivientes). La verificacion rapida salio en verde (2998 s).

Divergencias con el plan:
- En `ronda-extra` la version ata el `tarea.md` mas el motivo, no la linea entera, porque el login se conoce tras el gesto.
- Hay textos de catalogo nuevos.
- Los criterios invalidos salen como `rechazada motivo=<causa de new>`.
- `paso_dependencias` usa `en_seco_y_publicada`.
- El `tarea.md` de esta tarea conserva la redaccion vieja del criterio 1 («o decision anotada»), porque la orden no existia al arrancar. Se decidio quitar esa via.

El criterio 2 no cierra RR-04 para las rondas extra: `tope_efectivo` cuenta cualquier linea escrita a mano. Lo cierra la TASK-281 (S1). La TASK-282 (S2) y la TASK-283 (S3) quedan como seguimientos.

Revision (1 ronda, verde): 0 CRITICO, 0 IMPORTANTE y 3 MENOR, aceptados por ciclo corto y llevados a la TASK-287:
- H1: con un `tarea.md` en CRLF y un objetivo de dos lineas, `criterios` rechaza con `caracter-de-control` porque valida tambien el objetivo ya escrito.
- H2: sobrevive el mutante de la condicion que admite `## Ronda extra` en singular cuando tambien existe `## Rondas extra`.
- H3: la seccion de criterios reescrita queda en LF en un `tarea.md` CRLF.

## Autorrevision

- 4D — 10da01a3: helpers buscados y extraidos (criterios_listos, lista_de_criterios, anadir_linea, CRITERIOS/RONDAS_EXTRA, en_seco_y_publicada, con_persona, version_de_tarea), todos sus usos sustituidos, criterios citados, 8 tests mutados (13 mutaciones, 0 supervivientes)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 72 | 96 | 24 | 0.25 | 0.75 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 57 | 45 | 12 | 0.27 | 1.27 |
| total | 131 | 141 | 10 | 0.07 | 0.93 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-26T09:54:52Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T10:06:43Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-27T21:37:38Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-27T23:39:26Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T00:34:29Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-28T00:34:29Z | diseno | agente:ad667498116a71964 | 58 | 193302 | 3843198 | 19385 | - | 4055943 | - | - |
| 2026-12-28T00:34:29Z | diseno | agente:a4e123bbab24517e4 | 76 | 159856 | 4320455 | 22518 | - | 4502905 | - | - |
| 2026-12-28T00:34:29Z | diseno | agente:a2cf355d7e71c8ff6 | 24 | 96565 | 1027562 | 19430 | - | 1143581 | - | - |
| 2026-12-28T00:34:29Z | implementacion | agente:a5cd4687be0a8fc2c | 300 | 344837 | 40440129 | 101287 | - | 40886553 | - | - |
| 2026-12-28T00:34:29Z | revision | agente:a846a4c91de067838 | 140 | 207165 | 11504162 | 36392 | - | 11747859 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a2cf355d7e71c8ff6 | claude-opus-5-5 |
| agente:a4e123bbab24517e4 | claude-opus-5-5 |
| agente:a5cd4687be0a8fc2c | claude-opus-5-5 |
| agente:a846a4c91de067838 | claude-opus-5-5 |
| agente:ad667498116a71964 | claude-opus-5-5 |
