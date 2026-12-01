# Informe de revision — TASK-088 (ronda 1)

- Commit revisado: 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:343 | plan |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:343 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/progreso/lote.rs:107 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/progreso/lote.rs:208 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Puerta y suite (en un clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-088-r1-calidad`, `CARGO_TARGET_DIR` propio, rama en 84e93d49 + peticion):
`cargo test -p tc2 --lib -- progreso estimacion lote` = 60 ok, 0 fallos, 1 ignorado;
`cargo test -p tc2 --test lote` = 3 ok (422 s; el E2E de cinco tareas tarda unos 7 min en esta maquina).
No he corrido linter ni la suite entera (la peticion no trae verificacion de la ronda): solo lo que el encargo pedia.

### IMP-1 — Tras parar y reanudar, el lote no vuelve a verse hasta la siguiente reserva o integracion

`con_progreso` solo escribe en las etapas `crear-rama-lote`, `reservar` e `integrar`
(`lote/mod.rs:343-347`); en `tarea` cae en `_ => true`. Pero cualquier `parar`
borra el fichero (`:347`), y reanudar un lote parado es el caso normal de
recuperacion (tope de rondas, `sin-verde`, interferencia...). Al reanudar, el paso que
toca es `Paso::Tarea` (la tarea ya esta reservada), asi que nada reescribe el fichero:
la status line y `status --seguir` dejan de mostrar el lote durante **toda la tarea en
curso** (horas), justo cuando se mira. Lo mismo si una escritura anterior dio
`progreso=no-escrito`: no se reintenta hasta el siguiente cambio de recuentos.
Rompe el criterio 1 («se ve cuantas faltan y cuando acabara») en el caso de reanudar.

Reproduccion (test temporal en el clon, no commiteado): lote de 2 tareas, `correr(.., Some("reservar"))`,
`linea_en` = `lote noche: tarea 1 de 2 · faltan 2 · fin: sin estimacion`; se borra con
`progreso::quitar_lote` (lo que hace un `parar`); un solo `correr(&p, 1, None)` (paso `etapa=tarea`);
`linea_en` = `tc2 · sin tarea en curso`. El `assert!(despues.contains("lote noche"))` falla.

Correccion minima sugerida: en `con_progreso`, si la etapa es `tarea` (o cualquier paso
`ok` que no sea `parar`/`final`/`fin`) y no existe el fichero del lote, escribirlo (una
comprobacion `lote::leer(...).is_none()`), con el mismo `escribir_progreso`. Es un cambio
de pocas lineas y no abre el O(N) del historico en cada paso de `auto` (solo cuando falta).

### IMP-2 — Dos protecciones nuevas y el camino de error sin ningun test que se ponga rojo al quitarlas

Mutacion en el clon, `lote/mod.rs`: se quita `"integrar"` del brazo de escritura
(`"crear-rama-lote" | "reservar" if ok`) **y** `"parar"` del de borrado
(`"final" | "fin"`). Resultado: `cargo test -p tc2 --test lote -- lote_de_cinco nunca_integra`
= **2 ok, 0 fallos** (404 s). Es decir:

- **Borrar en `parar`** (decision 3 del plan, escrita en la adenda del ADR) no lo comprueba
  nadie: T3 solo mira el borrado tras `final`; `nunca_integra_en_rojo_ni_sobre_ajeno` hace
  `parar` pero no mira el fichero. Sin esa linea, un lote parado deja el tramo (y el
  «tarea 3 de 5») en la status line para siempre.
- **Escribir en `integrar`** (y el `recien` que cuenta la que se acaba de integrar) tampoco:
  T3 mira solo despues de `reservar`, que reescribe el fichero con los recuentos buenos. Entre
  la ultima `integrar` y `final` la linea diria «tarea 5 de 5 · faltan 1» en vez de «5 de 5 integradas»,
  y ningun test lo veria.
- **`progreso=no-escrito`** (`:355`, `escribir_lote_en`/`quitar_lote` fallan): no hay test que fuerce
  el fallo; ninguna prueba del lote contiene la cadena. Un mutante `if hecho { i } else { i }` quedaria
  verde (no ejecutado: es obvio por busqueda, ningun `tests/` ni `#[cfg(test)]` de `lote` la menciona).

Las mutaciones de T1, T2, T4, T5 y T6 si se detectan (abajo). Correccion: una prueba unitaria o E2E
corta por rama de `con_progreso` (parar borra, integrar escribe con la integrada contada, fallo da
`progreso=no-escrito`); el E2E de cinco tareas es demasiado caro (7 min) para repetirlo: basta
extraer el calculo de lo que toca hacer (etapa + resultado -> escribir | borrar | nada) a una funcion
pura y probarla.

### MEN-1 — `ProgresoLote::json` es `Progreso::json` copiado (4D, duplicacion)

Cuerpo identico al 100 % (`serde_json::to_vec` + `\n`) en `progreso/lote.rs:107` y `progreso/fichero.rs:101`.
Evaluado: la decision comun es «formato en disco de los ficheros de progreso», pero cada fichero tiene su
propio lector y no hay incoherencia demostrable al tocar una copia; los otros candidatos (`leer`,
`escribir`, `borrar`, `valido`, `escribir_lote_en`/`quitar_lote` frente a `escribir_en`/`quitar`)
reusan `con_tope`, `LIMITE`, `escritura::atomica` y `rama_de_lote_valida` y solo repiten el patron de
tres lineas con un fichero distinto. Por eso MENOR, no IMPORTANTE. `nombre_valido` de
`importar/fichero.rs`, `con_progreso` de `lib.rs`, `ids`/`args` de los tests: nombres parecidos de
cosas distintas (aviso: `lib.rs:495` emite ademas el aviso por stderr que el lote no emite; ver MEN-2).
Aceptable dejarlo como esta.

### MEN-2 — «(dato de hace N min)» casi permanente a mitad de tarea; y sin stderr

El fichero solo se reescribe en los limites de tarea; pasados 45 min (`UMBRAL_MIN`) el tramo entero lleva
`(dato de hace N min)` (`tramo`, `progreso/lote.rs:208-212`). Una tarea dura mas de 45 min casi siempre,
asi que durante la mayor parte del lote la linea lleva el aviso, aunque la hora de fin use el restante
de la tarea en vivo. Es el riesgo «fichero huerfano» del plan (aceptado), pero el aviso engaña en el caso
normal. Ademas, a diferencia del resto de transiciones (`lib.rs:438`, linea mas aviso por stderr), el lote
solo pone `progreso=no-escrito` en la linea, y lo usa tambien cuando falla un **borrado**. Decision del plan
no recogida en la adenda del ADR; MENOR.

## Regla 4D

- Duplicacion: MEN-1 (MENOR, sin incoherencia demostrable; `historico_de` si unifica la duplicacion previa de `estimacion/mod.rs` y `progreso/mod.rs`)
- Desviacion: cumple (el diff se limita al lote, `historico_de`, `suma_remuestreada` y la adenda; `Rango` gana `Serialize/Deserialize` por necesidad)
- Diluvio: cumple
- Disfraz: IMP-2 (protecciones de `con_progreso` sin test que falle al quitarlas; T1, T2, T4, T5 y T6 si discriminan)

Mutantes ejecutados en el clon (todos con ruta absoluta del clon; fuente restaurada con `git checkout` tras cada uno):

| Test | Mutante | Resultado |
|---|---|---|
| T1 | `faltan: pendientes.len()` -> `hechos.orden.len()` | rojo (`t1_...`) |
| T1 | quitar `P80_CORTO` de la linea | rojo (`t1_...`) |
| T2 | semilla aleatoria (tiempo) | rojo (`t2_...`) |
| T2 | devolver la suma de medianas | rojo (`t2_...`) |
| T4/T5 | `linea_en` ignora `lote-*.json` | rojo (`t4_...` y `t5_...`) |
| T6 | `leer` sin `p.valido()` | rojo (`t6_...`) |
| T3 | sin escritura en `integrar` + sin borrado en `parar` | **verde** (IMP-2) |

## Lecturas fuera del contexto permitido

- crates/tc2/src/lote/mod.rs, crates/tc2/src/lote/paso.rs, crates/tc2/src/lote/diario.rs: el hallazgo IMP-1/IMP-2 es sobre la escritura del lote, y la peticion solo embebia el ADR.
- crates/tc2/src/progreso/lote.rs, progreso/mod.rs, progreso/fichero.rs, progreso/linea.rs, estimacion/estimar.rs, estimacion/mod.rs: codigo del diff a revisar (el diff embebido de mi dominio era solo el ADR).
- crates/tc2/tests/lote.rs: comprobar T3 y construir la reproduccion de IMP-1.
- crates/tc2/src/lib.rs (430-530): contraste del contrato `progreso=no-escrito` para MEN-1/MEN-2.
- C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.20.0\skills\task-workflow\revision.md: lo comun a toda revision (lo cita la skill).
