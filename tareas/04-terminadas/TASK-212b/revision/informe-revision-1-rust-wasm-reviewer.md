# Informe de revision — TASK-212b (ronda 1)

- Commit revisado: 16133af5d0e057b51aee7dee7b3a81f74d4ed768
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio en edba7b83)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| R1-1 | MENOR | aceptado | crates/tc2/src/migrar.rs:104 | implementacion |
| R1-2 | MENOR | corregido (a11a25e6) | crates/tc2/src/migrar.rs:479 | implementacion |
| R1-3 | MENOR | aceptado | crates/tc2/src/migrar/legado.rs:743 | especificacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

### R1-1. `Accion::valor` repite el cuerpo de `Hallazgo::valor` (Duplicacion)

`crates/tc2/src/migrar.rs:104` y `crates/tc2/src/doctor/mod.rs:107` hacen ambos `self.extra.iter().find(|(c,_)| *c == k).map(|(_,v)| v.as_str())` sobre `Vec<(&'static str, String)>` (`migrar.rs:85`, `doctor/mod.rs:67`). Es el candidato 4D al 100 % de la peticion y es real. MENOR: accesor de 4 lineas sobre dos tipos sin relacion de dominio, sin divergencia de comportamiento; la tarea si unifico su propia duplicacion (el cierre `valor` de `historia::movimientos`). Correccion posible: helper `fn clave<'a>(extra: &'a [(&str, String)], k: &str) -> Option<&'a str>` usado por los dos. `tabla_md::celda` (`tabla_md.rs:32`) tiene el mismo patron sobre `&str`, preexistente.

### R1-2. `leer_git_taskcode` lee todos los ficheros, tambien los que no van al legado

`crates/tc2/src/migrar.rs:211` lee entero cada fichero de `.git/taskcode/` y solo despues filtra con `al_legado` (`migrar.rs:296`), p. ej. `cadena.lock` (fila 77). Por lectura de codigo, no provocado: un fichero que desaparece entre `read_dir` y `read` (un `cadena.lock` borrado por un `taskctl` concurrente) hace fallar `simular`/`actualizar` por E/S, y los descartados se cargan en memoria sin necesidad. Correccion: filtrar con `legado::al_legado` antes de `fs::read` y tratar `NotFound` como ausente. Un enlace simbolico colgante tambien da `Error` (defendible: no pierde nada en silencio).

### R1-3. La deteccion de tokens solo cubre `ghp_` y `glpat-`

`crates/tc2/src/migrar/legado.rs:743`: quedan fuera `gho_`, `ghs_`, `ghu_`, `ghr_` y `github_pat_`; el test `tokens` no los menciona. Cumple la decision de Carlos; se anota porque el legado se publica con el push de la rama de estado. Correccion: anadir los prefijos o dejar escrito en la adenda de F1-12 que la lista es deliberadamente corta.

### Reproduccion

- `cargo test -p tc2 --lib -- legado historia`: 19 passed, 0 failed.
- `cargo test -p tc2 --test actualizar_proyecto --test convivencia_016`: 39 y 2 passed, 0 failed (136 s).
- `HASH_OBJECT_STDIN` es `-w --no-filters --stdin-paths` (`git/puerto.rs:765`): CRLF y 0xF1 no pasan por filtros ni `autocrlf`.
- Sin mutaciones propias; `fmt` y `clippy` no ejecutados por el revisor.
- Revisado sin hallazgos: `blobs_de_bytes`/`escribir_blobs` (orden, recuento de shas, vacio, binarios), `de_legado` (`blob=` contra la base, `hash=` contra `plan.locales`, `plan-distinto`, modo y objeto sin releer), `tiene_token` (sin panicos, umbral 20, URL con usuario), sin `unwrap`/`expect`/`panic`/`unsafe` en codigo no-test, limite JS-WASM sin cambios.
- Hueco de test sin hallazgo: la guarda `!legado.is_empty() &&` de `destino-repetido` en `historia.rs` solo se ejerce con legado no vacio (inalcanzable en la practica).

Resolucion: R1-2 corregido en a11a25e6 (`leer_git_taskcode` solo lee lo que `al_legado` acepta y un `NotFound` es fichero ausente). R1-1 aceptado: unificar `Accion::valor` y `Hallazgo::valor` pide un tipo compartido entre `migrar` y `doctor`, fuera de alcance. R1-3 aceptado: la lista corta de prefijos es decision de Carlos en el plan.

## Regla 4D

- Duplicacion: R1-1 (homonimos `Local`, `anadir`, `globs`, `es_de_fichero`, `AlLegado` sin parecido real; `escribir_blobs` y `textos_fuera_de_tareas` bien unificados)
- Desviacion: cumple (las rutas salen de `FILAS`, sin segunda lista)
- Diluvio: cumple (`AlLegado`, `Local` y `blobs_de_bytes` con uso real)
- Disfraz: cumple (tests por objeto git y bytes reales)

## Lecturas fuera del contexto permitido

ninguna
