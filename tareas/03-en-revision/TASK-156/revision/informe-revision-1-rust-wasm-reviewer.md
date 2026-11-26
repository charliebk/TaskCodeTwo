# Informe de revision — TASK-156 (ronda 1)

- Commit revisado: a24574eaba8677be87a3238e91e05c0b02996949
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/seleccion/orden.rs:243 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/revision/mod.rs:208 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/seleccion/orden.rs:458 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/roadmap/mod.rs:399 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/roadmap/mod.rs:518 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — `no_se_lee` nueva duplica el concepto de `lectura::no_se_lee` (y de `hallazgos::fallo_io`)
- Donde: crates/tc2/src/seleccion/orden.rs:243 (otras: crates/tc2/src/lectura.rs:32, crates/tc2/src/hallazgos/orden.rs:216)
- Que pasa: el diff crea `seleccion::orden::no_se_lee(comando, ruta, error)` con el mismo nombre que `crate::lectura::no_se_lee(op, ruta, &io::Error)` (que ya existia para esto) y con la misma forma que `hallazgos::orden::fallo_io(p, error)`: `Informe::nuevo(cmd, Error).diagnostico(NO_SE_LEE con ruta y error)`. Son tres helpers de la misma operacion; solo cambian el texto del catalogo y que `lectura` anade la clave `ruta=` a la linea. La tarea los convierte de cierres en linea en una `fn` mas y el implementador anota en `## Resultado` que queda «para otra ola». Duplicacion real (Regla 4D) y ademas un nombre repetido en dos modulos con salida distinta.
- Reproduccion: `git grep -n "fn no_se_lee\|fn fallo_io" -- crates/tc2/src` da `lectura.rs:32`, `seleccion/orden.rs:243`, `hallazgos/orden.rs:216`; los tres construyen el mismo informe de error con `ruta` y `error`. `cargo test` en verde: no hay caso que falle, es un hallazgo de lectura de codigo y de busqueda de usos.
- Impacto: tres sitios que decidir si cambia la politica de «no se lee»; el nombre repetido invita a importar el equivocado (`lectura::no_se_lee` anade `ruta=`, la local no).
- Sugerencia: unificar en `lectura` con el `Texto` como parametro (o una variante `con_ruta`) y que seleccion y hallazgos la llamen; si se decide mantener la salida distinta de cada orden, aceptar el hallazgo con ese motivo y al menos renombrar la local para que no choque con la de `lectura`.

### IMP-2 — Cambio de `review` por `estado::con_dueno` (A8-09) sin ningun test; mutante vivo
- Donde: crates/tc2/src/revision/mod.rs:208 (tambien :301 y :409)
- Que pasa: los tres `asignado=` a mano pasan a `estado::con_dueno`, que ademas anade `arreglo=tc2 actualizar` a un rechazo `formato-1` de `review` (cambio de salida reconocido por el implementador como «buscado»). Ninguna prueba ejerce `review` con rechazo `de-otra-persona` ni `formato-1`: ni `tests/revision.rs` ni los unitarios de `revision/mod.rs` mencionan `asignado` ni `arreglo`. El unico test nuevo de la tarea que toca esto no existe (los tests nuevos son de 4D-18, 4D-19 y 4D-20).
- Reproduccion: en el clon, sustitui `return Err(estado::con_dueno(i, sondeo.dueno.login()));` por `return Err(i);` y `_ => return Err(estado::con_dueno(gr, op.dueno.login())),` por `_ => return Err(gr),`. `cargo test -p tc2 --lib revision` (7 ok) y `cargo test -p tc2 --test revision` (5 ok): todo verde. La proteccion que el diff anade (el `asignado=` y el `arreglo=` de `review`) puede desaparecer sin que nada se entere.
- Impacto: el contrato de `review` ante una tarea de otra persona (login en `asignado=`, que la persona usa para saber a quien pedirsela) y el arreglo de una tarea 0.16 quedan sin red; un cambio de comportamiento deliberado va sin evidencia (criterio «evidencia, no suposicion»).
- Sugerencia: un test de integracion en `tests/revision.rs` (o unitario con la plataforma simulada) que lance `review` sobre una tarea asignada a otra persona y compruebe `rechazada motivo=de-otra-persona asignado=<login>`, y otro sobre una tarea `formato-1` que compruebe `arreglo=tc2 actualizar`.

### MEN-1 — Tope de bytes de `leer_con_tope` sin cobertura (mutante vivo)
- Donde: crates/tc2/src/seleccion/orden.rs:458 (ramas `--rutas <fichero>` y `--tarea-fichero`)
- Que pasa: el tope por stdin tiene test (`revisoras.rs:220`), pero el de fichero, que ahora pasa por `leer_con_tope` en tres sitios, no. La autorrevision muta solo «devolver texto vacio».
- Reproduccion: en `leer_con_tope` cambie `.ok_or_else(|| no_se_lee(.., "mas de {TOPE_RUTAS} bytes"))` por `.map_or_else(|| Ok(String::new()), Ok)`. `cargo test -p tc2 --test seleccion --test revisoras` (6 + 2 ok) y `--lib seleccion` (19 ok): verdes.
- Impacto: una entrada mayor que el tope se leeria como vacia en silencio en `revisoras`/`seleccion` sin que ningun test lo note.
- Sugerencia: un test con un fichero de `TOPE_RUTAS + 1` bytes para `--rutas` y para `--tarea-fichero` que espere `error` con `mas de`. No se bloquea el cierre por esto.

### MEN-2 — El comentario de `transaccion_con_roadmap` dice «todas las ordenes» y no es cierto
- Donde: crates/tc2/src/roadmap/mod.rs:399
- Que pasa: «Lo usan todas las ordenes que escriben la rama de estado». `estimacion::rellenar` (crates/tc2/src/estimacion/mod.rs:215) escribe la rama de estado con `Contexto::nuevo(.., None)` y no pasa por ella (el `ROADMAP.md` no muestra estimaciones, asi que no queda desfasado; es una decision anterior a la tarea, solo que el comentario la oculta). Tambien `ciclo/mod.rs:474` y `estado/montaje.rs:250`, pero son de prueba/inicializacion.
- Reproduccion: `git grep -n "transaccion(" -- crates/tc2/src` fuera de `estado/transaccion.rs`.
- Impacto: un lector creeria que ninguna orden puede escribir sin regenerar el ROADMAP.
- Sugerencia: acotar el comentario («las ordenes de ciclo, alta, importar, revision y `roadmap --escribir`») o anotar por que `estimar` no lo regenera.

### MEN-3 — Las personas se leen dos veces en `roadmap --escribir` y hasta tres en `review`
- Donde: crates/tc2/src/roadmap/mod.rs:518 (y revision/mod.rs:306)
- Que pasa: al calcular las personas dentro de `transaccion_con_roadmap`, `escribir_en` las lee una vez para el aviso y otra en la transaccion, y `review` una por cada una de sus hasta tres transacciones. Lo documenta el implementador como divergencia del plan (la firma del plan lo imponia); no cambia la salida.
- Reproduccion: lectura del codigo; el coste es una lectura de `origin/develop` por transaccion.
- Impacto: algo mas de trabajo de git por orden, sin efecto observable.
- Sugerencia: se acepta (motivo: la firma del plan; el coste es pequeno). Si molesta, una variante que reciba las `Personas` ya leidas.

## Regla 4D

- Duplicacion: IMP-1
- Desviacion: cumple (el unico cambio fuera del criterio es `arreglo=` en `review`, recogido en IMP-2 por su falta de evidencia)
- Diluvio: cumple (cada helper nuevo sustituye a 2-5 copias; el cierre `escribir` de `review` no es un envoltorio inutil)
- Disfraz: IMP-2 (mutante vivo en el cambio de `review`; MEN-1 para el tope de fichero). Los tres tests nuevos (4D-18, 4D-19, 4D-20) pasan y el mutante de 4D-20 sobre `hallazgos` se pone rojo

## Alcance

Ficheros del diff que casaron con los patrones: los 11 `.rs` de `crates/tc2/src` y los 3 de `crates/tc2/tests` de la peticion. Limite JS-WASM: sin cambios de firma exportada (no hay `#[wasm_bindgen]` en el diff; es un CLI nativo); no hay llamador TypeScript que leer.

## Reproduccion

- Clon de `fix/task-156-regla-4d-alta-importar-y-regeneracion-de` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-156-r1\clon` (HEAD 25a4e33: solo anade la peticion sobre el commit revisado a24574e), `CARGO_TARGET_DIR` propio en esa carpeta.
- `cargo test --workspace --no-fail-fast`: 51 binarios de test, 889 ok, 0 fallidos, 13 ignorados (coincide con la autorrevision del implementador).
- `cargo fmt --all --check`: sin salida, codigo 0. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos, codigo 0.
- Build a `wasm32`: no aplica (crate nativo, sin `wasm-bindgen`).
- Mutantes propios (cada uno restaurado despues):
  1. `leer_con_tope` sin error por tope (MEN-1): verdes `seleccion`, `revisoras` y `--lib seleccion` (sobrevive).
  2. `review` sin `con_dueno` en el sondeo y en `guardar_informe` (IMP-2): verdes `--lib revision` y `--test revision` (sobrevive).
  3. `hallazgos::origen_y_config` descartando los avisos (`&mut Vec::new()`): rojo `tests/hallazgos.rs::la_ronda_siguiente_mide_nuevos_y_cerrados` (muere).
- Equivalencia de `con_dueno` en `review`: `Dueno` se limpia al empezar cada intento y solo guarda login en `de_otra_persona` con login (`estado/tareas.rs:63`), asi que `asignado=` solo cambia donde ya salia; lo unico distinto es `arreglo=` en `formato-1` (IMP-2).
- Usos buscados fuera del diff: `ids_con_rama` (solo `ocupados_de` en `src`), `Contexto::nuevo(.., Some(..))` (solo `transaccion_con_roadmap`; el resto con `None`), `config-de-base-no-leida` con `Config::suelo()` (solo `de_base_o_suelo_con_aviso`), `asignado=` a mano restantes (`ciclo/mod.rs:257,296` y `toma/mod.rs:109`: otros motivos, no son la copia de `de-otra-persona`), `NO_SE_LEE` (IMP-1).

## Revisado sin hallazgos

- `alta::ocupados_de` y sus dos llamadores (`orden_new`, `importar_en`): mismas salidas (`renombrado` y `pendiente=no` sin red), el test nuevo se pone rojo sin ellas.
- `config::de_base_o_suelo_con_aviso` y sus cuatro llamadores: el orden de `avisos` no cambia.
- `toma::Entorno::escribir` borrada y sus 10 llamadas migradas (`toma`, `plan`, `ciclo`): mismas firmas de uso, suite en verde.
- `seleccion/orden.rs` fuera de los puntos de arriba: `tabla_ilegible` unificado, sin `unwrap`/`panic` nuevos.

## Lecturas fuera del contexto permitido

- crates/tc2/src/lectura.rs: contrastar el candidato 4D `no_se_lee` (IMP-1).
- crates/tc2/src/estado/dueno.rs y crates/tc2/src/estado/tareas.rs: comprobar que `con_dueno` conserva el comportamiento de `asignado=` en `review` (IMP-2).
- crates/tc2/src/revision/operacion.rs y crates/tc2/src/revision/guardar.rs: de donde sale `dueno` en `review` (IMP-2).
- crates/tc2/src/estimacion/mod.rs: buscar escrituras de estado fuera de `transaccion_con_roadmap` (MEN-2).
- crates/tc2/src/hallazgos/orden.rs (`fallo_io`) y crates/tc2/src/i18n/catalogo/*.rs (`NO_SE_LEE`): textos de los helpers parecidos (IMP-1).
- crates/tc2/tests/revision.rs, tests/seleccion.rs, tests/revisoras.rs, tests/hallazgos.rs: cobertura para los mutantes.

## Respuesta a la ronda 1 (orquestador)

- IMP-1 corregido en 5b0cbc8, IMP-2 en b85d207, MEN-1 en 96b94c4 y MEN-2 en df6d10d.
- MEN-3 aceptado: es la firma del plan y el coste es una lectura de origin/develop por transaccion, sin efecto en la salida.
