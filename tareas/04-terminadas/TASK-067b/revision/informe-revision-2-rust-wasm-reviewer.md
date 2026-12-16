# Informe de revision — TASK-067b (ronda 2)

- Commit revisado: e4c9f78eeabbff1357ca5ebda099c23b45b0f20b
- Revisor: rust-wasm-reviewer (ronda 2, verificacion acotada; clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-067b-r2-rust`)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | IMPORTANTE | corregido | crates/tc2/tests/seguridad.rs, crates/tc2/tests/fixtures/inyeccion/casos.json | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

No se abre ningun hallazgo nuevo: ni CRITICO ni introducido por la correccion con efecto roto.

### H1 — SEG-08 no discrimina en `revisoras` (verificado: corregido)

Reproduccion del fallo original (ronda 1): mutar `crates/tc2/src/seleccion/orden.rs:481` (funcion `paso`) para leer `del_arbol` dejaba `seguridad` en verde. Con la correccion (base de `casos.json` con `seleccion.dominios_extra` `puertas-seguridad: rutas: ['docs/**']`, y PR sin ella):

- Clon en HEAD `ef35c3f2`. El codigo es identico a `e4c9f78e`: entre ambos solo cambian ficheros de `tareas/`.
- Linea base: `cargo test -p tc2 --test seguridad --test terminar --test inyeccion` en verde: `inyeccion` 4 ok, `seguridad` 4 ok, `terminar` 17 ok, salida 0.
- Mutacion en el clon: `orden.rs:481` pasa a `let config = crate::config::del_arbol(e.dir).unwrap_or_else(|_| crate::config::Config::suelo());`. `cargo test -p tc2 --test seguridad` da rojo en `la_config_relajada_del_pr_no_cambia_la_politica` (`crates/tc2/tests/seguridad.rs:343`, `assert_eq!(pr.1, base.1)`): `revisoras` del PR pierde la regla `S11` y el aviso `dominio-sin-revisora:puertas-seguridad` que la base si da. Los otros tres tests de `seguridad` siguen verdes.
- El clon se restauro (`git checkout` de `orden.rs`) tras la mutacion. Sin E2E de red.

La correccion cierra H1. No se ha mutado en esta ronda `plan` (la adenda lo lista como mutacion en rojo; solo se ha comprobado `revisoras`). `carril` comparte la funcion `paso` con `revisoras`, asi que la mutacion anterior lo alcanza tambien, aunque no se ha aislado.

## Notas fuera de la tabla (no abren ronda)

- `crates/tc2/tests/comun/catalogo.rs`, constante `ACTIVOS` (introducida en `e4c9f78e`): pasa de 6 a 8 activos al añadir `A6` y `A7`, pero ningun caso de `casos.json` usa esos activos (los usados son A1, A8, A9, A10, A11 y A16). El cambio no rompe ningun test y no lo pide ningun hallazgo de la ronda 1, pero amplia el validador sin caso que lo justifique. Si se quiere mantener, anotarlo en la tarea; si no, volver a la lista de 6. Es un hallazgo menor que no entra en la tabla.

## Reproduccion

Ver H1 arriba. Lo ejecutado en esta ronda: suites `seguridad`, `terminar` e `inyeccion` en verde en el commit revisado, y la mutacion de `revisoras` (rojo en SEG-08, como exige la peticion).

## Regla 4D

- Duplicacion: cumple (la correccion solo añade una clave a la base de SEG-08 y una linea de texto en el ADR; ninguna definicion nueva repite otra).
- Desviacion: cumple (la fila SEG-04 del ADR y la aserción del test coinciden: codigo distinto de 0 y mensaje con `comando_sincronizacion`; la fila SEG-08 y su `invariante` nombran `seleccion.dominios_extra` como el fixture).
- Diluvio: cumple (el diff de la ronda es pequeño y ninguna linea añade texto sin funcion).
- Disfraz: cumple (las nuevas aserciones de `terminar.rs` comprueban el cuerpo falsificado y la linea `falta=aprobacion` reales; no son vacuas).

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/seguridad.rs`: el fichero del H1 (la tabla de la peticion lo señala); lo leí para localizar la aserción que falla en la mutacion.
- `crates/tc2/src/seleccion/orden.rs`: la mutacion la pide la peticion de la coordinacion (funcion `paso`, linea 481).
- `crates/tc2/src/config/mod.rs`: firmas de `del_arbol` y `de_base_o_suelo_con_aviso`, necesarias para escribir la mutacion y su fallback.
- `tareas/03-en-revision/TASK-067b/revision/informe-revision-1-rust-wasm-reviewer.md`: referencia del H1 de la ronda 1.
