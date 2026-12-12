# Informe de revision — TASK-187c (ronda 1)

- Commit revisado: 248d71f1960479f889d8a13dcf3c37e7cfd1f139
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs:137 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:121 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

**MEN-1** — `MIGRACION_A_MEDIAS` afirma siempre "Su vuelta atras se paro". Un marcador tambien queda si el proceso muere (kill, corte de luz) entre la primera escritura y el borrado de la carpeta; el mensaje se lo atribuye entonces a una vuelta atras que nunca corrio. Lectura del codigo, no reproducido: `preparar_aplicacion` solo comprueba que `marcador::leer` devuelva `Some`. El consejo (borrar a mano las ramas que nombra el marcador si siguen en esos SHA) sigue valiendo; solo la causa es inexacta. La parte e puede afinarlo al clasificar.

**MEN-2** — en `hasta_fijar`, `borrar_cache_subtree(comun)?` va antes de `h?`: si `construir` fallo con su informe (p. ej. `rama-formato-2-previa`, `no-convertible`) y ademas la cache no se puede borrar, el `?` devuelve el error de la cache y se pierde el motivo real; despues `vuelta_atras` vuelve a intentar borrar la cache. Caso muy improbable (permisos sobre `.git/subtree-cache`), sin perdida de datos. No reproducido.

## Alcance

Ficheros .rs del diff `095820cd..HEAD` en `crates` (10 de la peticion mas `historia.rs` visto por su visibilidad): migrar.rs, migrar/aplicar.rs, migrar/marcador.rs, migrar/historia.rs (solo visibilidad de tests), git/rama.rs, estado/mod.rs, desinstalar/proyecto.rs, i18n/catalogo/actualizar.rs, i18n/guarda.rs, tests/actualizar_proyecto.rs. Sin `#[wasm_bindgen]` ni limite JS-WASM: crate nativo, no aplica.

## Reproduccion

- Clon propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187c-r1-rust`, rama `feature/task-187-transaccion-vuelta-atras-y-reanudacion-d`, HEAD 9a93791e (codigo = 248d71f1).
- `cargo test -p tc2 --lib -- migrar desinstalar git`: 91 pasan. `--test actualizar_proyecto`: 18 pasan. `--test desinstalar`: 24 pasan. `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos. No compilado para wasm32 (el crate es nativo).
- Mutacion: quitada la segunda escritura del marcador antes de `fijar` (aplicar.rs): `marcador_con_los_sha_y_paro` se pone rojo (`formato2`/`estado` a null). Restaurado con `git checkout`. Los casos de CAS, exclude y cerrojo los cubren `rama_movida_rechaza_sin_borrar`, `exclude_solo_si_la_anadio` y `marcador_con_los_sha_y_paro`, leidos y pasan; no mutados uno a uno.
- Caminos revisados con razonamiento y sin defecto: ramas previas (las rechaza `construir`, y el marcador sin SHA no borra nada ajeno), `rama-movida` conserva marcador, `head-desacoplado` sale antes de escribir, `exclude_tareas` solo se calcula antes de escribir.

## Revisado sin hallazgos

- Ownership y errores: sin `unwrap`/`expect`/`panic` fuera de tests; los fallos de E/S vuelven como `Informe`.
- `unsafe`: ninguno.
- Orden cerrojo, lectura del marcador, planificar y validar: coherente con el plan y las decisiones de Carlos.
- Unificacion 4D de `sin_lineas`, `quitar_exclusion` y `borrar_propia` con desinstalar: sin duplicacion; los candidatos del informe automatico (`error_de_exclude`/`error`, `Marcador`/`Ficha`) son nombres parecidos en dominios distintos.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el ensayo con `sin-aplicar` es decision explicita de Carlos, no un Ok provisional)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/migrar/historia.rs` (`construir`, `sin_ramas_previas`, `fijar`), completo: para saber que ramas crea `fijar` y que `construir` rechaza ramas previas; sin ello no se juzgaba la vuelta atras por CAS.
