# Informe de revision — TASK-058c (ronda 1)

- Commit revisado: f4b2224be3c9fd1918da3531e17a2fceb3873e0b
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (68c4e97f) | crates/tc2/src/metricas/mod.rs:529-556 (`ci_de_filas`) | implementacion |
| MEN-1 | MENOR | corregido (68c4e97f) | crates/tc2/src/metricas/mod.rs:558-578 | implementacion |
| MEN-2 | MENOR | corregido (68c4e97f) | crates/tc2/src/metricas/mod.rs:480-582 y crates/tc2/tests/metricas.rs | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — Ramas compartidas por varias tareas inflan «por repo» y multiplican las llamadas a la API

`ci_de_filas` hace, por cada tarea del proyecto, `leer_ci_tarea(rama)` y `lineas_repo.extend(lineas)`, sin deduplicar por rama. En este repo varias tareas comparten rama de lote (`grep '^rama:'` en `tareas/*/TASK-*/tarea.md`: 6 tareas en `fix/task-148-…`, 5 en `feature/task-087-…`, 3 en `feature/task-058-…`, 3 en `feature/task-170-…` y `task-056-…`). Consecuencias: (1) en «por repo» cada linea `ejecutada` de una rama compartida entra N veces y un par (arbol, perfil) con una sola ejecucion real sale como repetido; (2) cada tarea del lote muestra el numero del PR entero; (3) las peticiones HTTP (PR, commits, check-runs por commit) se repiten N veces por la misma rama.

Reproduccion: test temporal en el clon que replica `ci_de_filas`: una linea `arbol=aaa perfil=rapida … ejecutada` da `repetidas == 0`; extendida 3 veces (3 tareas de la misma rama) da `repetidas == 1`. No se puede ejercitar por CLI porque `conectar_produccion` no admite sobrescribir la URL de la API (ver MEN-2).

Correccion sugerida: leer cada rama una sola vez (mapa `rama -> (pr, lineas)`) y sumar sus lineas a `lineas_repo` una sola vez.

### MEN-1 — «Por repo» muestra 0 cuando no se leyo nada

En `intentos` se cuenta `Ok(..)` aunque `verificacion_de_rama` devuelva `None` (sin PR). Si ninguna tarea con rama tiene PR, el repo sale `Some(repetidas(&[])) = 0` mientras cada tarea muestra «—», y `NOTA_CI` dice que «—» significa «no se leyo». Tampoco se avisa si solo fallan algunas tareas: `ci-sin-leer` solo se rellena si fallan todas. Dato parcial presentado como completo.

Correccion sugerida: contar en `intentos` solo las lecturas con `Some(pr)`, o dejar el repo en `None` si ninguna tarea tuvo PR.

### MEN-2 — Sin test de la orquestacion con credencial

Los tests cubren el parseo (`ci.rs`), el adaptador GitHub contra mock (`github_lee_el_resumen_de_verificacion`) y la nota y el JSON sin credencial (`orden_metricas_uso_y_json`). Nada ejercita `ci_de_filas` con una plataforma que responda: ni la agregacion por repo, ni `sin_leer`, ni `intentos`/`fallos`; por eso IMP-1 y MEN-1 no hacen fallar ningun test. Causa: `conectar_produccion` / `adaptador` no admiten inyectar una `Plataforma` ni una URL base. Se sugiere extraer una funcion que reciba `&dyn Plataforma` y testearla con un doble.

### Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-058c-r1`, checkout de f4b2224b, `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --lib metricas`: 27 pasan; `--test metricas`: 5; `--test plataforma`: 11.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio; `cargo fmt --check -p tc2`: limpio.
- No se corrio la suite completa ni wasm32 (crate nativo, sin `#[wasm_bindgen]` en el diff).
- Formato de la linea F5-2 contrastado con `.github/workflows/verificacion.yml:491-495`: `parsear_linea` coincide.
- Mutacion: sin mutantes con cargo; solo el test temporal de IMP-1. La falta de cobertura de `ci_de_filas` se concluye por inspeccion.
- Incidente del revisor, corregido: un primer comando dejo un clon accidental `repo/` dentro del repo de trabajo; lo borro antes de seguir y `git status` quedo limpio.
- Limpieza: carpeta del clon borrada, sin cargo en marcha.

### Revisado sin hallazgos

- `parsear_linea` / `lineas_de_resumen` / `repetidas`: formato real; ignora `perfiles=` y lineas vacias; solo cuenta `ejecutada`.
- `GitHub::verificacion_de_rama`: `pulls?head=owner:rama&state=all` (mas reciente primero), excluye forks por `repo.id`; recorre todos los commits del PR; filtra `verificacion`, app Actions, `completed` y `success`; pagina con `leer_paginas`; valida sha y rama; el test cubre que `revision-ia` y un check rojo no entran.
- `no-soportada` por defecto en el trait (GitLab).
- `hasta_con_ramas` mantiene las ramas alineadas con las filas.
- Nota de TASK-403 en texto y JSON (`ci.nota_task_403`), con test del criterio 2.
- Sin `unwrap` ni `panic` en produccion nueva; los errores de la API no tumban la tabla local.

## Regla 4D

- Duplicacion: cumple (`Linea`, `rama_de`, `filas` son homonimos sin logica duplicada)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `.github/workflows/verificacion.yml` (lineas 470-505): contrastar el formato real de la linea `arbol=…` con el parser.
- `crates/tc2/src/identidad.rs` (`conectar_produccion`): ver si se podia inyectar plataforma o URL en la ruta con credencial (no; origen de MEN-2).
- `tareas/*/TASK-*/tarea.md` (solo la clave `rama:`): contar tareas que comparten rama (IMP-1).
