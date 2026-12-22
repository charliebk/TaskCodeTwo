# Plan de TASK-248 = parte a de TASK-247

Esta tarea implementa SOLO la parte a del plan de TASK-247 (abajo, integro): la puerta de persona en `tc2 confiar` (criterio 1), con `lib.rs`, `confianza::orden`, el helper de identidad, `CONFIAR_SIN_PERSONA`, la migracion del arnes de tests y los tests C1. El aviso del hook (C2), la adenda F1-8 (C3) y la documentacion de `confiar` son la TASK-249.

Duracion estimada: 65 min (senales: ~6 ficheros de codigo: lib.rs, confianza/mod.rs, identidad.rs, plan/mod.rs, catalogo i18n, tests/comun/verificacion.rs y tests; 2 capas; 1 criterio; ~20 usos de confiar en tests que migrar)

## Decisiones tomadas (modo automatico, con lo recomendado)

- Helper: crear `identidad::exigir_persona` y migrar ya `plan/mod.rs:306` (`sin_persona`); `conexion.rs:236` y `credenciales.rs:274` quedan como seguimiento.
- Sin plataforma: rojo cerrado con motivo, nunca abierto.
- `VERSION_ALMACEN`: no se sube; las confianzas previas quedan como residuo (se documenta en la 249).
- Vigilante: nada interactivo ni firma; ninguna variable de escape en el binario.

---

## Enfoque propuesto
Duracion estimada (TASK-247 entera): 110 min (de la rama abierta al cierre con merge; senales: ~9 ficheros de codigo previstos (lib.rs, confianza/mod.rs, identidad.rs, ejecutar.rs, 2 catalogos i18n, 3 de tests) mas 4 de docs/ADR, 3 capas (CLI, identidad, hook), 3 criterios, ~20 usos de `confiar` en tests que hay que migrar)
1. (arquitectura) La puerta va en la raiz de composicion: `lib.rs:378-384` monta un cierre con `identidad::resolver` (como `transicion`, `lib.rs:749-773`) y `confianza::orden(args, persona)` lo llama tras validar argumentos y clave y antes de `confiar_en` (`mod.rs:346-361`); solo `Quien::Persona` pasa.
2. (arquitectura + riesgos) El arnes de tests deja de lanzar el binario sin TTY para confiar y llama a `tc2::confianza::confiar` en el proceso; ninguna variable de entorno de escape en el binario.
3. (arquitectura) `como_hook` sigue con codigo 0; mensaje propio `HOOK_CAMBIADA` que manda pedirselo a la persona; `CAMBIADA`/`NUNCA_CONFIADA` dejan de decir «ejecuta `tc2 confiar`».
4. Adenda «(TASK-247) quien puede volver a confiar» en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` (cierra el pendiente 1015-1016) y docs de `confiar` (`referencia.md`, `.en.md`, `ci/verificacion-reutilizable.md:522`).

## Reutilizacion (Regla 4D)
- `identidad::resolver` / `quien_ejecuta` — `identidad.rs:292-333`, `635-684`; uso actual en `lib.rs:749-773` (`approve`) — resolver quien lanza `confiar`, sin mecanismo nuevo (arquitectura).
- Contrato de rechazo `rechazada motivo=identidad rol=persona` (codigo 4, `cache=`, `cuenta=`) — `plan/mod.rs:306-317` — misma forma para `confiar` (arquitectura, riesgos).
- `APROBAR_SIN_PERSONA` — `i18n/catalogo/plan.rs:94` — molde de `CONFIAR_SIN_PERSONA` (arquitectura).
- Nuevo: `identidad::exigir_persona(e, op) -> Paso<()>` — arquitectura lo propone nuevo aunque la misma linea ya se construye en 3 sitios: `plan/mod.rs:306` (`sin_persona`), `plataforma/conexion.rs:236` (`exigir_persona`, mismo nombre), `plataforma/credenciales.rs:274` (`rol_no_valido`); crear un cuarto sin migrar ninguno es Duplicacion: ver decision 1.

## Desacuerdos entre roles, y como se resuelven
- Freno o garantia — arquitectura: «sube el liston pero no cierra A5» (llavero, TTY = persona) / riesgos: modo 1, la puerta es disfraz si el ADR no nombra cada salida: `cargo run -- confiar`, un `tc2.exe` anterior en el PATH, escribir a mano el JSON sin firmar del almacen (huella sha256 publica), el vigilante — gana riesgos — la adenda debe decir literalmente «freno al reflejo, no garantia frente a un agente hostil» y listar las cuatro vias ligadas a A5/RN-06; con solo A5 la garantia se lee falsa.
- Red y plataforma en `confiar` — arquitectura: aceptar la red como en `approve` (con TTY fetch + `GET /user`; sin TTY rechaza sin red) / riesgos: modo 7, sin `origin`, sin `personas.yml` o sin plataforma no se podra confiar nunca y `verificar` morira en silencio; «no vale fallar en abierto» — ganan los dos en su parte: mecanismo de arquitectura, restriccion de riesgos — sin plataforma `confiar` sale en rojo con su motivo (cerrado) y el hook lo hace visible; ninguna rama que confie sin persona. Lo que pierde la persona sin plataforma va a decision 2.
- `VERSION_ALMACEN` — arquitectura: «el almacen, `VERSION_ALMACEN` y la huella no cambian» / riesgos: modo 5, las confianzas ya escritas por un agente siguen valiendo; decidirlo en el ADR — no se decide aqui, va a decision 3 con recomendacion.
- Visibilidad de `cambiado` — arquitectura: mensaje `HOOK_CAMBIADA` por stderr; si Claude Code no muestra stderr de un `Stop` con 0, haria falta `systemMessage` en stdout / riesgos: modo 4, el criterio 2 puede «cumplirse» sin cambiar nada; verificarlo en una sesion real — gana el texto literal del criterio (stderr) mas la comprobacion de riesgos; `systemMessage` queda fuera salvo que la sesion real demuestre que stderr no se ve (decision 4).
- Vigilante — sin desacuerdo de fondo: arquitectura (`vigilante.ps1:27`, `45-48`, `approve ok` en el log) y riesgos (modo 6) coinciden en que la misma puerta que `approve` lo deja funcionar; riesgos exige ademas que no se anada nada interactivo ni firma mientras dure y que el ADR lo cite como excepcion temporal conocida — se adopta entero.
- Regla 4D de `exigir_persona` — arquitectura: crear nuevo y dejar unificar `approve` como seguimiento / riesgos: no lo trata — hueco, decision 1.

## Riesgos aceptados y que los contiene
- Agente que confia via `cargo run`, `tc2.exe` viejo o JSON a mano — riesgos (modo 1) — no se contiene en esta tarea; la adenda lo declara residuo ligado a A5/RN-06.
- Cualquier lanzador con consola real y token es «persona» — arquitectura — la adenda lo dice; el vigilante es la excepcion temporal conocida (riesgos, modo 6).
- Reutilizar `resolver` sin mirar el `Ok(Quien::Agente)` dejaria pasar al agente — riesgos (modo 2) — test unitario dedicado (pruebas C1-2).
- Un rechazo con TTY ya hizo fetch y movio referencias remotas — riesgos — aceptado (igual que `approve`).
- Sin red la persona tampoco puede confiar (`sinred`) — riesgos — aceptado y documentado en la entrada de `confiar`.
- `confiar` del vigilante a la vez que `verificar --hook`: gana la ultima escritura atomica — riesgos — no es nuevo; aceptado.
- Suposicion no verificada: Claude Code no ensena el stderr de un hook `Stop` con salida 0 fuera del modo detallado — arquitectura y riesgos — probarlo en una sesion real antes de cerrar.
- Suposicion no verificada: `is_terminal()` es verdadero en la consola del vigilante — riesgos (arquitectura lo infiere de `approve ok` en el log, que es indicio, no prueba de `confiar`) — lanzar `confiar` desde el vigilante tras el cambio.
- Suposicion no verificada: «sin bloquear el commit» se refiere al hook `Stop` (no hay `pre-commit` que lance `verificar`) y ningun skill o plugin manda al agente lanzar `tc2 confiar` — arquitectura — buscar en skills/plugins.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio):
- C1: binario sin TTY `tc2 confiar verificacion.comando` sale con 4 y `rechazada motivo=identidad rol=persona`, y el fichero del almacen no existe o queda identico byte a byte — repo temporal con almacen en tmp — quitar la llamada a la puerta en `lib.rs` — arquitectura, riesgos.
- C1: unidad de la puerta con un doble que devuelve `Ok(Quien::Agente)` rechaza y no llama a `confiar_en` — `confianza::orden` con cierre inyectado — aceptar `Ok(_)` en vez de `Ok(Persona)` — riesgos (modo 2).
- C1: sin plataforma (repo sin `origin`) `confiar` sale en rojo con su motivo y no escribe el almacen — repo temporal sin remoto — rama que confie cuando falla la resolucion — riesgos (modo 7).
- C2: `verificar --hook` con confianza `cambiado` sale con 0 y stderr trae `HOOK_CAMBIADA` con el motivo y la indicacion de pedirselo a la persona, sin «ejecuta `tc2 confiar`» — almacen con huella antigua — cambiar el 0 por 2 o volver al texto `CAMBIADA` — arquitectura, riesgos.
- C2: `nunca` y `cambiado` producen mensajes distintos — almacen vacio frente a huella antigua — unificar ambos en el mismo mensaje — arquitectura.
- C3: la adenda TASK-247 existe en F1-8 con alternativas, decision, motivo, el residuo A5 y las cuatro vias del modo 1 — revision del ADR por el revisor — borrar la lista de vias — riesgos.
- No regresion: los ~18 usos de `tests/verificar.rs` y SEG-10/SEG-12 de `tests/seguridad.rs` pasan con el arnes migrado a `tc2::confianza::confiar` (`tests/comun/verificacion.rs:189-193`) — arquitectura, riesgos.

## Troceo
### Parte a: puerta de persona en `tc2 confiar` (C1, ~65 min)
- `lib.rs`, `confianza::orden`, helper de identidad (decision 1), `CONFIAR_SIN_PERSONA`, migracion del arnes y tests C1.
### Parte b: aviso del hook y adenda del ADR (C2 y C3, ~45 min)
- `HOOK_CAMBIADA`, reescritura de `CAMBIADA`/`NUNCA_CONFIADA`, tests C2, adenda F1-8, docs de `confiar`, comprobacion en sesion real y en el vigilante. Depende de a (la adenda describe la puerta construida).

## Lo que necesita decision de una persona
- Regla 4D del helper: crear `identidad::exigir_persona` y migrar ya `plan/mod.rs:306` (`sin_persona`), o dejarlo como seguimiento (arquitectura) — recomendado: crear el helper y migrar `sin_persona` en la parte a; `conexion.rs:236` y `credenciales.rs:274` como seguimiento con tarea propia — es un cambio de alcance que ningun rol propuso.
- Sin plataforma (sin `origin`, `personas.yml` o API) — recomendado: rojo cerrado con motivo, nunca abierto, documentado en la adenda (riesgos, modo 7) — decide si un repo sin plataforma queda sin `verificar` hasta configurarla.
- `VERSION_ALMACEN` — recomendado: no subirla y declarar en la adenda las confianzas previas como residuo; motivo con datos de los roles: el vigilante (riesgos, modo 6; log con `confiar ok`) volveria a confiar solo, asi que la subida forzaria trabajo sin dar garantia — irreversible en el almacen de cada persona si se sube.
- Canal de visibilidad: stderr (texto del criterio) y, si la sesion real demuestra que no se ve, abrir seguimiento para `systemMessage` — recomendado: eso — ademas, este plan no vale hasta que una persona lo apruebe con `tc2 approve`.
