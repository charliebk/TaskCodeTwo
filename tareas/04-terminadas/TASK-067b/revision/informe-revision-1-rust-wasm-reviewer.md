# Informe de revision — TASK-067b (ronda 1)

- Commit revisado: b49a8e6036be2060c85f73c707378540e835c044
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | IMPORTANTE | corregido | crates/tc2/tests/seguridad.rs, casos.json | implementacion |
| H2 | MENOR | aceptado | crates/tc2/tests/terminar.rs | implementacion |
| H3 | MENOR | corregido | tareas/.../TASK-067b/tarea.md (criterio 2) | especificacion |

### H1 — SEG-08 no discrimina en `revisoras`
`revisoras` solo lee de la config lo que usa `dominios_de` (`seleccion.dominios_extra`), y el fixture solo variaba `revisoras_extra`, que no tiene consumidor. Mutacion del revisor (`orden.rs:481` leyendo `del_arbol`): sigue verde.
Correccion: la base de SEG-08 declara `seleccion.dominios_extra` (`puertas-seguridad` con `docs/**`) y el PR no; la misma mutacion da rojo (reglas `S11` y aviso `dominio-sin-revisora` solo con la config del PR). Adenda e invariante actualizadas.

### H2 — el estado falsificado de SEG-09 es decorativo
El doble devuelve las puertas ya evaluadas; quitar la falsificacion no cambia el resultado. Aceptado: el test prueba que `finish` sigue a la plataforma y que la falsificacion queda escrita sin efecto; se anota en la adenda como no comprobado («si `finish` leyera `plan_aprobado`, este test no lo veria»). La asercion pasa a `falta=aprobacion` exacta.

### H3 — criterio 2 «sale rechazada»
El comportamiento correcto es `esperando falta=aprobacion` (la falta de aprobacion es una espera de persona). Corregido el texto del criterio.

## Reproduccion
Clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-067b-rev-rust`, borrado. `cargo test -p tc2 --test seguridad --test terminar --test inyeccion` verde; mutacion `finish` mergeando con `Esperando`: rojo; mutacion `revisoras` con `del_arbol`: verde (H1). Sin E2E de red.

## Regla 4D
- Duplicacion: sin hallazgo.
- Desviacion: sin hallazgo.
- Diluvio: sin hallazgo.
- Disfraz: H1 y H2.
