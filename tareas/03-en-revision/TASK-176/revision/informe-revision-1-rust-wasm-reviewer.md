# Informe de revision — TASK-176 (ronda 1)

- Commit revisado: 0cb3f67854fc1053c8ba55b3a5b205788afd7540
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/regla4d/alcance.rs:58 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/regla4d/alcance.rs:35 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/git/diff.rs:116 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/regla4d/alcance.rs:80 | implementacion |

Veredicto del revisor: aprobada-con-correcciones. Se registra `cambios-solicitados` para que una ronda 2 verifique la correccion del IMPORTANTE.

**IMP-1 (H1): carpeta citada sin `/` final.** `casa` solo trataba como carpeta la cita acabada en `/`. Reproduccion: `desviadas(["crates/tc2/src/regla4d/alcance.rs"], ["crates/tc2/src/regla4d"])` devuelve el fichero. Los planes terminados citan carpetas asi (`crates/tc2/src`, `docs/adr`, `.github/workflows`...): ruido sistematico de `desviacion:`.

**MEN-1 (H2): heuristica de `rutas_del_plan`.**
- `a/b.rs#L10`, los globs (`src/*.rs`) y las barras invertidas se aceptaban como rutas que no casan nunca.
- `v1.2` contaba como ruta y suprimia `plan-sin-rutas`.
- Un acento grave suelto desplaza la paridad del troceo.

**MEN-2 (H3): renombrado en `numstat` sin test.** Quitar `--no-renames` de `avisos_4d` deja la suite en verde, y la rama del renombrado de `git::numstat` no tenia test. El revisor comprobo con git real que el formato coincide.

**MEN-3 (H4): `duracion_estimada` estricta.** `75min`, la vineta o `1.5 min` dan `None` y el umbral de 600. La plantilla y todos los planes usan `Duracion estimada: N min`.

Reproduccion del revisor: clon propio, `--lib alcance` 4/4, `--test revision` 10/10, `--test git_ciclo` 2/2, fmt y clippy limpios. 15 mutantes sobre `alcance.rs` muertos; `if t.plan_aprobado` por `if true` muerto; quitar `--no-renames` sobrevive (MEN-2).

## Regla 4D

- Duplicacion: cumple (la extraccion de `numstat` quita duplicacion)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `task-workflow/revision.md` del plugin (solo comprobar que existe).
- `plan-final.md` de las tareas (con grep): formatos reales de rutas y duracion, origen de IMP-1 y MEN-3.
- `crates/tc2/tests/git_ciclo.rs`: cobertura de `diff-tarea` (origen de MEN-2).
- `crates/tc2/src/plan/plantillas.rs` y `plan/aprobar.rs` (con grep): la linea `Duracion estimada: N min`.

## Estado de los hallazgos

- IMP-1, corregido en 5498a328: `casa` trata toda cita como carpeta posible (`<cita>/` al principio o `/<cita>/` dentro). Test `carpeta_citada_sin_barra_final`, con el caso de prefijo suelto que no debe casar; el mutante que quita la carpeta al principio muere.
- MEN-1, corregido en 5498a328: corta en `:` y en `#`, descarta `*` y `\`, y exige una letra en la extension (`1.5` y `v1.2` ya no son rutas). Los tres mutantes mueren. El acento grave suelto se acepta: un aviso de mas o de menos, nunca un rechazo.
- MEN-2, corregido en 5498a328: `numstat_de_un_renombrado_con_y_sin_no_renames` en `tests/git_ciclo.rs`, con git real y una ruta con espacio. Sin `--no-renames`, una fila con lo cambiado; con el, la vieja borrada y la nueva entera. El mutante que toma la ruta vieja muere. El literal `--no-renames` de `avisos_4d` sigue sin mutante propio; el test documenta que cambia la cuenta.
- MEN-3, aceptado: la plantilla fija el formato y todos los planes lo cumplen; sin duracion legible se usa 600, como decidio Carlos.
