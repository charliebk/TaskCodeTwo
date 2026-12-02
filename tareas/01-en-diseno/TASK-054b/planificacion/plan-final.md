# Plan — TASK-054b: orden finish (parte b de TASK-054)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 105 min

Senales: una orden nueva (`terminar/mod.rs`, ~200 lineas) que compone piezas existentes, dos extensiones pequenas (extraer la guarda de `review`, abrir `con_worktree`), el arreglo de MEN-1, ~8 tests (5 de integracion con repos git reales), una verificacion rapida (~30 min) y al menos una ronda de revision. No se trocea: ver `## Motivo para no trocear`. Baja de 115 a 105 porque `Terminar` ya esta registrada en `ciclo::desde_anotacion` (`ciclo/operacion.rs:405`) y `lib.rs:807` la reconstruye.

Precedente directo: `review` (`revision/mod.rs:197-345`), que recibe `revision::Entorno` por `con_plataforma` (`lib.rs:656-672`).

**Se crea** `crates/tc2/src/terminar/mod.rs` con `NOMBRE = ciclo::TERMINAR` y `orden(args, &revision::Entorno) -> Informe` (forma de `revision::orden`, `revision/mod.rs:88-100`):
- (a) `git::traer`, `estado::leer` y `quien`; `Terminar::nueva(...).aplicar(&vista)` en seco. Error -> sale con `estado::con_dueno`. `Ok(vec![])` (ya `terminada`) -> salta a (g) sin pedir nada a la plataforma (convergencia, T5).
- (b) Rama y base con la guarda extraida (ver «Se extiende»).
- (c) `config::de_base(g, &principal).plataforma` da `proveedor` y `revisor_id` (`config/mod.rs:218-228`, patron de `revision/mod.rs:259-262`); `puertas::modelo_de_base(...)`. `Err` o sin seccion `plataforma` -> `rechazada motivo=puertas-sin-origen` sin conectar. Se lee la config y no `Plataforma::proveedor()` (da `None` en los dobles, `plataforma/mod.rs:511`).
- (d) `p.prs_abiertos(Rol::Persona)` (`plataforma/mod.rs:422`): el PR cuya `rama` es la de la tarea, con su `sha`. Sin PR: si `git::es_ancestro(origin/<rama>, origin/develop)` (`git/mod.rs:140`), el merge ya esta hecho -> salta a (f); si no, `rechazada motivo=sin-pr`.
- (e) `p.estado_puertas(Rol::Persona, pr, &modelo)`: solo `Resultado::Ok` sigue; `rechazada` y `esperando` salen tal cual con `rama=` y `pr=`, sin merge ni escritura. Despues `p.merge_pr(pr, &sha)` con el mismo `sha` evaluado; si no sale `ok`, su informe.
- (f) `roadmap::transaccion_con_roadmap(g, dir, catalogo, &Terminar)` (`roadmap/mod.rs:120`), como `ciclo/mod.rs:732`.
- (g) `ciclo::con_worktree(i, g, &principal, dir, id)` (`ciclo/mod.rs:744`): quita el worktree, conserva la rama. Despues `git::actualizar_principal(g, dir, "develop")` (`git/remoto.rs:554`) con `develop=` en la linea.
- Orden: merge -> estado -> worktree -> `develop` (decision 2).

**Se crea tambien** `crates/tc2/src/i18n/catalogo/terminar.rs` con `USO_FINISH`, `CARRIL_NO_SOPORTADO`, `SIN_PR` y `PUERTAS_SIN_ORIGEN`.

**Se extiende:**
- `lib.rs:199-201`: brazo `terminar::NOMBRE => de_una_tarea(terminar::NOMBRE, (json, idioma), |e| con_plataforma(e, |r| terminar::orden(&resto, r)))`.
- `revision/mod.rs:211-225`: la guarda «sin rama -> `sin-rama`; base `main` -> `carril-no-soportado`» sale a `pub(crate) fn rama_y_base(t, id, nombre, carril: Mensaje) -> Result<(String, String), Informe>`; el texto del carril entra como parametro para que la salida de `review` no cambie. Base `lote/*` tambien `carril-no-soportado` en `finish` (decision 1). La guarda del worktree no se extrae: `finish` no exige worktree y `con_worktree` contesta `ninguno`.
- `ciclo/mod.rs:744` y `:765`: `con_worktree` y `dentro_de` a `pub(crate)`.
- `ciclo/operacion.rs`: accesor `pub(crate) fn dueno(&self) -> &Dueno` en `Terminar` (para `con_dueno` fuera de `ciclo`, como `Revisar.dueno`).
- `plataforma/puertas.rs:337-340` (MEN-1 de TASK-054a): la puerta se busca por su `objetivo` (`Objetivo::Ramas(r)` con `refs/heads/<base>`) y no por su `nombre`; una base `tareas`, `ramas-de-tarea` o `tags-version` cae en `checks_del_modelo` (falla cerrado).

**Orden de construccion:** (1) MEN-1 y su test; (2) extraer `rama_y_base` y `cargo test -p tc2 --test revision` en verde sin cambios de salida; (3) `pub(crate)` y accesor `dueno`; (4) catalogo, `terminar/mod.rs` y brazo de `lib.rs`; (5) `tests/terminar.rs` y verificacion rapida.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

Buscado: `merge_pr`, `ModeloPuertas {`, `TERMINAR`, `con_worktree`, `quitar_worktree`, `actualizar_principal`, `transaccion_con_roadmap`, `es_ancestro`, `carril-no-soportado`, `fn proveedor`, `CONFIG_REVISOR`.

**Se reutiliza tal cual:** `ciclo::Terminar` y su registro; `puertas::modelo_de_base`; `Plataforma::{prs_abiertos, estado_puertas, merge_pr}` (primer uso de `merge_pr`); `con_plataforma`, `de_una_tarea` y `revision::Entorno` (sin entorno nuevo); `git::{traer, es_ancestro, actualizar_principal}` y `quitar_worktree` via `ciclo::con_worktree`; `estado::{leer, tarea_de, con_dueno, como_orden}` y `roadmap::transaccion_con_roadmap`; en tests `comun::plataforma::{Doble, Parcial}` (operacion no esperada = `panic!`), `comun::Fixture` y el armado de `tests/revision.rs:137-190`.

**Se mueve:** `CONFIG_REVISOR` (`tests/revision.rs:51`) a `tests/comun/mod.rs`, porque `tests/terminar.rs` necesita la misma config.

**Se crea nuevo, con motivo:** la orden `finish` (no hay subcomando); `catalogo/terminar.rs` (los textos de `review` nombran a `review`); el accesor `Terminar::dueno` (`Lanzada` es privada de `ciclo`).

**Evitado:** duplicar la guarda (se extrae), reescribir `con_worktree` (se abre), armar el modelo fuera de `modelo_de_base`; release/hotfix, merge queue, `## Resultado` obligatorio, `auto`/`lote`; metodos nuevos en el trait `Plataforma` o un `Entorno` propio.

## Lo que el rol no cubrio

Unico rol (arquitectura); riesgos, dominio y testing fino sin revisar.
- CA1 (`rechazada`): cubierto que sin `ok` no hay `merge_pr`; no revisados los `ok` sin verde real (checks `neutral`/`skipped`, `mergeable_state` desconocido).
- CA2 (`esperando`): cubierto en la forma; sin comprobar que devuelve GitLab (`gitlab.rs:681+`).
- CA3 (verde): claves de la linea (`develop=`, `worktree=`) copian el patron de `descartar` y `review`.
- CA4 (convergencia): cubiertos «ya terminada» y «merge hecho sin estado»; no el PR cerrado sin merge.
- Reglas de negocio: `finish` exige que lo lance el dueno de la tarea (via `tarea_propia`).

## Riesgos aceptados y que los contiene

Todos traidos por arquitectura.
- Merge hecho y estado sin escribir: orden merge -> estado y convergencia de (d) al repetir (T5b).
- Head del PR cambia entre evaluacion y merge: `merge_pr` recibe el `sha` evaluado y la plataforma lo compara (`mismo_head`, `github.rs:460`).
- `develop` con cola de merge: `merge_pr` falla y sale tal cual (falla cerrado); encolar va a tarea nueva.
- Sin credencial de persona: `merge_pr` exige rol persona (`github.rs:706`).
- Config sin `plataforma` o `revisor_id`: `rechazada motivo=puertas-sin-origen` antes de conectar.
- La extraccion cambia la salida de `review`: el texto entra como parametro; `tests/revision.rs` sigue en verde sin tocarlo.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

8 tests, ninguno pesado, ningun criterio pasa de 3. Integracion en `crates/tc2/tests/terminar.rs`; el doble apunta `(pr, sha)` de `merge_pr` y, donde hay merge, lo hace de verdad (`merge --no-ff` en `otro_clon` y push a `develop`).
- T1 (CA1): `rechazada motivo=check-rojo`, `merge_pr` sin implementar: sale `rechazada`, tarea `en-revision`, `refs/heads/tareas` del bare igual, worktree presente. Mutacion: dejar pasar lo que no sea error.
- T1b (CA1): el doble comprueba `rol == Persona` y el modelo `verificacion(15368)`, `revision-ia(99001)`, `carril(15368)`. Mutacion: `Rol::Agente` o modelo vacio.
- T2 (CA2): `esperando falta=aprobacion`: sale `esperando`, sin `merge-pr` ni escritura. Mutacion: `Esperando` como exito o escribir antes de evaluar.
- T4 (CA3): en verde, `merge_pr` recibe el `sha` de `prs-abiertos`; el ultimo commit de `tareas` toca `TASK-001/tarea.md` y `ROADMAP.md` con la fila `finish`; worktree fuera de `git worktree list`; rama en el bare; `develop` del clon = el del bare. Mutaciones: `HEAD` local en vez del `sha`; `estado::transaccion` sin roadmap; borrar la rama; quitar `actualizar_principal`.
- T5 (CA4): tras T4, con `prs_abiertos -> []` y `merge_pr` en `panic!`, sale `sin-cambios`. Mutacion: quitar el atajo «ya terminada».
- T5b (CA4): tarea `en-revision`, rama ya mergeada en `develop` del bare, sin PR: escribe `terminada` sin `merge-pr`. Mutacion: quitar `es_ancestro`.
- T7 (MEN-1, unitario en `puertas.rs`): `modelo_de_base(GitHub, Some(99), b)` con `b` en `tareas`, `ramas-de-tarea`, `tags-version` da los tres checks; `develop` igual. Mutacion: volver a `p.nombre == base`.
- T8 (unitario en `revision/mod.rs`): `rama_y_base` sin rama -> `sin-rama`; base `main` -> `carril-no-soportado` con `rama=`; `develop` -> `Ok`. Mutacion: quitar la comprobacion de `main`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. Tareas con base `lote/*`: recomendado rechazarlas con `carril-no-soportado` (las integra `lote`).
2. Orden de los pasos: recomendado merge -> estado -> worktree -> `develop`, separandose del ADR F1-3 punto 2 (estado al final) para acortar el hueco entre merge y estado; queda anotado como divergencia del ADR en el `## Resultado`.
3. Ubicacion: `terminar/mod.rs` con `con_worktree` en `pub(crate)` (descartada `ciclo/terminar.rs`).

Respuestas (2026-12-01): opcion recomendada en las tres, por la consigna de Carlos para la cadena del H7 en automatico.

## Motivo para no trocear

TASK-054b ya es la parte b del troceo de TASK-054 aceptado por Carlos. Partirla otra vez dejaria la orden sin su camino verde o sin su convergencia (ninguna mitad con valor propio) y pagaria otra vez los ~30 min de la verificacion rapida de esta maquina.

## Criterios de aceptacion de la parte

- [ ] Con `estado-puertas` en `rechazada` (check en rojo) `tc2 finish TASK-NNN` sale `rechazada`, no llama a `merge-pr` y la tarea sigue `en-revision` (test T1)
- [ ] Con `estado-puertas` en `esperando` (falta aprobacion u otro check) `tc2 finish` sale `esperando`, sin `merge-pr` ni escritura (test T2)
- [ ] En verde, `merge-pr` recibe el `sha` evaluado; la tarea queda `terminada` con `ROADMAP.md` en el mismo commit, el worktree quitado, la rama conservada en `origin` y `develop` al dia (test T4 en `crates/tc2/tests/terminar.rs`)
- [ ] Repetir `tc2 finish` tras un merge ya hecho converge a `sin-cambios` sin volver a mergear (test T5)
- [ ] `cargo xtask verificar --perfil rapida` en verde
