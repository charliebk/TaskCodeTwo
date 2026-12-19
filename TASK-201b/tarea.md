---
formato: 2
id: "TASK-201b"
titulo: "medida real sobre la copia de Topoplanet (parte b de TASK-201)"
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
tokens_diseno: 991865
tokens_implementacion: 11458115
tokens_revision: 1773429
creado: "2026-12-16"
actualizado: "2026-12-16"
dependencias: ["TASK-201a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-201 (tc2 actualizar: medida real sobre una copia de Topoplanet (parte d de TASK-064c)), partes TASK-201a, TASK-201b en la rama feature/task-201-tc2-actualizar-medida-real-sobre-una-cop.

Migrar una copia de Topoplanet con un remoto bare local, sin GitHub ni gasto, con el binario de la parte a: anotar la linea del criterio, el tiempo del split, el tiempo total de `--plan` y los procesos git del criterio, probar `--deshacer` sobre la copia y dejar el Topoplanet real intacto.

## Criterios de aceptacion
- [x] `--simular` y `--plan <hash>` sobre `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-201\copia` con el bare local: la linea da `tareas=1193/1193 formato2=1193/1193 diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N` (o las tareas con `--follow` ya roto en `develop`, nombradas); en rojo, la linea tal cual como hallazgo
- [x] En `## Resultado`: tiempo del split (traza o cronometro), tiempo total de `--plan`, commits de `develop` y procesos `git` del criterio con la formula y el recuento
- [x] La foto del Topoplanet real (status, refs, worktrees, stash) es igual antes y despues; la carpeta `task-201` se borra tras comprobarlo

## Resultado

**Medida real sobre una copia de Topoplanet** (sin GitHub, sin gasto; remoto bare local). ADR en 86daa918.

- `develop` de Topoplanet: **906 commits** (`git -C copia rev-list --count develop`, punta `52416d24`). Tope del split fijado en cifra antes de lanzar: min(2 x 906 x 0,5 s, 45 min) = 906 s; tope de `--plan` fijado como regla (split + 30 min), que con el split medido da 2399,2 s. Ninguno se supero.
- `--simular` (0, 3,3 s): `actualizar ok simulado=si tareas=1193 descartadas=0 claves-retiradas=2386 precondiciones=0 nombran=26 sin-clasificar=25 plan=9f3f592f29b99337840171001769880e42a8ab4ac2e66455a7cb025c563bc74a`
- `--plan <hash>` (7): `actualizar esperando motivo=pr plan=9f3f592f29b99337840171001769880e42a8ab4ac2e66455a7cb025c563bc74a rama=actualizar/formato-2 base=develop tareas=1193/1193 formato2=1193/1193 diferencias=0 roadmap=iguales merge-base=ninguna historia=1193/1193 follow=1193/1193`. Ninguna tarea con `--follow` roto. Bare: `actualizar/formato-2` = `541b556d`, `taskcodetwo/tareas` = `28d7bb9b`; marcador `completa: true`.
- **Tiempos** (`GIT_TRACE2_EVENT`): split **599,2 s** (`t_abs` del `exit` de la raiz `git subtree split -P tareas 52416d24`); total de `--plan` **2095,6 s** (cronometro): antes del split 4,2 s, split 599,2, montaje 25,6, **criterio 1455,5** (tramo dominante, 2,4 x el split), dos push 11,1.
- **Procesos git del criterio** (N = 1193): 1 `merge-base` + 2 `log --name-only` + 2386 `log --follow` = **2389 = 2N+3 exacta**, mas 5 lecturas (`criterio.rs:255`, `:270`, `:282`): 2394. En todo `--plan`, 2455 raices.
- **`--deshacer`**: merge simulado del PR **autorizado por Carlos pese al guardian de merges** (pregunta directa, 2026-12-16), solo en un clon desechable del bare: `merge --no-ff origin/actualizar/formato-2` en `develop` (`4bca62b8`, padres `52416d24` y `541b556d`), push al bare y `git fetch` en la copia. `tc2 actualizar --deshacer` (7, 8,4 s): `actualizar esperando motivo=pr rama=actualizar/deshacer base=develop`. En el bare: `actualizar/deshacer` = `5b4fc575` (padre el merge, `Deshace: 4bca62b8...`, arbol igual al de `52416d24`); `taskcodetwo/tareas` por fast-forward a `bcc7b71c` (`Congelada-por: 5b4fc575...`, arbol igual); nada borrado ni forzado. La copia vuelve a `develop` con un solo worktree.
- **Topoplanet real intacto**: fotos (`status --porcelain=v2 --branch`, `for-each-ref`, `worktree list`, `stash list`, con `GIT_OPTIONAL_LOCKS=0`) antes, tras `--plan` y tras `--deshacer`: `diff` vacio. Carpeta `task-201` (bare, copia, clon, target, traza de 1,67 GB) borrada tras comprobar que no quedaba nada sin subir.
- **ADR F1-12** (86daa918: 62 lineas anadidas; 2 ampliadas, la fila RR-13 y la de «no se ha ejecutado», conservan su texto y solo le anaden la nota): nota de TASK-201b en el punto 4 con los seis MENORES de la 201a (cita de `ref-ocupada` corregida a `aplicar.rs:303-305`), la medida y `--deshacer`; puntero tras el bloque de la PoC M2 («codigo 6» es hoy 3); alcance de la nota del punto 9; fila RR-13 con «`--deshacer` ejecutado sobre una copia de Topoplanet»; «Preguntas abiertas -> Rendimiento» con el criterio dominante; «no verificado» actualizado.

Comandos:
```bash
git clone --bare --no-hardlinks <Topoplanet> remoto.git && git clone remoto.git copia
git -C copia rev-list --count develop
CARGO_TARGET_DIR=<task-201>/target cargo build --release -p tc2 --locked   # 3 min 49 s
cd copia
GIT_TRACE2_EVENT=<task-201>/traza-simular.json tc2 actualizar --simular --config <task-201>/config-2.yml
GIT_TRACE2_EVENT=<task-201>/traza-plan.json   tc2 actualizar --plan <hash> --config <task-201>/config-2.yml
# clon2: merge --no-ff origin/actualizar/formato-2 en develop, push; copia: git fetch
GIT_TRACE2_EVENT=<task-201>/traza-deshacer.json tc2 actualizar --deshacer
diff foto-antes.txt foto-final.txt
```

**Desviaciones y avisos**: ruta `task-201` en lugar de `task-064c` y `tareas=N/M` en lugar de «N de N» (decididas en el plan); sin `--inventario`. El hook de rtk rompe comandos Bash que empiezan por asignacion (se usaron guiones). La traza de `--plan` ocupa ~1,7 GB por los hijos de `git subtree`. Aviso para TASK-069: el criterio, no el split, es el tramo lento (2386 `log --follow`); en repos con mas tareas conviene medirlo antes de ofrecer `--plan` como algo de minutos.

**Revision ronda 1** (code-quality-reviewer, `aprobada`): reproducidos `--simular` (mismo plan, 1193 tareas), los 906 commits y el estado del Topoplanet real; citas del ADR contrastadas y aritmetica comprobada. Corregidos en este Resultado MEN-1 (el tope de `--plan` se fijo como regla) y MEN-2 (el ADR amplia 2 lineas sin quitar texto). Aceptados MEN-3 (`deshacer.rs:98-106` llega a `:107`) y MEN-4 (sin cita de los `log --follow`, `criterio.rs:306-307`). No reproducidos por diseno: tiempos, traza y `--deshacer`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T15:14:25Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T15:19:17Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T15:19:19Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T16:09:42Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T16:15:58Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T15:18:58Z | diseno | agente:afee5e6c6fc34161d | 38 | 77451 | 897854 | 16522 | 29 | 991865 | - | - |
| 2026-12-16T16:09:42Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 24 | 12852 | 2087329 | 6541 | 0 | 2106746 | - | - |
| 2026-12-16T16:09:42Z | implementacion | agente:a295c7e756613bdc1 | 150 | 337115 | 8974419 | 39685 | 20 | 9351369 | - | - |
| 2026-12-16T16:15:36Z | revision | agente:a28af28701cf10c72 | 36 | 114249 | 1645604 | 13540 | 18 | 1773429 | 1 | - |

## Autorrevision

- code-quality-reviewer — 86daa918
- 4D — 86daa918: helper buscado (sin codigo; `GIT_TRACE2_EVENT` de git en lugar de un contador en el puerto), usos buscados (cada `fichero:linea` de la nota comprobado en el codigo actual), criterios citados (C1 a C3), 0 tests mutados (tarea de medida, sin codigo)

## Verificacion de documentacion

- 2026-12-16T16:15:48Z: la tarea solo cambia documentacion (9 fichero(s) dentro de rutas_documentacion de "develop"); no se ejecuta `cargo xtask verificar --perfil rapida`, sin comprobacion de documentacion declarada

## Duracion

- Estimada: 100 min
- Real (de la rama abierta al cierre con merge, sin pausas): 57 min
- Cierre (finish): 10 s, de 2026-12-16T16:15:48Z a 2026-12-16T16:15:58Z
