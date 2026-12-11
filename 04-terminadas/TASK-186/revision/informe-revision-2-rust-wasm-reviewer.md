# Informe de revision — TASK-186 (ronda 2)

- Commit revisado: 6b50f666c9e8771a68a3e503f2b4124eea6219e2
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, independiente; verificacion acotada)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/historia.rs:457 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/estado.rs:365 | implementacion |
| IMP-3 | IMPORTANTE | aceptado | crates/tc2/src/migrar.rs | plan |
| R2-1 | MENOR | aceptado | crates/tc2/src/git/estado.rs:365 | implementacion |

- IMP-1: los mutantes que quitan el padre del aplanado o el del formato 2 ponen rojo `historia_en_un_repo_real`.
- IMP-2: `from_utf8_lossy` inserta U+FFFD en cada secuencia invalida, asi que no se cuela ninguna ruta no UTF-8. El mutante que cambia U+FFFD por U+FFFE pone rojo `entradas_de_arbol_y_ruta_no_utf8`.
- R2-1: una ruta UTF-8 valida con un U+FFFD literal tambien se rechaza. Se niega sin escribir nada, pero el mensaje dice que la ruta no es UTF-8, y eso es falso. El arreglo bueno es comprobar los bytes crudos.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `tareas/00-planificadas/TASK-187/tarea.md`
- Los informes de las rondas 1 y 2
- `git/puerto.rs` (`texto_de`) y `git/mod.rs` (`exigir`)

## Reproduccion

Clon propio en 6b50f666 (ya borrado):

- `--lib historia`: 6
- `--lib entradas_de_arbol`: 1
- `--lib` entera: 725 passed, 2 ignored
- fmt y clippy de tc2: limpios
- Sonda de R2-1: confirmada
- Mutantes: 5 de 5 muertos
