---
formato: 2
id: "TASK-201a"
titulo: "claves del criterio en verde y notas del ADR F1-12 (parte a de TASK-201)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-201-tc2-actualizar-medida-real-sobre-una-cop"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1695289
tokens_implementacion: 4512019
tokens_revision: 4192421
creado: "2026-12-15"
actualizado: "2026-12-16"
dependencias: ["TASK-200b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-201 (tc2 actualizar: medida real sobre una copia de Topoplanet (parte d de TASK-064c)), partes TASK-201a, TASK-201b en la rama feature/task-201-tc2-actualizar-medida-real-sobre-una-cop.

`aplicar::criterio` devuelve el `Criterio` y `migracion_pr` anade sus claves a la linea `esperando motivo=pr` del verde (sin cambiar reintento ni `--deshacer`); el ADR F1-12 recoge en el punto 4 la salida real de `--plan` y `--deshacer` tras TASK-064c, 199 y 200, y en el punto 9 marca ToolsaWeb como sustituido por Topoplanet.

Objetivo de la tarea entera:

> Migrar una copia de Topoplanet (1193 tareas 0.16) con un remoto bare local, sin GitHub y sin gasto, y anotar las cifras del criterio y los tiempos. rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion

- [x] Con el criterio en verde, `tc2 actualizar --plan <hash>` sale `esperando motivo=pr` (7) con `tareas= formato2= diferencias= roadmap= merge-base= historia= follow=` detras de `base=`; la linea de reintento (`Previo::Terminada`) y la de `--deshacer` no cambian
- [x] Nota en `docs/adr/F1-12-actualizacion-entre-versiones.md`, punto 4 («Nota de TASK-064c, TASK-199 y TASK-200»): criterio en rojo = `rechazada motivo=criterio vuelta-atras=hecha` (3) y no el codigo 6; en verde, `completa: true` antes del primer push, las dos ramas publicadas (estado primero), `esperando motivo=pr` (7) con plan, rama, base, claves del criterio y ordenes `gh`/`glab`; reintento por `--plan` (`reintento=si`); desaparece `sin-aplicar`; `--deshacer` (exige `completa`, revert con `merge-tree`/`commit-tree` en `actualizar/deshacer` con `Deshace:`, congela con `Congelada-por:` por fast-forward, publica sin borrar ni forzar, `esperando motivo=pr rama=actualizar/deshacer` (7), rechazos `sin-migracion`, `sin-merge`, `conflicto`, `deshacer-existente`, `estado-diverge`); sustituye a las notas de TASK-187c/187d sobre el ensayo y al «Codigo 6»; cada afirmacion con su `fichero:linea`
- [x] Punto 9, parrafo de ToolsaWeb marcado como sustituido por Topoplanet (piloto unico, adenda de TASK-171), sin borrar el texto original

## Resultado

**Implementado** (46575fbf, 94d37f5c, 7c57935c):
- `aplicar::criterio` devuelve `Result<Criterio, Informe>` (evalua, exige, devuelve); `cierre` lo pasa a `migracion_pr(m, Some(&c))`, que anade las claves con `Criterio::claves` (el mismo formateador que en rojo). Desviacion del plan: `migracion_pr` recibe `Option<&Criterio>` porque `reintentar` tambien la llama sin criterio (`None`: su linea no cambia). `pr_pendiente` y `--deshacer` no cambian.
- Linea de verde: `actualizar esperando motivo=pr plan=<h> rama=actualizar/formato-2 base=develop tareas=2/2 formato2=2/2 diferencias=0 roadmap=iguales merge-base=ninguna historia=2/2 follow=2/2` (7). Constante `CLAVES_VERDE` en `tests/actualizar_proyecto.rs`, usada por todos los verdes (tambien `deshacer_montado` y las reanudadas, con `reanudada=si` detras); las dos de reintento conservan `... base=develop reintento=si` sin claves.
- ADR F1-12: punto 4, nota de TASK-064c, TASK-199 y TASK-200 con la salida real de `--plan` y `--deshacer` (cada afirmacion con `fichero:linea`), que sustituye a las notas de 187c/187d sobre el ensayo y al «Codigo 6»; punto 9, nota que marca ToolsaWeb como sustituido por Topoplanet (adenda de TASK-171), sin borrar el original.
- La ayuda y `docs/referencia(.en).md` no describen las claves de la linea: sin cambios.
- Mutaciones: `migracion_pr` sin `c.claves` -> rojo en 11 tests de `actualizar_proyecto` (`verde_publica_las_dos_ramas_y_pide_pr`, reanudadas, `deshacer_*`); evaluar el criterio en `reintentar` -> rojo en `completa_antes_del_primer_push` y `ref_remota_ocupada_no_es_divergencia`.
- Verificacion: fmt y clippy `-D warnings` rc=0; `--lib migrar` 46, `--test actualizar_proyecto` 35, `--test referencia` 7.

**Revision ronda 1**: rust-wasm-reviewer y code-quality-reviewer `aprobada`, sin CRITICO ni IMPORTANTE; todas las citas del ADR contrastadas y ciertas. MENORES aceptados (ciclo corto): doc de `cierre` mal ajustado; `Option<&Criterio>` como preferencia de diseno; un primer push fallido no muestra nunca las claves del criterio (limite conocido, coherente con TASK-199); omisiones de la nota del punto 4 (no-fast-forward de la rama de estado en `--plan` con `ESTADO_PUBLICADO_DISTINTO`, `ref-ocupada`, nota de TASK-187e, textos sin «borra», congelada de dos padres, `--deshacer` exige la SHA de estado), alcance de la nota del punto 9 y «codigo 6» de la PoC M2 y l.813-814 sin puntero: los recoge TASK-201b al actualizar la fila RR-13 tras la medida.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T14:20:33Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T14:27:03Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T14:27:04Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T14:37:29Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T15:14:12Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T14:26:19Z | diseno | agente:a937bc76ce53e6524 | 56 | 84055 | 1588757 | 22421 | 38 | 1695289 | - | - |
| 2026-12-16T14:37:29Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 12 | 10645 | 915657 | 4152 | 0 | 930466 | - | - |
| 2026-12-16T14:37:29Z | implementacion | agente:a426262a332591625 | 70 | 131339 | 3427665 | 22479 | 21 | 3581553 | - | - |
| 2026-12-16T14:47:53Z | revision | agente:acee6205c7500785f | 46 | 99603 | 1973770 | 13778 | 4 | 2087197 | 1 | rust-wasm-reviewer |
| 2026-12-16T14:47:53Z | revision | agente:ac2c41b869969733d | 42 | 122649 | 1966584 | 15949 | 1 | 2105224 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 7c57935c
- code-quality-reviewer — 7c57935c
- 4D — 7c57935c: helper buscado (`Criterio::claves` reutilizado, sin formateador nuevo), usos buscados (llamadores de `migracion_pr`: `cierre` y `reintentar`; verdes del test con `CLAVES_VERDE`), criterios citados (C1 a C3 del troceo), 2 tests mutados (2 mutaciones)

## Duracion

- Estimada: 50 min
- Real (de la rama abierta al cierre con merge, sin pausas): 47 min
- Cierre (finish): 1573 s, de 2026-12-16T14:47:59Z a 2026-12-16T15:14:12Z
