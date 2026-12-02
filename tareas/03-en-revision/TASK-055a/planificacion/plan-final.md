# Plan — TASK-055: F7-2 Resultado obligatorio en cada tarea

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 75 min (parte a del troceo; la tarea entera estimaba 255 min)

Senales: tres cambios con su verificacion (~30 min cada uno) y su revision (30-60 min cada uno); la parte b cambia el contrato de `hallazgos` (esquema, ejemplo, tablas). Se trocea: ver `## Troceo`.

**Donde encaja.** Lo que se exige al cierre va en un unico sitio: `Terminar::aplicar` (`crates/tc2/src/ciclo/operacion.rs:246-256`). `finish` ya la ejecuta en seco antes de conectar (`terminar/mod.rs:74-77`), asi que todo rechazo nuevo sale antes del merge y sin escribir. Contrato: `en-revision` solo pasa a `terminada` si (1) `## Resultado` esta relleno y (2) el ultimo informe de revision de la tarea lleva `## Regla 4D` completa. Ya `terminada` sigue dando `Ok(vec![])` (repetir converge).

**Se extiende, en orden:**
- a) `Cuerpo` (`tarea/cuerpo.rs`): el hueco de `## Resultado` sale a `RESULTADO_PLANTILLA` (como `OBJETIVO_PLANTILLA`, linea 30); `Cuerpo::resultado_relleno()`: la seccion existe, tiene texto y no contiene el hueco. `Terminar::aplicar` lo comprueba tras el estado y rechaza con `Fallo::de_tarea("resultado-sin-rellenar", ...)` y mensaje nuevo en el catalogo `ciclo`. El criterio 6 se escribe en la vineta `delegar=implementacion` de `plugin/skills/auto/SKILL.md:23-26`, unica instruccion al implementador que da tc2.
- b) `hallazgos/mod.rs`: tipo `Regla4d` (`duplicacion|desviacion|diluvio|disfraz`) con `TODAS`, `texto()` y tabla de definicion, ejemplo y severidad minima (patron de `Clase::TODAS`/`cuando()`, lineas 188-223); `instrucciones()` (linea 1046) anade la Regla 4D desde esa tabla (llega a CI por `prompt::componer` y a `tc2 hallazgos instrucciones`); `Aceptado` gana `regla_4d` opcional (`#[serde(default)]`), con `esquemas/hallazgos.schema.json` y `EJEMPLO` al dia; `InformeTarea::markdown()` (linea 1855) escribe `## Regla 4D` con una linea por D (ids de aceptados abiertos de esa D, o `cumple`); el validador de la seccion vive junto a quien la escribe, con las mismas constantes.
- c) `revision/guardar.rs` (dueno de `CARPETA` y de las rutas `revision-ia-<sha12>`): `ultimo_informe_md(estado, id)` lee los `.json` de la tarea con `Estado::rutas()`, toma el de ronda mas alta y devuelve su `.md`. `Terminar::aplicar` comprueba `Cuerpo::leer(md).seccion("Regla 4D")` con el validador de b: sin informe, `regla-4d-sin-informe`; sin seccion o sin alguna D, `regla-4d-sin-seccion`.

**Dependencias:** una nueva, `ciclo -> revision`, aciclica (solo `terminar` importa `ciclo`; `revision` no importa `ciclo`).

**Reparto con TASK-170, sin solapar.** TASK-055: texto 4D en instrucciones, etiqueta D de cada hallazgo, `## Regla 4D` en el informe y exigida por `finish`, texto de autorrevision en la peticion de implementacion. TASK-170: Candidatos 4D deterministas (su criterio 2), avisos de desviacion (3) y diluvio (4), `tc2 review` rechaza autorrevision sin linea 4D (5), `validar` impone IMPORTANTE minimo para duplicacion y disfraz (6, reutilizando lo de 055), scripts y workflows (7), medicion (8).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `Cuerpo::leer` y `Cuerpo::seccion` (`tarea/cuerpo.rs:104,179`) para `## Resultado` y `## Regla 4D`: sin parser nuevo.
- Patron hueco-constante (`OBJETIVO_PLANTILLA`/`CRITERIO_PLANTILLA`, `cuerpo.rs:30-32`) para `RESULTADO_PLANTILLA`: la plantilla sigue siendo la unica fuente del texto.
- `Fallo::de_tarea` (`estado/transaccion.rs:58`), `por_estado`, `estado::con_dueno` y `como_orden` como ya los usa `finish`.
- Catalogo `i18n::catalogo::ciclo` (ya `txt` en `operacion.rs:43`).
- `Clase::TODAS`/`texto()`/`cuando()` como molde de `Regla4d`; el bucle de `instrucciones()` (lineas 1061-1063) se repite para las D, sin texto a mano aparte.
- `GuardarRevision`/`CARPETA` (`revision/guardar.rs:32,60-66`): el lector nuevo vive al lado; rutas en un solo sitio.
- `Estado::rutas()`/`leer()` (`estado/lectura.rs:17-21`).
- Dobles: `estado::prueba`, helpers del modulo de tests de `ciclo/operacion.rs`, `tests/comun` (`CONFIG_REVISOR`, `subir_a_develop`); fixtures `tests/fixtures/hallazgos/diff.txt`, `EJEMPLO`, `ESQUEMA`.

**Se crea nuevo:** `Cuerpo::resultado_relleno` (no hay comprobador de «seccion rellena»); `Regla4d` (`Clase` es la lista cerrada del ADR F1-15 con su precedencia; la D es otro eje); `ultimo_informe_md` (nadie lee hoy los informes guardados de una tarea).

**Se evita:** codificar la D en el `id` del hallazgo (convencion sin contrato = disfraz); que `finish` interprete prosa del modelo; un segundo renderizador de tablas; repetir `estado_puertas`.

## Lo que el rol no cubrio

Unico rol (arquitectura); riesgos, testing y dominio sin rol propio.
- Criterios 1 («`finish` lo exige») y 2 («test»): reescritos en motivos, ordenes y tests concretos (ver `## Troceo`); casos limite sin revisar.
- Criterio 3 (F7-2 y RF-51): RF-51 pide la seccion «obligatoria de la descripcion del PR (check que la exige)» (`REQUISITOS-FUNCIONALES.md:177`); el plan sigue F7-2 (`PLAN-TASKCODE-2.md:406`, «`finish` lo exige») y no toca la descripcion del PR (decision 3).
- Criterio 4: la mitad «local» no existe en tc2; la revision local la genera taskctl 0.20 (fuera del repo) y ya lleva la Regla 4D (`tareas/04-terminadas/TASK-054b/revision/peticion-revision-1-rust-wasm-reviewer.md:519-534`).
- Criterio 6: tc2 no genera peticion de implementacion (sin `Autorrevision` en `crates/tc2/src`; `tc2 auto` solo emite `delegar=implementacion agente= modelo=`, `auto/mod.rs:12`); su equivalente es `plugin/skills/auto/SKILL.md`.
- Reglas de negocio: «relleno» exige texto que no sea el hueco, no las tres partes; un hallazgo 4D cerrado cuenta como `cumple`.

## Riesgos aceptados y que los contiene

- Tareas ya en revision con informe sin `## Regla 4D` se bloquean en `finish` (arquitectura): lo contiene que repetir `tc2 review` republica el `.md` (parte c, criterio 3) y el mensaje del rechazo lo dice.
- Tarea cuyo `review` no guardo informe (`hallazgos=sin-leer`) no se cierra (arquitectura): motivo propio `regla-4d-sin-informe`; es lo pedido (no se cierra sin revision registrada).
- `regla_4d` nuevo en `Aceptado` (con `deny_unknown_fields`) rompe a un tc2 antiguo que lea un JSON nuevo (arquitectura): campo opcional, el JSON antiguo se sigue leyendo (decision 4).
- `## Regla 4D` con `cumple` por no haber hallazgos no prueba que se mirara (dominio, posible disfraz): lo contienen las instrucciones; hacerlo cumplir es TASK-170.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- a1: integracion en `tests/terminar.rs` (hueco sin rellenar, rechazo, sin `merge_pr`; mutacion: comprobar despues del merge) y unitario `terminar_exige_resultado` (ausente, blanco, hueco, relleno; mutaciones: `resultado_relleno` siempre `true`, sin la condicion del hueco).
- a2: unitario en `cuerpo.rs` (plantilla `false`, con texto `true`, hueco en otra seccion no cuenta; mutacion: buscar el hueco en todo el cuerpo).
- a3: `secciones_por_titulo_y_byte_a_byte` existente (mutacion: un caracter de `RESULTADO_PLANTILLA`).
- a4: test `include_str!` del SKILL con las tres exigencias y `## Autorrevision` (mutacion: borrar una).
- b1: test sobre `instrucciones()` (cuatro D con ejemplo; Duplicacion y Disfraz con IMPORTANTE; mutacion: quitar una de `TODAS` o bajar Disfraz).
- b2: `EJEMPLO` con `regla_4d` contra el esquema (mutacion: quitar el campo de `Aceptado`); valor `"otra"` rechazado (mutacion: `String`).
- b3: `markdown()` con un abierto de duplicacion y un cerrado de disfraz (mutaciones: contar cerrados, omitir una D).
- c1: unitario e integracion sin informe (mutacion: `Ok` con `None`).
- c2: dos informes con sha12 en orden contrario a sus rondas (mutaciones: elegir por nombre o el primero).
- c3: `GuardarRevision::aplicar` con `.md` antiguo da cambio (mutacion: comparar solo el `.json`).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. Criterio 6: texto en `plugin/skills/auto/SKILL.md` con test; el rechazo en `tc2 review` queda para TASK-170 (recomendado).
2. Mitad «local» del criterio 4: satisfecha por taskctl 0.20, fuera del repo (recomendado), o tarea aparte.
3. RF-51 frente a F7-2: exigir `## Resultado` en `finish` (recomendado), sin tocar la descripcion del PR.
4. Contrato: campo opcional `regla_4d` en el hallazgo (recomendado); confirmar en la implementacion si sube `VERSION` (hoy 3, `hallazgos/mod.rs:50`).
5. Hallazgo 4D cerrado cuenta como `cumple`; «relleno» = texto que no es el hueco (recomendado).
6. Troceo en tres partes.

Respuestas (Carlos, 2026-12-01): 6) trocear en a, b y c; 3) solo en `finish`, sin tocar la descripcion del PR. 1, 2, 4 y 5: opcion recomendada (consigna de la cadena del H7).

## Troceo

### Parte a: Resultado obligatorio en finish y autorrevision en la peticion de implementacion

Duracion estimada: 75 min

Entrega: `Terminar` (y por tanto `tc2 finish`) rechaza una tarea sin `## Resultado` relleno antes del merge, con el hueco de la plantilla en una sola constante, y la skill `auto` pide la autorrevision 4D al implementador.

- [ ] `tc2 finish TASK-NNN` con la tarea `en-revision` y `## Resultado` ausente, vacio o con el hueco `<obligatoria al cerrar: ...>` sale `rechazada motivo=resultado-sin-rellenar`, sin `merge_pr` y con la rama de estado intacta (test de integracion en `crates/tc2/tests/terminar.rs`)
- [ ] Test unitario `terminar_exige_resultado` en `crates/tc2/src/ciclo/operacion.rs` con los tres rechazos y el caso relleno, que pasa a `terminada` con el `## Resultado` byte a byte
- [ ] El hueco sale de una sola constante `RESULTADO_PLANTILLA` en `crates/tc2/src/tarea/cuerpo.rs` y `secciones_por_titulo_y_byte_a_byte` sigue en verde
- [ ] La vineta `delegar=implementacion|correccion` de `plugin/skills/auto/SKILL.md` exige, antes de pedir revision y anotado en `## Autorrevision`, buscar el helper existente, citar el criterio de cada cambio y mutar cada test nuevo (test con `include_str!`)
- [ ] `cargo xtask verificar --perfil rapida` en verde

### Parte b: Regla 4D en las instrucciones de la revisora y en el informe

Duracion estimada: 100 min

Entrega: las instrucciones del revisor IA describen las cuatro D, cada hallazgo puede llevar su D en el contrato `hallazgos` y el informe de la tarea escribe la seccion `## Regla 4D`.

- [ ] `tc2 hallazgos instrucciones` (y `prompt::componer`) describe las cuatro D con un ejemplo cada una y clasifica como IMPORTANTE la duplicacion y el disfraz reales (test sobre `instrucciones()` que recorre `Regla4d::TODAS`)
- [ ] El hallazgo admite `regla_4d` opcional con los cuatro valores; `esquemas/hallazgos.schema.json` y `EJEMPLO` lo recogen, el test esquema/ejemplo sigue en verde y un valor desconocido se rechaza
- [ ] `InformeTarea::markdown()` escribe `## Regla 4D` con una linea por D (`- Duplicacion: <ids abiertos>` o `cumple`), con test de un abierto de duplicacion y un cerrado de disfraz
- [ ] `cargo xtask verificar --perfil rapida` en verde

### Parte c: finish exige Regla 4D en el ultimo informe de revision

Duracion estimada: 80 min

Entrega: `Terminar` (y `tc2 finish`) rechaza una tarea cuyo ultimo informe de revision guardado no trae `## Regla 4D` completa, leyendo los informes de la rama de estado.

- [ ] Sin `TASK-NNN/revision/revision-ia-*.json` en la rama de estado, `tc2 finish` sale `rechazada motivo=regla-4d-sin-informe`, sin merge (test unitario en `crates/tc2/src/ciclo/operacion.rs` y de integracion en `crates/tc2/tests/terminar.rs`)
- [ ] Si el informe de la ronda mas alta no tiene `## Regla 4D` o le falta alguna D, sale `rechazada motivo=regla-4d-sin-seccion`; si una ronda anterior no la tiene pero la ultima si, pasa (test con dos informes cuyos sha12 van en orden contrario a sus rondas)
- [ ] Repetir `tc2 review` republica el `.md` con la seccion (test sobre `GuardarRevision::aplicar` con un `.md` antiguo)
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-02: TASK-055a, TASK-055b, TASK-055c, todas en la misma rama. Este plan es el de TASK-055a; las demas partes se planifican al empezarlas.

## Motivo para no trocear mas

TASK-055a ya es una parte del troceo de TASK-055 aceptado por Carlos. De sus 75 min, unos 30 son la verificacion rapida de esta maquina; partirla otra vez dejaria piezas sin valor propio y duplicaria esa verificacion.
