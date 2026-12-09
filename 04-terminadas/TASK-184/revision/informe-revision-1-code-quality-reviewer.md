# Informe de revision — TASK-184 (ronda 1)

- Commit revisado: d6cc83534abb9ad26a672255d065bf69d00e07fc
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | docs/guia.md:74 | plan |
| MEN-1b | MENOR | abierto | docs/guia.en.md:73 | plan |
| MEN-2 | MENOR | abierto | crates/tc2/tests/referencia.rs:219 | implementacion |

Sin CRITICO ni IMPORTANTE. La rama cumple los dos criterios de aceptacion.

(MEN-1b lo anade quien orquesta al volcar el informe: es el mismo MEN-1, que la revisora situa en las dos guias, `docs/guia.md:74` y `docs/guia.en.md:73`; va en dos filas porque la tabla admite un fichero por fila.)

### MEN-1 — La guia manda escribir `resultado.md` en la raiz del repo

- Donde: `docs/guia.md:74` y `docs/guia.en.md:73`; el ejemplo usa `resultado.md` relativo a la raiz.
- `orden_resultado` resuelve el fichero con `e.dir.join(fichero)` y la guia dice que se lanza desde la raiz: quien la sigue deja un `resultado.md` sin seguimiento en el arbol de trabajo. El CLAUDE.md del proyecto pide que los ficheros que se pasan a una orden vivan fuera del repo.
- No ejecutado: es lectura de la guia y de `paso_resultado`.
- Impacto: un `tc2 guardar` o `git add .` posterior puede subirlo por error.
- Sugerencia: una ruta fuera del repo en el ejemplo, o decir que se borre despues.

### MEN-2 — Literal con salto de linea real dentro de la asercion

- Donde: `crates/tc2/tests/referencia.rs:219`; el `contains(...)` lleva un literal de varias lineas con un salto de linea real para casar `\ntc2 resultado TASK-001 `.
- Funciona (con `eol=lf` el literal es `\n` y la guia en Windows tambien lo contiene), pero es fragil y poco legible.
- Sugerencia: `"\ntc2 resultado TASK-001 "` en una sola linea.

### Verificacion empirica

- `cargo fmt --check` limpio; `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos; `cargo test -p tc2` completo con codigo 0 (el filtro de salida oculto el recuento).
- Tests de la tarea en verde: los 2 unitarios de `ciclo::resultado`, `terminar.rs` 13 de 13, `referencia.rs` 6 de 6.
- Mutaciones: sin la guarda `en-revision` y con `### ` en vez de `## ` en `seccion-dentro`: las dos muertas.
- `grep "git -C tareas"` fuera de `tareas/`: nada.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- El codigo bajo revision (`ciclo/*.rs`, `lib.rs`, `plan/mod.rs`, el catalogo, `tests/terminar.rs`, `tests/referencia.rs`): la parte asignada era documentacion y la tarea exige reproducir.
- `config/claves.rs` y `estado/dueno.rs`: si la orden debia registrarse ahi (no hacia falta).
- `.gitattributes` y `git ls-files --eol`: portabilidad de finales de linea (MEN-2).
- `skills/task-workflow/revision.md` del plugin.

## Estado de los hallazgos

- MEN-1, corregido en 20679a7e: las dos guias escriben el resultado en `../resultado.md`, fuera del repo, y lo dicen; el test de las guias lo fija.
- MEN-1b, corregido en 20679a7e: lo mismo en la guia inglesa.
- MEN-2, corregido en 20679a7e: la asercion usa un literal de una linea con el salto escapado.
