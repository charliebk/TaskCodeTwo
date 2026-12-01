# Informe de revision — TASK-058a (ronda 3)

- Commit revisado: e48c0b1f4733e5db55972605af3d915efeaebb5b (la rama llega a 1af64a08, que solo anade la peticion de la ronda; `crates/` es identico entre ambos)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:167 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:137 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos. Ningun CRITICO nuevo, y ninguno que introduzca la correccion: el diff de la
ronda toca solo `crates/tc2/tests/metricas.rs` (21 lineas anadidas).

### IMP-1 — cableado de `--hasta` en `orden()` sin test: corregido

El test nuevo `orden_metricas_filtra_por_hasta` cierra el hueco. Reproduccion del fallo original:
en el clon, `let filas = hasta_el_dia(filas, o.hasta.as_deref());` (mod.rs:167) sustituido por
`let filas = hasta_el_dia(filas, None);`. Con el mutante, `orden_metricas_filtra_por_hasta` pasa a
FAILED (`left: Some("1")`, `right: Some("0")` en la asercion de `2026-09-30`, linea 212 del test).
Sin el mutante, el test pasa. Por tanto el test distingue el cableado correcto del defecto de la
ronda 2.

Nota (no es hallazgo, no abre ronda): el test cubre el dia exacto (entra) y el dia anterior (no
entra). El caso de la tarea sin `finish` fechado no entra en el test de binario; queda cubierto a
nivel de funcion por `hasta_por_el_ultimo_finish_en_el_tiempo` en mod.rs. Basta para cerrar IMP-1.

### IMP-2 — identidad del proyecto por la raiz del repo (deduplicacion): corregido

Reproduccion del fallo original: en el clon, `if !vistos.contains(&clave)` (mod.rs:137) sustituido
por `if true`. Con el mutante, `proyecto_por_la_raiz_y_repos_repetidos` pasa a FAILED. El codigo de
`src/` no ha cambiado desde dfb23a00, asi que la verificacion de la ronda 2 sigue valiendo, y el
mutante lo confirma de nuevo.

## Alcance

Ficheros del diff de la ronda que casan con los patrones: `crates/tc2/tests/metricas.rs`. No hay
ficheros `.rs` de `src/` ni `Cargo.*` en el diff de la ronda. Limite JS-WASM: sin cambios de firma
exportada (el crate no tiene `#[wasm_bindgen]` en este diff).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-058a-r3-rust` (checkout de
  `feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal`, HEAD 1af64a08), `CARGO_TARGET_DIR` en una
  carpeta hermana. Sin commits en el clon. No se toco el repo original.
- `cargo test -p tc2 --test metricas --locked`: 5 pasan, 0 fallan (las 4 de ronda 2 mas
  `orden_metricas_filtra_por_hasta`).
- `cargo fmt -p tc2 --check`: limpio.
- Suite de `--lib` y `clippy`: no repetidas. El codigo de `src/` es el de dfb23a00 y la ronda 2 ya
  registro: 13 tests de `--lib` en verde, `clippy -D warnings` sin avisos.
- Mutaciones (cada una restaurada con `git checkout` tras la prueba):
  - Cableado de `--hasta` en `orden()` anulado (mod.rs:167): mata `orden_metricas_filtra_por_hasta` (IMP-1).
  - Deduplicacion de repos anulada (mod.rs:137, `if true`): mata `proyecto_por_la_raiz_y_repos_repetidos` (IMP-2).
- Clon y su carpeta de target borrados al terminar.

## Regla 4D

- Duplicacion: cumple. El test nuevo no copia una definicion existente; reutiliza el helper `correr` y `repo_016`.
- Desviacion: cumple. Sin cambios de firma.
- Diluvio: cumple. Sin abstracciones nuevas.
- Disfraz: cumple. El test ejerce el binario y compara la cifra `tareas=`; con el mutante falla de verdad.

## Revisado sin hallazgos

- Test nuevo: sus aserciones dependen de la salida real del binario (`claves.tareas`) y dos fechas
  limite (mismo dia y dia anterior), no de un valor copiado de una primera ejecucion.
- El `unwrap()` de `serde_json::from_str` y el `assert_eq!` de codigo de salida viven en el test, que
  es el sitio permitido para ellos.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/metricas/mod.rs` (lineas 101-104, 135-139 y 167): para localizar el cableado de
  `--hasta` y la deduplicacion que los dos mutantes atacan. Motivo: el mutante necesita el sitio exacto
  de la linea del hallazgo, que esta fuera del diff de tests de esta ronda.
