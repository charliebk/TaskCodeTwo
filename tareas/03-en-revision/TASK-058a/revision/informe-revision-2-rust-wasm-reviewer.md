# Informe de revision — TASK-058a (ronda 2, verificacion acotada)

- Commit revisado: b4669196 (el codigo es el de dfb23a00; el commit solo anade la peticion y los documentos de la ronda)
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:167 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:137 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/metricas/fuente.rs:160 | implementacion |

Sin hallazgos nuevos. Ningun CRITICO nuevo, ninguno que introduzca la correccion.

### IMP-1 — el cableado de `--hasta` en `orden()` no tiene ningun test

La correccion saca el filtro a `hasta_el_dia`, y los tests de `hasta_por_el_ultimo_finish_en_el_tiempo` lo ejercen directamente. Pero `orden()` sigue sin ningun test que pase `--hasta`: el test de binario `orden_metricas_uso_y_json` no lo usa, y `proyecto_por_la_raiz_y_repos_repetidos` tampoco. Mutacion reproducida en el clon, linea 167 de `mod.rs`: `let filas = hasta_el_dia(filas, o.hasta.as_deref());` sustituida por `let filas = hasta_el_dia(filas, None);` (el flag se ignora). `cargo test -p tc2 --lib -- metricas` y `cargo test -p tc2 --test metricas`: los dos en verde (SOBREVIVE). Es la misma clase de fallo que IMP-1 de la ronda 1 (el flag no filtra nada), solo que movida de sitio.

Cierre: un test de binario (o de `orden()`) con `--hasta`, con tres tareas: una cuyo ultimo `finish` es el mismo dia (entra), otra con el ultimo `finish` al dia siguiente (no entra) y una sin `finish` fechado (no entra). Comprobar que la cifra `tareas=` cambia con y sin el flag.

### IMP-2 — identidad del proyecto por la raiz del repo: corregido

Verificado con repos reales en una carpeta de pruebas (`git init` de `a/app` y `b/app`, y worktree de `a/app`):

- Dos repos homonimos (`a/app`, `b/app`) pasados con `--repo`: `proyectos` sale con la ruta entera de cada raiz, no se mezclan.
- El mismo repo pasado dos veces (ruta y ruta con barra final): una sola entrada, `proyectos=["app"]`.
- Desde `a/app/tareas` (subcarpeta): `proyectos=["app"]`, no `tareas`.
- Desde un `git worktree` (`wt-x`): `proyectos=["app"]`, no `wt-x`.
- Con `--repo` de la raiz y de una subcarpeta: se lee una vez (test `proyecto_por_la_raiz_y_repos_repetidos`).

Mutacion sobre la deduplicacion (linea 137, `if !vistos.contains(&clave)` sustituida por `if true`): el test de integracion `proyecto_por_la_raiz_y_repos_repetidos` pasa a rojo. Cubierto.

Las etiquetas salen de `git worktree list` (rutas con `/`), no de `canonicalize`, asi que no aparece el prefijo `\\?\`; `canonicalize` solo se usa como clave de deduplicacion, aplicada a los dos lados. No se ha encontrado ningun fallo de rutas en Windows.

### MEN-1 — ilegibles, informes en subcarpeta y redondeo de la media de tokens: corregido

- `ilegibles += 1` sustituido por `+= 0` (fuente.rs:160): `informes_en_subcarpeta_e_ilegibles` pasa a rojo. Cubierto.
- Redondeo de la media de tokens a un decimal (agregado.rs:62): `media_de_tokens_redondeada_a_la_unidad` pasa a rojo. Cubierto.
- Filtro `!n.contains('/')` quitado: los tests siguen en verde. Es un mutante equivalente: `ronda_de_informe` rechaza ya `rondas/informe-revision-9.md` (no empieza por `informe-revision-`). El comentario del test dice que el filtro es lo que excluye la subcarpeta; en realidad lo excluye el parser. No es un defecto, pero el comentario atribuye el mérito al filtro equivocado.

## Regla 4D

- Duplicacion: `etiquetas` y `Abierto` son nuevos, sin copia equivalente en la rama. Las coincidencias de nombre que apunta el informe de peticion (`abierto`, `abrir`, `etiquetas` de otros modulos) son funciones de dominio distinto. Cumple.
- Desviacion, Diluvio, Disfraz: sin cambios. Cumple.

## Lecturas fuera del contexto permitido

Ninguna. Se han leido solo los ficheros del diff (`metricas/{mod,fuente,fila,agregado}.rs`, `tests/metricas.rs`), `git/rama.rs` (`localizar_principal`, para confirmar que devuelve la ruta tal como la imprime git) y `fila.rs` (`ronda_de_informe`, para el mutante equivalente).

## Alcance

Ficheros del diff de la ronda que casan con los patrones: `crates/tc2/src/metricas/{agregado,fila,fuente,mod}.rs` y `crates/tc2/tests/metricas.rs`. Limite JS-WASM: sin cambios de firma exportada (el crate no tiene `#[wasm_bindgen]` en este diff).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-058a-r2-rust` (checkout de `feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal`, HEAD b4669196), `CARGO_TARGET_DIR` en una carpeta hermana. No se toco el repo original.
- `cargo test -p tc2 --lib -- metricas`: 13 pasan, 0 fallan.
- `cargo test -p tc2 --test metricas`: 4 pasan, 0 fallan.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos. `cargo fmt --check`: limpio.
- Mutaciones (cada una restaurada con `git checkout` tras la prueba):
  - `d <= h` a `d < h` (mod.rs:105): mata el test unitario de `--hasta`.
  - `filas.retain(...)` sustituido por `let _ = h;`: mata el test unitario.
  - Cableado en `orden()` (mod.rs:167) anulado: SOBREVIVE (IMP-1).
  - Deduplicacion de repos (mod.rs:137) anulada: mata `proyecto_por_la_raiz_y_repos_repetidos` (IMP-2).
  - `ilegibles += 1` a `+= 0`: mata el test unitario (MEN-1).
  - Filtro `!n.contains('/')` quitado: SOBREVIVE, mutante equivalente (ver MEN-1).
  - Media de tokens con un decimal: mata `media_de_tokens_redondeada_a_la_unidad` (MEN-1).
- Repos reales en carpeta de pruebas: homonimos, misma raiz dos veces, subcarpeta, worktree y `--hasta 2026-02-31` (uso, `hasta-invalida`) tal como se describe en IMP-2.

## Revisado sin hallazgos

- `hasta_el_dia`: comparacion de cadenas `AAAA-MM-DD` correcta porque `--hasta` se valida antes como fecha; `finish` sin fecha no entra.
- `abrir`: `localizar_principal` se llama antes que `estado::leer`; el estado de tareas se lee de la raiz principal (worktree y subcarpeta leen el mismo repo); no aparece `unwrap` ni `expect` sobre entrada externa.
- `etiquetas`: unicidad de etiquetas por construccion (si el nombre se repite, se usa la ruta; las raices ya vienen deduplicadas).
- Numerica: sin cambios en `sin_pausas`, `mediana` ni `cifra`, salvo los tests nuevos.
