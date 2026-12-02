# Plan — TASK-054: F7-1 finish: merge en develop por la cola cuando pasan las puertas

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 75 min (parte a del troceo; la tarea entera estimaba 190 min)

Senales: orden nueva + operacion de estado + integracion con la plataforma; 6 tests nuevos (2 de integracion con repos git reales); dos verificaciones rapidas (25-40 min cada una, una por parte); al menos una ronda de revision. Pasa de 60 min: ver `## Troceo`.

`finish` no inventa capacidades: compone piezas existentes, como hizo `review` (precedente directo, `crates/tc2/src/revision/mod.rs:1-40`). El adaptador ya tiene `merge_pr(pr, sha)` (`crates/tc2/src/plataforma/mod.rs:464-466`, rol persona, comprueba que el head del PR no cambio), implementado en GitHub (`github.rs:705-710` -> `merge_con`, `github.rs:439-493`) y GitLab (`gitlab.rs:826`); hoy no lo llama ninguna orden: `finish` es su primer uso. ADR F1-5 decision 7 (`docs/adr/F1-5-puertas-en-github.md:468-475`): sin organizacion, `finish` mergea con `merge-pr` por API cuando las puertas estan en verde. ADR F1-3 punto 2 (`F1-3-flujo-de-ramas-worktrees-release.md:361`) fija el orden: merge por la plataforma -> `git worktree remove` -> `pull --ff-only` de `develop` -> estado `terminada`; la rama se conserva.

**Se crea:**
1. `crates/tc2/src/terminar/operacion.rs`: operacion `Terminar` sobre la rama de estado, gemela de `Revisar` (`revision/operacion.rs:53-140`): `tarea_propia` para el dueno; `en-revision` -> `terminada` con `cambio_de_fase` (`estado/tareas.rs:109`) y fila con la fase literal `finish` (la que ya leen `estimacion/real.rs:232`, `estimacion/historico.rs:473`, `metricas/fila.rs:148-174`); ya `terminada` -> `sin-cambios`; otro estado -> rechazo con `por_estado` (`estado/tareas.rs:134`). `exige_red = true`. El resto del `tarea.md` (incluido un `## Resultado` existente) queda byte a byte.
2. `crates/tc2/src/terminar/mod.rs`: orden `tc2 finish [--json] TASK-NNN`:
   - (a) `git::traer` + `estado::leer`, y `Terminar` en seco: los rechazos salen antes de tocar la plataforma.
   - (b) Rama y base de la tarea; base `main` -> `rechazada motivo=carril-no-soportado` (release/hotfix son TASK-056).
   - (c) PR abierto de la rama con `prs_abiertos` (`plataforma/mod.rs:422`) y su `sha`.
   - (d) `estado_puertas(Rol::Persona, pr, &modelo)` (`mod.rs:462`): solo `ok` sigue; `rechazada` (check en rojo) o `esperando` (falta aprobacion, check o rama al dia) salen tal cual, sin merge ni escritura.
   - (e) `merge_pr(pr, sha)` con el mismo `sha` evaluado en (d).
   - (f) `Terminar` por `roadmap::transaccion_con_roadmap` (`roadmap/mod.rs:120`): `ROADMAP.md` en el mismo commit.
   - (g) Quitar el worktree; la rama se conserva.
   - (h) `git::actualizar_principal(g, dir, "develop")` (`git/remoto.rs:554`).
   Convergencia: si al repetir no hay PR abierto y la punta de `origin/<rama>` ya esta en `origin/develop` (`git::es_ancestro`), salta a (f).
3. Helper puro en `crates/tc2/src/plataforma/puertas.rs`: `modelo_de_base(proveedor, revisor_id, base) -> Result<ModeloPuertas, Vec<&'static str>>`, con los checks de la puerta de la base en `modelo()` (`puertas.rs:199-239`; `develop`: `verificacion`, `revision-ia`, `carril`) y su origen de `origenes()` (`puertas.rs:293-314`). Sin `revisor_id` -> `rechazada motivo=puertas-sin-origen` sin preguntar a la plataforma.
4. `crates/tc2/src/i18n/catalogo/terminar.rs`: textos de uso y diagnostico.

**Se extiende:**
- `lib.rs:199-201`: brazo `terminar::NOMBRE => de_una_tarea(..., |e| con_plataforma(e, |r| terminar::orden(&resto, r)))` (reutiliza `con_plataforma`, `lib.rs:656-672`) y `terminar::desde_anotacion` en `lib.rs:804-808`.
- `ciclo/mod.rs:742-768`: `con_worktree` y `dentro_de` pasan a `pub(crate)` (se reutilizan, no se copian).
- `revision/mod.rs:211-225`: la guarda «rama de la tarea, base, `main` -> carril-no-soportado» sale a una funcion `pub(crate)` comun a `review` y `finish`.

**Orden:** helper del modelo -> `Terminar` + catalogo -> extraccion de la guarda y `pub(crate)` de `con_worktree` -> orden `finish` + `lib.rs` -> tests de integracion.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

Buscado por nombre y patron (`merge_pr`, `ModeloPuertas {`, `"finish"`, `quitar_worktree`, `actualizar_principal`, `transaccion_con_roadmap`, `cambio_de_fase`).

**Se reutiliza tal cual:**
- `Plataforma::prs_abiertos`, `estado_puertas`, `merge_pr` (`plataforma/mod.rs:422,462,466`); la evaluacion es comun a GitHub y GitLab en `puertas::evaluar` (`puertas.rs:71-118`).
- `puertas::modelo()`, `puertas::origenes()` (`puertas.rs:199,293`) y `config::de_base(...).plataforma.revisor_id` como en `revision/mod.rs:259-262`.
- `git::traer`, `git::es_ancestro`, `git::en_origin`, `git::actualizar_principal`, `git::quitar_worktree` (`git/worktree.rs:78`) via `ciclo::con_worktree`.
- `estado::{leer, tarea_de, tarea_propia, cambio_de_fase, por_estado, con_dueno, como_orden}` y `roadmap::transaccion_con_roadmap`.
- `con_plataforma`, `de_una_tarea` (`lib.rs`) y los dobles `plataforma::prueba::{Doble, Parcial}` (`tests/comun/plataforma.rs`): una operacion no esperada hace `panic!`, lo que prueba que no hubo `merge-pr`. Tests de integracion con `comun::Fixture` como `tests/revision.rs:24-36`.

**Se crea nuevo, con motivo:**
- `Terminar`: ninguna operacion lleva a `terminada`; `Descartar` cierra con otro estado y motivo.
- `modelo_de_base`: el unico `ModeloPuertas` construido en `src/` es `revision::revision_ia` (`revision/mod.rs:179-182`, solo `revision-ia`); `init` usa `Origenes` para escribir rulesets, no para evaluar. Como helper junto a `modelo()` queda una sola forma de armarlo.
- La orden `finish`: no hay subcomando ni esqueleto (`"finish"` solo aparece como fase leida y en `config/claves.rs:24`).

**Duplicacion evitada:** la guarda de `review` se extrae, no se copia; `con_worktree` pasa a `pub(crate)`.

**Desviacion evitada:** no se exige ni escribe `## Resultado` (TASK-055); no hay release/hotfix (TASK-056); no se toca `auto` ni `lote`; nada de `## Archivos tocados` (F10-4 descartada).

## Lo que el rol no cubrio

Unico rol: sin revision de riesgos, dominio ni testing fino. Contra los criterios:
- «Nada se integra con un check en rojo o sin aprobacion»: cubierta la forma (sin `ok` no hay `merge_pr`; el merge lleva el `sha` evaluado). No revisados todos los caminos por los que la plataforma da `ok` sin verde (checks `neutral`/`skipped` como verdes, `github.rs:584-590`; `mergeable_state` `unknown`, `github.rs:635-637`).
- «Cumple F7-1 y sus requisitos»: RR-06 (`REQUISITOS-FUNCIONALES.md:23`, merge por el CLI, nunca `git merge` del agente) cubierto por la forma. El `## Resultado` se interpreta como «se conserva»; exigirlo es F7-2.
- Las claves exactas de la linea de salida siguen el patron de `review` sin mas revision.

**Criterios reescritos en comprobables:**
- CA1a: con `estado-puertas rechazada motivo=check-rojo`, `tc2 finish` sale `rechazada motivo=check-rojo`, sin `merge-pr` y la tarea sigue `en-revision` (T1).
- CA1b: con `esperando falta=aprobacion` (o cualquier `falta=`), sale `esperando`, sin `merge-pr` ni escritura (T2).
- CA1c: el modelo exige `verificacion`, `revision-ia` y `carril` con su origen; sin `revisor_id`, `rechazada motivo=puertas-sin-origen` sin pedir nada a la plataforma (T3).
- CA1d: `merge-pr` recibe el `sha` de `prs-abiertos` evaluado (asserts en T4).
- CA2a: en verde, `merge-pr` y la tarea `terminada` con fila `finish` en el mismo commit que `ROADMAP.md`; worktree quitado, rama en `origin`, `develop` al dia (T4).
- CA2b: repetir tras el merge converge a `sin-cambios` (T5).
- CA2c: `Terminar` solo desde `en-revision`; `terminada` -> `sin-cambios`; de otra persona -> `rechazada` (T6).
- Global: `cargo test -p tc2 --test terminar`, `cargo test -p tc2 terminar::` y la verificacion rapida en verde.

## Riesgos aceptados y que los contiene

Todos traidos por arquitectura.
- Merge hecho y escritura del estado fallida: orden merge -> estado + convergencia al repetir.
- Head del PR cambia entre evaluacion y merge: `merge_pr` compara el `sha` (`mismo_head`, `github.rs:460`) y rechaza.
- Repos de organizacion con cola de merge: no hay operacion «encolar»; `finish` usa `merge-pr` y el rechazo de la plataforma sale tal cual (falla cerrado).
- Credencial de persona: `merge_pr` exige persona (`github.rs:706`); `lote` sigue rechazandola (`lib.rs:621`).
- Forma del modelo en GitLab (checks «del pipeline»): sin verificar como usa `gitlab::estado_puertas` `modelo.checks`; lo contiene un test con el doble y, si no encaja, se anota la divergencia.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

6 tests; ningun criterio pasa de 3; ninguno pesado.
- T1 (unitario, `terminar/mod.rs`, doble con `rechazada motivo=check-rojo` sin `merge_pr`): sale `rechazada`, estado sin cambios. Mutacion: quitar «solo `ok` sigue» -> `panic!` en `merge-pr`.
- T2 (unitario, `esperando falta=[aprobacion]`): sale `esperando`, sin escritura. Mutacion: tratar `Esperando` como exito -> `panic!`.
- T3 (unitario, `puertas.rs`): `modelo_de_base(GitHub, Some(99), "develop")` da los tres checks con `ID_ACTIONS` y 99; con `None`, `Err(["revision-ia"])`. Mutacion: checks de la puerta `main` o filtrar el revisor.
- T4 (integracion, `tests/terminar.rs`, bare + clon + `start` + `review` con el doble): CA2a y CA1d. Mutaciones: `HEAD` local en vez del `sha` evaluado; escribir sin `transaccion_con_roadmap`; borrar la rama.
- T5 (integracion): sin PR abierto y rama mergeada en el bare, repetir da `sin-cambios` (o escribe el estado). Mutacion: quitar la convergencia `es_ancestro`.
- T6 (unitario, `terminar/operacion.rs`): `en-curso` -> `rechazada`; `terminada` -> `sin-cambios`; otra persona -> `rechazada motivo=de-otra-persona`; `en-revision` -> `terminada` + fila `finish`. Mutacion: admitir `EN_CURSO` o fase `terminar`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. Cola de merge en repos de organizacion: recomendado `merge-pr` (F1-5 decision 7) y encolar a tarea nueva.
2. `finish` lo lanza la persona (`TC2_TOKEN_PERSONA`); el agente no puede terminar.
3. `## Resultado`: F7-1 lo conserva, no lo exige (TASK-055).
4. `exigir_impuestas` del modelo vacio: lo impone la plataforma y lo comprueba `doctor`.
5. Troceo en dos partes.

Respuestas (Carlos, 2026-12-01): 1) `merge-pr` por API; encolar en merge queue queda para una tarea nueva. 5) Trocear en a y b. 2, 3 y 4: opcion recomendada (consigna de cadena del H7 en automatico).

## Troceo

### Parte a: modelo de puertas y operacion Terminar

Duracion estimada: 75 min

`modelo_de_base` en `puertas.rs`, `terminar/operacion.rs` registrada en `desde_anotacion`, catalogo i18n. Tests T3 y T6. Sin plataforma ni orden: deja `terminada` escribible y probado.

- [ ] `puertas::modelo_de_base(GitHub, Some(id), "develop")` devuelve los checks `verificacion`, `revision-ia` y `carril` con su origen, y con `revisor_id` ausente devuelve `Err(["revision-ia"])` (test T3 en `crates/tc2/src/plataforma/puertas.rs`)
- [ ] La operacion `Terminar` (`crates/tc2/src/terminar/operacion.rs`) pasa `en-revision` a `terminada` con fila de fase `finish`, da `sin-cambios` si ya esta `terminada` y rechaza `en-curso` y las tareas de otra persona (test T6)
- [ ] `Terminar` deja el resto de `tarea.md`, incluido un `## Resultado` existente, byte a byte (test T6)
- [ ] `cargo xtask verificar` (perfil rapida) en verde

### Parte b: orden finish

Duracion estimada: 115 min

`terminar/mod.rs`, brazo en `lib.rs`, extraccion de la guarda de `review`, `con_worktree` en `pub(crate)`, convergencia al repetir. Tests T1, T2, T4 y T5. Depende de la parte a.

- [ ] Con `estado-puertas` en `rechazada` (check en rojo) `tc2 finish TASK-NNN` sale `rechazada`, no llama a `merge-pr` y la tarea sigue `en-revision` (test T1)
- [ ] Con `estado-puertas` en `esperando` (falta aprobacion u otro check) `tc2 finish` sale `esperando`, sin `merge-pr` ni escritura (test T2)
- [ ] En verde, `merge-pr` recibe el `sha` evaluado; la tarea queda `terminada` con `ROADMAP.md` en el mismo commit, el worktree quitado, la rama conservada en `origin` y `develop` al dia (test T4 en `crates/tc2/tests/terminar.rs`)
- [ ] Repetir `tc2 finish` tras un merge ya hecho converge a `sin-cambios` sin volver a mergear (test T5)
- [ ] `cargo xtask verificar` (perfil rapida) en verde

**Suposiciones no verificadas:** que GitHub rechaza el merge REST cuando `develop` exige cola; como usa `gitlab::estado_puertas` (`gitlab.rs:681+`) `modelo.checks`; que la guarda de `review` se extrae sin cambiar su salida (lo confirman `tests/revision.rs`); si la documentacion del plugin lista las ordenes de `tc2` y hay que anadir `finish`.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-01: TASK-054a, TASK-054b, todas en la misma rama. Este plan es el de TASK-054a; las demas partes se planifican al empezarlas.

## Motivo para no trocear mas

TASK-054a ya es una parte del troceo de TASK-054. De sus 75 min, unos 30 son la verificacion rapida de esta maquina; partirla otra vez dejaria piezas sin valor propio (un helper sin quien lo use) y duplicaria esa verificacion. Decidido por Carlos dentro de la consigna de la cadena del H7 (opcion recomendada).
