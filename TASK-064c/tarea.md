---
formato: 2
id: "TASK-064c"
titulo: "tc2 actualizar: criterio de salida y vuelta atras en rojo (parte c de TASK-064)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-064-f9-2-taskctl-actualizar"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2595687
tokens_implementacion: 12221423
tokens_revision: 7571302
creado: "2026-12-10"
actualizado: "2026-12-16"
dependencias: ["TASK-187e"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-064 (F9-2 taskctl actualizar), partes TASK-064a, TASK-064b, TASK-064c en la rama feature/task-064-f9-2-taskctl-actualizar.

Troceo (decision de Carlos, 2026-12-15): esta tarea se queda con la parte a del plan, el criterio de salida y la vuelta atras en rojo. El push en verde pasa a TASK-199, `--deshacer` a TASK-200 y la medida real a TASK-201 (sobre una copia de Topoplanet, porque ToolsaWeb se descarto como piloto), porque taskctl no trocea una parte.

`migrar/criterio.rs` evalua el criterio sobre la base y la rama de estado ya fijadas; en rojo, `--plan` deshace todo con la `vuelta_atras` existente y sale `rechazada motivo=criterio vuelta-atras=hecha` (3); en verde, de momento, sigue el ensayo.

## Criterios de aceptacion
- [x] `crates/tc2/src/migrar/criterio.rs` con `evaluar(...)`: instantanea (id, titulo, estado, dependencias, sprint y etiquetas) de la base y de la rama de estado, `formato: 2` en cada `tarea.md`, ROADMAP por estructura (las descartadas no cuentan), `merge-base` vacio, commits por ruta y `--follow` al menos como en la base. Tests de unidad en el mismo fichero.
- [x] La lectura de las carpetas 0.16 sale de `movimientos` (`migrar.rs`) a una funcion compartida `tareas_016(vista)`: no queda un segundo analizador de rutas `tareas/NN-estado/ID/tarea.md`.
- [x] Con el criterio en rojo (en el test, una dependencia borrada en la rama de estado), `tc2 actualizar --plan <hash>` sale `rechazada motivo=criterio vuelta-atras=hecha` (codigo 3) con las claves del criterio, y refs y `status` quedan como antes. Test en `crates/tc2/tests/actualizar_proyecto.rs`.
- [x] Commits por ruta con un `git log --name-only` por lado (2 procesos); `--follow` uno por tarea, como en la PoC.

## Criterios de aceptacion
- [ ] La instantanea (id, titulo, estado, dependencias, sprint y etiquetas) es igual desde la base y desde la rama de estado, y el ROADMAP casa por estructura. Ademas: - `merge-base` vacio; - al menos tantos commits por ruta como en develop; - `--follow` igual o mayor. Si no, sale con 6 y vuelve atras.
- [ ] Con el criterio en verde: push de las dos ramas y `pendiente motivo=pr`, con la orden para abrir el PR.
- [ ] `tc2 actualizar --deshacer` revierte el commit de develop por PR y deja un commit de congelacion en la rama de estado, sin forzar ni borrar (F1-5).
- [ ] La copia de ToolsaWeb migrada conserva las N tareas de su plan, con las mismas dependencias y el roadmap igual. El tiempo del split y la cifra real se anotan en `## Resultado`.

## Resultado

Implementado por un subagente en la rama de la tarea (14101566, 0d90d9de, 88fec0eb), revisado por quien orquesta. Valen los criterios de la primera seccion (parte a); la segunda es la de TASK-064 y la cubren TASK-199, 200 y 201.

- **C2, un solo analizador 0.16**: `migrar::ruta_016` y `tareas_016(vista)` (`migrar.rs`); `movimientos` los usa. Ademas `metricas/fuente.rs` (`mapear`) tenia su propio analizador y su copia de las carpetas (`CARPETAS_016`): ahora usa `ruta_016` y la copia desaparece (Regla 4D; su test `fuente_016_mapea_rutas` sigue en verde).
- **C1, `migrar/criterio.rs`** (port de `criterio()` de la PoC de TASK-013): instantanea `{id -> titulo, estado, dependencias, sprint, etiquetas}` de la base y de la rama de estado; `formato: 2`; ROADMAP por estructura con `tabla_md` (columnas Tarea, Depende de, Estado; dependencias ordenadas; terminada si/no; sin descartadas); `merge-base` vacio; historia por ruta y `--follow`. Claves: `tareas=N/M formato2=N/M diferencias= roadmap= merge-base= historia=N/M follow=N/M`.
- **C3, rojo con vuelta atras**: `aplicar::ensayo` evalua el criterio tras `cambiar_y_montar` (tambien al reanudar); en rojo, la `vuelta_atras` existente y `rechazada motivo=criterio ... vuelta-atras=hecha` (codigo 3) con el diagnostico `CRITERIO_ROJO` (es/en); en verde, el ensayo de hoy. Sin rama de estado en el marcador: `error motivo=sin-rama-de-estado` (nunca un verde sin evaluar). Test `criterio_rojo_vuelve_atras` (`tests/actualizar_proyecto.rs`): dependencia borrada en la rama de estado, codigo 3, refs, `status` y HEAD como antes, sin cache ni marcador.
- **C4, procesos**: un `git log --name-only` por lado (2) y un `--follow` por tarea y lado (2N).
- Tests de unidad: `instantanea_detecta_una_dependencia_borrada`, `roadmap_por_estructura_sin_descartadas`, `evaluar_en_un_repo_real` (verde completo sobre `repo_016` y rojo por `merge-base`).

**Mutaciones** (6, todas en rojo): `diferencias` solo titulo y estado; descartadas contadas; ROADMAP sin normalizar dependencias; `merge-base` no vacio aceptado; sin `vuelta_atras` en rojo; sin llamada al criterio en `ensayo`.

**Evidencia**: clippy `-D warnings` rc=0; `cargo xtask verificar --perfil rapida` en verde (lib 755 ok; `actualizar_proyecto` 26 ok).

**Revision** (ronda 1, rust-wasm-reviewer, `aprobada-con-correcciones`):
- IMP-1: `historia`, `follow` y `formato2` no tenian test que los pusiera en rojo (cuatro mutaciones sobrevivian). Corregido en 5927ea66 con `historia_y_follow_cortos_en_rojo` y `tarea_en_formato_1_en_rojo` (helpers `migrado` y `con_fichero`, que tambien usa `evaluar_en_un_repo_real`); las cuatro mutaciones en rojo; `--lib migrar` 40 ok, `--test actualizar_proyecto` 26 ok, clippy rc=0.
- MEN-1 aceptado: **el ADR F1-12 punto 4 dice codigo 6; vale `rechazada motivo=criterio` (3)**, decision de Carlos. La nota del ADR es de TASK-201.
- MEN-2 aceptado: `roadmap()` lee por cabecera y bloque contiguo; comprobado con el ROADMAP real de este repo (238/238 sin diferencias).
- **Aviso para TASK-201**: el revisor lanzo `--plan` sobre un clon de este repo (3327 commits, 238 tareas) y lo mato tras mas de 30 min sin acabar la construccion de la historia (TASK-064b). No verificado; medirlo con Topoplanet.

**Desviaciones del plan, a tener en cuenta en TASK-199..201**:
- El rojo del test se inyecta por el camino de reanudar (parada con `packed-refs.lock` tras `fijar`, como `marcador_con_los_sha_y_paro`, y commit de la rama de estado rehecho sin la dependencia), sin punto de prueba en el binario.
- Las fixtures `repo_016` y `repo_aplicable` no tenian ROADMAP en tabla y el criterio daba rojo: se les puso uno 0.16 que casa. **Un proyecto cuyo `tareas/ROADMAP.md` no liste todas sus tareas vivas sale en rojo** (como la PoC): comprobarlo con Topoplanet en TASK-201.
- `tareas=N/M` en vez de «N de N» (los espacios se codificarian): ajustar el criterio de TASK-201. Se anade `formato2=N/M`.
- `vuelta-atras=hecha` va al final de la linea, tras las claves del criterio.
- Los commits de merge no listan ficheros sin `-m` en `--name-only`: no cuentan en ningun lado (simetrico, no identico a la PoC).
- Con el rojo solo por `merge-base` o formato 2, el diagnostico no lista problemas por tarea.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T12:11:02Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T12:20:53Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T03:34:02Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T04:37:40Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T05:08:03Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T05:39:58Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T12:17:41Z | diseno | agente:afc13f6911a5ef07b | 62 | 111634 | 2459733 | 24258 | 46 | 2595687 | - | - |
| 2026-12-16T04:37:40Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 16 | 18089 | 1980351 | 6292 | 1 | 2004748 | - | - |
| 2026-12-16T04:37:40Z | implementacion | agente:ab148624c812f3e81 | 132 | 422232 | 9739843 | 54468 | 34 | 10216675 | - | - |
| 2026-12-16T05:07:50Z | revision | agente:a9af74c4f25963557 | 100 | 152893 | 6369592 | 26741 | 2 | 6549326 | 1 | rust-wasm-reviewer |
| 2026-12-16T05:14:49Z | revision | agente:aa15eddee8f0bef73 | 24 | 94643 | 916248 | 11061 | 4 | 1021976 | 2 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 88fec0eb
- 4D — 88fec0eb: helper buscado (`Vista::nueva`, `leer_varios`, `estado::{tareas, es_tarea_md}`, `tarea::leer`, `id_de_carpeta`, `tabla_md`, `git::{correr, exigir}`, `vuelta_atras`, fixtures `repo_016`/`preparar`/`repo_aplicable`), usos buscados (analizadores de `tareas/NN-estado/ID/`: `movimientos` y `metricas/fuente.rs`, unificados en `ruta_016`), criterios citados (C1-C4), 6 tests mutados
- rust-wasm-reviewer — 5927ea66
- 4D ronda 1 — 5927ea66: usos buscados (montaje de `evaluar_en_un_repo_real` reutilizado en el helper `migrado`, sin copia), 2 tests mutados (4 mutaciones del revisor, todas en rojo)

## Duracion

- Estimada: 95 min
- Real (de la rama abierta al cierre con merge, sin pausas): 126 min
- Paso de la hora: 126 min reales frente a 95 estimados
- Cierre (finish): 1505 s, de 2026-12-16T05:14:53Z a 2026-12-16T05:39:58Z
