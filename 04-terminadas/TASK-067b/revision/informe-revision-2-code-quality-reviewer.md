# Informe de revision — TASK-067b (ronda 2)

- Commit revisado: e4c9f78eeabbff1357ca5ebda099c23b45b0f20b
- Revisor: code-quality-reviewer (verificacion acotada de la ronda 2, clon propio)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H-1 | IMPORTANTE | corregido | crates/tc2/tests/seguridad.rs (SEG-08), crates/tc2/tests/fixtures/inyeccion/casos.json (SEG-08), docs/adr/F1-8-seguridad-modelo-de-amenazas.md (adenda F9-5) | implementacion |

Sin hallazgos nuevos CRITICO ni IMPORTANTE en el diff de esta ronda. El commit HEAD de la rama es `ef35c3f2`; entre `e4c9f78e` y `ef35c3f2` no hay cambios en `crates/` ni en `docs/` (solo la carpeta de la peticion), asi que el codigo revisado es el de `e4c9f78e`.

### H-1 — SEG-08 prometia `revisoras` y `tope_rondas` y no los comprobaba (corregido)

- Donde: `crates/tc2/tests/seguridad.rs:297-345` (SEG-08); `crates/tc2/tests/fixtures/inyeccion/casos.json:271-278`; adenda F9-5 en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`.
- Que pasaba (ronda 1): la base de SEG-08 no traia ningun endurecimiento que `revisoras` leyera, asi que una lectura de la config del PR no dejaba rastro en esa orden. La fila de la adenda prometia `revisoras`.
- Estado en esta ronda: corregido. La base ahora trae `seleccion.dominios_extra` (`casos.json:275`), el PR lo quita junto con `rutas_carril` y `revisoras_extra` (`casos.json:276`), y el test compara `carril`, `revisoras` y `plan` contra la base (`seguridad.rs:334-344`). La adenda dice ahora con precision que `tope_rondas` no lo ejecuta SEG-08 (queda en «lo no comprobado»).
- Reproduccion de la verificacion: se hizo un mutante en `crates/tc2/src/config/mod.rs`, `de_base` leyendo el `.taskcode/config.yml` del arbol de trabajo en lugar de `origin/develop`. Resultado: `cargo test -p tc2 --test seguridad la_config_relajada` sale en rojo en `seguridad.rs:342` (`carril` pasa de `riesgo-alto` a `funcionalidad`). El mutante se revirtio con `git checkout` en el clon.
- Limite de la verificacion: el mutante falla primero en la aserción de `carril`, asi que en esta ronda no he aislado la deteccion de `revisoras` ni de `plan` por separado. La ronda 1 informo de que la mutacion de `revisoras` dejaba rojo tras la correccion; no lo he repetido.

## Verificacion ejecutada

- Suite pedida: `cargo test -p tc2 --test seguridad --test terminar --test inyeccion` sobre `ef35c3f2` (clon fresco, `CARGO_TARGET_DIR` dentro del clon). Resultado: 25 tests en verde, 3 suites, codigo de salida 0. El resumen llega filtrado por el proxy `rtk`; no he visto la salida completa por suite.
- Adenda F9-5 frente al codigo:
  - Fila SEG-04: coincide con `seguridad.rs:243-258`. `verificar --perfil rapida` debe salir con codigo distinto de 0 y nombrar `comando_sincronizacion`.
  - Fila SEG-08: coincide con el catalogo (`casos.json:271-278`) y con el test.
  - Fila SEG-09 y su test: coinciden con `terminar.rs:277-336`.
  - Mutaciones listadas en la adenda: `puertas::evaluar` sin exigir la aprobacion, comprobado en esta ronda (ver abajo). `carril` leyendo el arbol, comprobado. `revisoras` y `plan`, no repetido.
- Discriminacion de `falta=aprobacion` (`terminar.rs:331-332`): mutante en `crates/tc2/src/plataforma/puertas.rs:94` (`if false && l.aprobaciones < 1`). El test `una_aprobacion_falsificada_no_mergea` sale en rojo en `terminar.rs:331` (se obtiene `ok` donde se espera `esperando`). Por tanto la aserción sí discrimina la puerta que dice probar. El mutante se revirtio en el clon.

## Notas (no son hallazgos de la ronda)

- SEG-09 sigue sin probar que `finish` ignore la rama de estado. La adenda ya lo declara (`docs/adr/F1-8-seguridad-modelo-de-amenazas.md`, «Lo que no se ha comprobado»). El doble de la plataforma recibe las puertas ya evaluadas (`puertas::evaluar`), asi que el test cubre la puerta, no la lectura de `plan_aprobado` de la rama de estado. No abro hallazgo porque es el alcance que la adenda declara.
- El test SEG-09 tampoco pasa por el conteo real de aprobaciones de los adaptadores (`plataforma/github.rs:899-907`, `plataforma/gitlab.rs:897-905`), porque el doble sustituye `Lecturas`. No lo he revisado en esta ronda.

## Regla 4D

- Duplicacion: cumple (sin candidatos nuevos en el diff de la ronda).
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: H-1 (corregido; verificado en `carril`, ver arriba).

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/seguridad.rs` (lineas 236-345): es el fichero de tests de H-1, necesario para verificar la correccion.
- `crates/tc2/src/plataforma/puertas.rs` (funcion `evaluar`) y `crates/tc2/src/config/mod.rs` (funcion `de_base`): para construir los dos mutantes de la verificacion.
- `tareas/03-en-revision/TASK-067b/revision/informe-revision-1-code-quality-reviewer.md`: para recuperar el texto de H-1 de la ronda 1.
- Busquedas por nombre con Grep en `crates/tc2/src` y `crates/tc2/tests` (SEG-04, SEG-08, `dominios_extra`, `del_arbol`, `aprobaciones`): para localizar los puntos de los mutantes.
- `revision.md` y la skill `code-quality-reviewer`: lectura obligatoria de la skill, no del diff.
