# Informe de revision — TASK-217b (ronda 1)

- Commit revisado: 2ef32f245f3b239f45b59072aa79acdfc126f919
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio en 60fcecce, ya borrado)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MENOR-1 | MENOR | aceptado | crates/tc2/src/progreso/mod.rs:218 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Los dos criterios se cumplen.

### MENOR-1 — Status line vacia en un proyecto de formato 2 con `--separate-git-dir` o submodulo

`sin_formato_2` busca la config en `comun.join("..")`; cuando el `.git` es un fichero `gitdir:` sin `commondir` (`--separate-git-dir`, submodulo), `buscar` (mod.rs:103-104) toma como `comun` una carpeta fuera del arbol de trabajo y la linea sale vacia. Reproducido con el binario: `git init --separate-git-dir <t>/gitdir .` + `.taskcode/config.yml` de formato 2 → `tc2 estado --stdin` imprime linea vacia; con `git init` normal, `tc2 · sin tarea en curso`.

Resolucion: aceptado (ciclo corto). Caso raro, sin perdida de datos: solo calla la status line; tc2 no usa `--separate-git-dir` ni submodulos en los proyectos de Carlos. Queda como limite en el `## Resultado`.

### Contraste

- Desviacion `comun.join("..")` en vez de `parent()`: correcta; mutada a `parent()` fallan `calla_fuera_del_formato_2` y `principal_y_worktree`.
- Fixtures existentes pasadas a formato 2: no debilitan lo que probaban (aserciones sin tocar).
- `config_en` en `tests/progreso.rs` si se usa (lineas 378, 655, 666, 705); clippy limpio.

### Reproduccion

- `cargo clippy -p tc2 --all-targets -- -D warnings`: limpio.
- `cargo test -p tc2 --lib -- progreso`: 33 ok; `--test ciclo` 26/26, `--test plugin` 4/4, `--test progreso` 14/14.
- Mutaciones en rojo: puerta desactivada, `parent()`, sin config no calla, cualquier error calla.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el control positivo de `el_plugin_no_declara_hooks` solo prueba su helper; sin severidad)

## Lecturas fuera del contexto permitido

- `skills/task-workflow/revision.md`; `progreso/mod.rs` (`buscar`, 88-112) y `config/mod.rs` (`leer`, 492-538), para MENOR-1.
