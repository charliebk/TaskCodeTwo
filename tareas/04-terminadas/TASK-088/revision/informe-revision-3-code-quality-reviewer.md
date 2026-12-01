# Informe de revision — TASK-088 (ronda 3)

- Commit revisado: aca2edab4ffe43d01a2a409bc5033624bdeae4e4
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:205 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos (ni CRITICO ni IMPORTANTE introducidos por la correccion de f9a5a890).

### Verificacion de IMP-1 (corregido)

Clon nuevo de la rama en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-088-r3-calidad`, `CARGO_TARGET_DIR` dentro de esa carpeta.

- Base: `cargo test -p tc2 --lib -- lote` = 15 ok, 0 fallos (EXIT 0). Incluye `lote::tests::que_progreso_tras_cada_paso` ok.
- Mutante: se quita `Resultado::Esperando` de `en_marcha` (`que_progreso`, lote/mod.rs:205-208). Resultado: `que_progreso_tras_cada_paso` FAILED (panic en lote/mod.rs:696), 14 ok, 1 fallido, EXIT 101. El test discrimina la correccion.
- Traza de codigo: `tarea()` devuelve `Esperando` con `accion=continuar` cuando auto delega o espera el check (`tras_auto` -> `Seguir`), y ahora `que_progreso` lo trata como paso en marcha y escribe el progreso si falta el fichero. Confirmado por lectura de `tarea()`, `tras_auto` y `Resultado` (contrato.rs).
- No ejecutado de extremo a extremo (`--test lote` queda fuera por coste, como pide la peticion). La reproduccion de ronda 2 (lote de 2 tareas, `parar` + reanudacion con `Esperando`) sigue sin ejecutarse de punta a punta: la evidencia es unitaria mas traza.

Linter y suite entera: no ejecutados en esta ronda (alcance acotado a `lote`).

## Notas (no tabla)

1. **IMP-2 de la ronda 2 (cableado de `con_progreso` sin test) no se ha verificado en esta ronda.** El orquestador lo marco como falso positivo porque lo cubre el E2E T3, que yo no he ejecutado. `cargo test --lib -- lote` no cubre ese cableado. Si la decision de aceptarlo se mantiene, el autor debe dejar constancia de que T3 se ejecuto y mato los mutantes M3/M4 (borrado en `parar`, escritura en `integrar`); si no, el veredicto pasa a `cambios-solicitados`.
2. **Desviacion del plan.** `planificacion/plan-final.md:25` dice que el progreso se escribe solo tras `crear-rama-lote`, `reservar` e `integrar` correctos. La correccion escribe tambien en cualquier paso en marcha (`ok`, `sin-cambios`, `esperando`) cuando el fichero falta. Es coherente con el reintento que promete el ADR F1-17, pero el plan no lo recoge: conviene anotarlo en el ADR o en el plan.
3. **Hipotesis no verificada.** Un `Err` sin `etapa` con resultado `Esperando` (p. ej. devuelto por `final_()` o `escribir()`) entra en el brazo `_` y puede escribir el progreso si el fichero falta. No he construido el caso. Es MENOR si ocurre, porque el dato escrito es el correcto desde el diario.
4. **Commit.** La peticion nombra `aca2edab` como HEAD. El HEAD actual de la rama es `96369158`, que solo anade el fichero de peticion; el codigo es identico.
5. **MEN-3 de la ronda 2** (aviso de antiguedad en `progreso/lote.rs:244`) no se ha vuelto a mirar: la ronda 2 lo acepto y queda fuera de esta verificacion.

## Regla 4D

- Duplicacion: cumple. La regla `en_marcha` y el brazo de escritura tienen cada uno una sola decision; no hay copias.
- Desviacion: cumple.
- Diluvio: cumple. Se mantiene una funcion pura de cuatro lineas de logica.
- Disfraz: cumple. El test nuevo asevera el `QueProgreso` concreto para cada caso y el mutante lo pone rojo.

## Lecturas fuera del contexto permitido

- crates/tc2/src/contrato.rs (enum `Resultado`): para confirmar los valores y el significado de `Esperando` y `SinCambios`.
- crates/tc2/src/lote/paso.rs (`tras_auto`, lineas 80-98): para confirmar que `accion=continuar` pasa como `Seguir` con cualquier resultado.
- crates/tc2/src/lote/mod.rs (`tarea`, `integrar`, `final_`, `con_progreso`, `escribir_progreso`): para trazar las etapas que emiten cada resultado.
- tareas/03-en-revision/TASK-088/planificacion/plan-final.md (linea 25): para la desviacion de la nota 2.
- crates/tc2/src/progreso/mod.rs (`hay_lote`): para confirmar que solo comprueba la presencia del fichero.
