---
formato: 2
id: "TASK-066c"
titulo: "recorrido, fases de solape, abandono/reasignacion y merge (parte c de TASK-066)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2875096
tokens_implementacion: 10526291
tokens_revision: 6873691
creado: "2026-12-12"
actualizado: "2026-12-13"
dependencias: ["TASK-066b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

Extiende `equipo.rs` con solape, abandono reasignado y `finish` con puertas sobre el doble de plataforma.

## Criterios de aceptacion
- [x] Solape: `start` de beto avisa con `ana`, la tarea y el fichero, tanto con el mismo fichero como con otro de la misma carpeta
- [x] Abandono: tras `liberar`/`reasignar` a carla (sin puertas traseras: `dias_sin_actividad` bajo o actividad fechada atras), carla sigue en la misma rama con los commits de ana y ana recibe `ajena` en `review`; incluye una tarea con `asignado_a` heredado
- [x] Merge: `tc2::terminar` de T2 con check rojo en `comun::plataforma::Doble` devuelve `rechazada` y `Apuntes` no registra merge, con T1 ya mergeada

## Resultado

Implementado (commits 9d9fcfc0 y 3dc39af1, solo tests): `equipo::recorrido_de_tres_personas` suma tres fases, con el tablero igual en los tres clones tras cada una.
- Solape: beto recibe el aviso de carpeta (`solape-modulos=X:src/x`) y despues el de fichero (`solape-ficheros=X:src/x/a.rs`, `solape-asignados=X:@ana`), cada uno con la tarea, `@ana` y la ruta, saliendo 0.
- Abandono: `dias_sin_actividad: 1` y carla reasigna en persona con el reloj 2 dias adelante (`como_persona_en`). Sigue en la rama con la cabeza de ana; la `review` de ana sale 3 `de-otra-persona asignado=carla` sin escribir. Una tarea heredada (`asignado_a: "ana@x.com"`, con actividad de hoy en su rama) se reasigna sin esperar dias. `ya-no-tuyas` solo en ana.
- Merge: T1 (y) en verde se mergea; T2 (x) con `check-rojo` sale `rechazada`, sin merge, fuera de `develop`, sin escribir y en `en-revision`.
- 4D: `tocar` y los ayudantes de `finish` (`revisar`, `rellenar_resultado`, `guardar_informe_verde`, `lanzar_como`, `pr_de`, `mergear`) pasan a `comun`; `solape.rs`, `liberar.rs` y `terminar.rs` siguen en verde sin cambiar aserciones.

Verificacion: suite completa de `tc2` en verde (57 binarios) y clippy `--all-targets -D warnings` limpio. Cuatro mutaciones de produccion en rojo (merge sin puertas, dueno sin comprobar, heredada con umbral, sin solape de carpeta); el revisor repitio otras cuatro, tambien en rojo.

Revision (ronda 1, aprobada con correcciones), MENOR aceptados:
- MEN-1: el criterio dice «`liberar`/`reasignar`» y «`ajena`». El recorrido usa `reasignar` (`liberar` lo cubre `tests/liberar.rs`) y «ajena» es `motivo=de-otra-persona`, como decide el plan.
- MEN-2: `comun::terminar::catalogo` se solapa con los catalogos previos de `tests/auto.rs`, `lote.rs` y `revision.rs`. Ya existian antes de la tarea: queda para una limpieza 4D, junto con `revision.rs::review_como` (gemelo declarado en el plan).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T22:41:12Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T01:43:00Z | approve | automatico | persona | 0.22.0 |
| 2026-12-13T01:43:01Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T03:05:14Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T03:39:05Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T01:42:55Z | diseno | agente:a68d3c9d689dcc57e | 60 | 290328 | 2559242 | 25466 | 46 | 2875096 | - | - |
| 2026-12-13T03:05:14Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 92 | 179395 | 10316884 | 29920 | 11 | 10526291 | - | - |
| 2026-12-13T03:17:04Z | revision | agente:a0cbe1dee92ec1f2f | 118 | 138799 | 6716763 | 18011 | 6 | 6873691 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 3dc39af1
- 4D — 3dc39af1: helper buscado (`tocar` de `solape.rs` y los de `finish` de `terminar.rs` movidos a `comun`; `como_persona` extendido con `como_persona_en`), usos buscados (`liberar.rs::trabajar`, `revision.rs::review_como` y `envejecer` nombrados y no migrados), criterios citados (solape, abandono, merge), 4 tests mutados (merge sin puertas, sin dueno, heredada con umbral, sin solape de carpeta)

## Duracion

- Estimada: 70 min
- Real (de la rama abierta al cierre con merge, sin pausas): 116 min
- Paso de la hora: 116 min reales frente a 70 estimados
- Cierre (finish): 1308 s, de 2026-12-13T03:17:17Z a 2026-12-13T03:39:05Z
