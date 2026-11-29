# Informe de revision — TASK-120 (ronda 1)

- Commit revisado: 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/importar/mod.rs:225 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/importar/mod.rs:172 y docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md:534 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**Reproduccion.** Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-120-r1-calidad` (borrado al terminar), `CARGO_TARGET_DIR` propio.
`cargo test -p tc2 --lib -- importar alta::tests::new_con`: 16 ok. Binario `tc2` real contra remoto bare (fixture de `tests/comun`, test de exploracion solo en el clon):

- Sin cabecera, `plan-a.md` y luego el mismo contenido como `plan-b.md`: 1.º `creadas=2` con aviso de sprint 0 en stderr y codigo 0; 2.º `sin-cambios creadas=0 existentes=2` (tambien con `--simular --json`). C1/C2 bien.
- `descartar TASK-001` y luego `import` con `Dependencias: TASK-001, TASK-001, TASK-002`: codigo 0, stderr `aviso: se depende de tareas descartadas: TASK-001` (sin repetir); `new --dependencia TASK-001` igual. C4a bien de extremo a extremo.
- Externa inexistente: `import uso operacion=import motivo=referencia-inexistente linea=8 referencia=TASK-099`, con y sin `--json`. C4b bien.
- `TASK-009/tarea.md` roto en la rama de estado: `import` y `import --simular` dan `rechazada motivo=tarea-ilegible` (codigo 3) con la ruta; `new` sigue creando (TASK-010). C3 bien.
- Cabecera `\n\n--- \nlote:..\n--- ` se lee; `\n--- \nlote: cab` sin cierre da `cabecera-sin-cerrar linea=2`. C1 bien.
- Mutantes sobre lo nuevo: `creadas > 0` -> `>= 0` ROJO (`sprint_cero_sin_cabecera_ni_opcion_avisa`); quitar el dedupe de `alta::descartadas` ROJO (`dependencia_descartada_avisa`); quitar `&& !renombradas.contains(&t.id)` VERDE (MEN-1).

**MEN-1 — la exclusion de `renombradas` de las parecidas no tiene test.** Quitar `&& !renombradas.contains(&t.id)` del
`filter` de `fuera` deja verde `--lib -- importar alta::` (27 ok). Sin ella, un fichero renombrado con otra entrada nueva de titulo
parecido a la reconocida avisaria de «parecida» contra la tarea que es del mismo plan (solo un aviso en stderr). Coincide con el MEN-1
de rust-wasm-reviewer; basta una aserción de `parecidas` en `la_segunda_via_exige_titulo_y_solo_sin_cabecera`.

**MEN-2 — «titulo identico» es titulo plegado y la segunda via no deja rastro.** `parecido(..) == Some(Duplicado)` compara `plegar()`
(sin mayusculas, tildes ni signos; un titulo solo de signos pliega a vacio), no el texto exacto, pero el ADR (linea 534) y los
comentarios de `mod.rs`/`fichero.rs` dicen «identico»/«exacto». Y una entrada nueva de otro plan con la misma clave y titulo plegado
igual sale en `existentes=` sin crearse y sin ninguna señal de que se reconocio por la segunda via: reproducido con `otro-sprint.md`
(`### A1 Uno` con otro objetivo) tras importar `plan-a.md`: `sin-cambios creadas=0 existentes=1`. Es el riesgo que D2 = a acepto, asi
que no pide cambio de codigo; solo ajustar la redaccion del ADR a «titulo igual salvo mayusculas, tildes y signos» y, si se quiere,
dejar el caso en tarea futura (p. ej. decir en el aviso que la reconocio por clave y titulo).

## Regla 4D

- Duplicacion: cumple (la regla de la descartada vive en `alta::descartadas`, usada por `new` e `import`; `numero` se reutiliza con `pub(crate)`)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-1 (una proteccion nueva sin test que la discrimine; el resto de los tests nuevos se pusieron rojos con su mutante)

## Lecturas fuera del contexto permitido

- crates/tc2/src/importar/{mod,fichero}.rs, alta.rs, lib.rs, estado/tareas.rs, tarea/texto.rs y tests/comun/*: la peticion solo asigna el ADR a mi dominio, pero hacia falta el codigo para reproducir con el binario y mutar (encargo del orquestador); texto.rs para saber que significa `Duplicado`.

## Estado de los hallazgos (ronda 1)

- MEN-1 — corregido — asercion `p.parecidas.is_empty()` en `la_segunda_via_exige_titulo_y_solo_sin_cabecera` (`crates/tc2/src/importar/mod.rs`); quitar `&& !renombradas.contains(&t.id)` la pone ROJO.
- MEN-2 — corregido — redaccion «titulo plegado igual (sin mayusculas, tildes ni signos)» y riesgo aceptado (misma clave y titulo plegado de otro plan cuenta como existente sin señal) en la adenda F3-2 de `docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md` y en los comentarios de `crates/tc2/src/importar/mod.rs` y `crates/tc2/src/importar/fichero.rs`.
