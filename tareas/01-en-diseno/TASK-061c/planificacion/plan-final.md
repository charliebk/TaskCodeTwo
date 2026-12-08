# Plan — TASK-061c: orden tc2 espejo (parte c de TASK-061)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 65 min (de la rama abierta al cierre con merge; senales: 1 modulo nuevo `espejo.rs`, 1 funcion pura en `tablero.rs`, visibilidad de `tablero_en`/`Leido`, despacho en `lib.rs`, 3 textos i18n, 5 tests contra el adaptador GitHub real y `Mock`, mover 3 helpers de test a `comun`, una vineta de la adenda F1-13. El troceo estimaba 55, pero las partes a y b se pasaron un 22 % y un 35 %.)

**Forma.** `tc2 espejo [--json]` es una orden hermana de `board`: la misma lectura fresca, la misma conexion, y escribe con `Plataforma::espejo_tablero` (partes a y b). Va en un modulo propio porque `tablero.rs` declara que «las dos ordenes solo leen» (`tablero.rs:4`).

**Que se crea y que se extiende, en orden:**
1. **`tablero.rs`, visibilidad.** `tablero_en` (`tablero.rs:446`) y `struct Leido` (`:426`) pasan a `pub(crate)`; de `Leido`, solo los campos que lee la orden (`tablero`, `personas`, `frescura`, `ahora`). No choca con nada: el workspace no activa `unreachable_pub`, `missing_docs` ni `redundant_pub_crate` (`Cargo.toml:15-23`) y `Leido` no aparece en ninguna firma `pub`.
2. **`tablero.rs`, `pub fn cuerpo_espejo(t: &Tablero, consulta: &Consulta, idioma: Idioma) -> String`**, pura, junto a `board_de`: clona `t` con `sincronizado = None` e `inactivas` vacias, llama a `board_de(&limpio, consulta, &[], idioma).0` (D1: el idioma de quien lo lanza) y devuelve `MARCA_ESPEJO` + una linea de fuente del catalogo («fuente: rama de estado taskcodetwo/tareas; no editar aqui, `tc2 espejo` lo sobrescribe»; el commit ya va en la cabecera de `board`) + el texto en un bloque ```` ```text ````.
3. **`crates/tc2/src/espejo.rs` (nuevo).** `pub const NOMBRE = "espejo"`, el titulo del catalogo (`TITULO_ESPEJO`, «Tablero de TaskCode» / «TaskCode board», en el idioma de quien lo lanza; solo cuenta al crear: el issue se busca por la marca) y `pub fn orden(args, json, idioma, e: &tablero::Entorno<'_>) -> Salida`:
   - argumentos de mas: `espejo uso motivo=argumentos` con `USO_ESPEJO`;
   - lectura: `tablero_en(e.git, e.dir, NOMBRE, false)?`;
   - conexion: `(e.conectar)(&l.personas)`; `Consulta::NoConfigurada` da `rechazada motivo=plataforma` y `SinCredenciales`, `rechazada motivo=identidad`;
   - si `c.rol != Rol::Persona`: `espejo rechazada motivo=identidad`, sin llamar;
   - `c.plataforma.prs_abiertos(c.rol)`; si falla, se para con ese error renombrado y no escribe (D2);
   - `cuerpo_espejo(&l.tablero, &Consulta::Hecha(prs), idioma)` y `c.plataforma.espejo_tablero(TITULO, &cuerpo)`, `.renombrado(NOMBRE)` y, si es exito, `.con("commit", t.commit)`;
   - el aviso de frescura a stderr como en `board`; la linea sin `remoto=` ni `sincronizado=` (D3).
4. **`lib.rs`.** `pub mod espejo;`, su mencion en la doc del crate, `| espejo::NOMBRE` en el `match` (`lib.rs:161`) y `orden_tablero` (`lib.rs:784`) pasa de un `if` a un `match` de tres ramas, con el mismo `carpeta_actual`, `Git`, `conectar_produccion` y `Entorno`.
5. **Textos** en `crates/tc2/src/i18n/catalogo/tablero.rs`: `USO_ESPEJO`, `ESPEJO_SIN_PERSONA` (hace falta `TC2_TOKEN_PERSONA` en un terminal), `FUENTE_ESPEJO`, `TITULO_ESPEJO`.
6. **Adenda F1-13.** La ultima vineta («La orden ... son de TASK-061c») pasa a describir la orden real.

**Referencia de ordenes (comprobado).** No hay manual de ordenes aparte; el uso global sale de `i18n::catalogo::usos()` (`catalogo/mod.rs:21`), que recoge toda entrada `USO_*`: con `USO_ESPEJO`, `espejo` aparece en la ayuda. El test `uso_global_sale_de_los_uso` (`lib.rs:1495`) comprueba presencias y no se rompe.

**Coste de ejecucion:** un fetch, una lista de PR paginada, una lista de issues paginada y como mucho una escritura.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa:
- **Lectura y vista:** `tablero::tablero_en` y `Leido`, `board_de`, `texto_board`, `Tablero`, `Consulta` y `Consulta::de_fallo`, `Entorno` y `lineas`. No hay segundo formateador.
- **Conexion:** `identidad::conectar_produccion` y `Conectada`, los mismos que `board` y `doctor`.
- **Escritura:** `Plataforma::espejo_tablero` con `operaciones::espejo` (idempotencia, CRLF, marca, autores de `personas.yml`, `duplicados=`); la orden no repite ninguna regla.
- **Contrato:** `Informe::renombrado` y `MARCA_ESPEJO`.
- **Despacho:** se extiende `lib.rs::orden_tablero`; no se crea un `orden_espejo` gemelo.
- **Tests:** `tests/tablero.rs::con_estado`, `PERSONAS` y `prs()`; `comun::Fixture`; `comun::http_mock`; `comun::adaptadores::github`; el patron de `conectar` inyectado de `dos_clones_dan_lo_mismo`.

Nuevo, con motivo:
- **`espejo.rs`**: un modo `--espejo` en `tablero::Modo` romperia el contrato de solo lectura de `board`.
- **`cuerpo_espejo`**: envoltorio de `board_de`, no un formateador.
- **Helpers de test, movidos y no copiados**: el `GET /user` de persona esta duplicado en `tests/plataforma.rs::persona_en` y `tests/plataforma_gitlab.rs::github_persona`, e `issue`/`issues_en` viven privados en `tests/plataforma.rs`. Pasan a `tests/comun/adaptadores.rs` como `pub` y se usan desde los tres sitios (D5).
- **Tests en `tests/tablero.rs`**, no en un `tests/espejo.rs` nuevo, para reutilizar `con_estado` (D4).

Descartado por Diluvio: un doble con «almacen de issues» que reimplemente `mismo_cuerpo`; un `Consulta -> Informe` generico.

## Lo que el rol no cubrio

Planificado con un solo rol (arquitectura). No se ha revisado en detalle: carrera entre el fetch y la escritura, fetch sin red que publica un estado viejo, issue cerrado a mano, cuerpo mayor que el limite, dos personas a la vez (los de las partes a y b ya estan aceptados en la adenda); el texto exacto de la linea de fuente; un test de binario con `TC2_TOKEN_PERSONA` (`conectar_produccion` solo elige persona con terminal y los tests no lo tienen).

Contra los criterios:
- **C1 (c1a, c1b):** cubierto por la forma (lectura fresca, `cuerpo_espejo` determinista y escritura idempotente); depende de D1 y D2.
- **C2 (c2a, c2b):** `espejo.rs` no llama a `transaccion`, `estado::escribir` ni `montar`; lo leido del issue no sale de `operaciones::espejo`.
- **C3:** `cuerpo_espejo` es pura y limpia `sincronizado`/`inactivas`.

Suposiciones no verificadas: que un `Mock` nuevo por ejecucion basta para encadenar crear, sin cambios y actualizar (como `tests/plataforma.rs`); que el fetch de `leer_fresco` no cambia la rama de estado del bare ni la local (lo comprueba c2a).

## Riesgos aceptados y que los contiene

- **El cuerpo cambia segun el idioma de quien lo lanza** (D1 b, decision de la persona): si dos personas con idiomas distintos lo lanzan, el issue se reescribe cada vez (`actualizado=si`) aunque el estado no cambie. Se acepta; no crea duplicados porque el issue se busca por la marca, no por el titulo.
- **El cuerpo varia si no se leen los PR (el issue oscilaria):** lo contiene fallar cerrado si `prs_abiertos` falla (D2).
- **Cada commit de la rama de estado reescribe el issue aunque el tablero visible no cambie** (la cabecera de `board` lleva `commit X`): se acepta; dice de que foto sale.
- **Visibilidad de `tablero_en`/`Leido`:** `pub(crate)` y solo los campos usados.
- **Mover helpers de test toca `plataforma.rs` y `plataforma_gitlab.rs`:** cambio mecanico con esas baterias en verde en el mismo commit.

## Plan de pruebas

Todos en `tests/tablero.rs` salvo el unitario, contra `con_estado` y el adaptador GitHub real sobre `Mock`, inyectado por `Entorno::conectar` con `Rol::Persona`, bajo `serie()`. Ninguno pesado.

**C1 (2 tests)**
- `c1a_crea_el_issue_con_el_tablero`: `espejo::orden(&[], true, Es, &e)` da `espejo ok issue=41 commit=<commit>`, un unico `POST /repos/o/r/issues` cuyo `body` lleva `MARCA_ESPEJO` y cada ID de `en-diseno`, `en-curso`, `en-revision` y `listas` de `board --json` sobre el mismo clon. *Mutacion*: quitar un grupo de `cuerpo_espejo`; no anadir `commit`.
- `c1b_cambio_de_estado_actualiza_el_mismo`: con el body capturado, `sin-cambios issue=41` y cero escrituras; tras `publicar_estado` con TASK-005 en curso, `ok issue=41 actualizado=si commit=<nuevo>`, un `PATCH /issues/41` y ningun `POST`. *Mutacion*: hora en el cuerpo; leer sin fetch.

**C2 (2 tests)**
- `c2a_no_escribe_en_la_rama_de_estado`: `rev-parse taskcodetwo/tareas` en el bare y en el clon y `git status --porcelain` de `tareas/` iguales antes y despues. *Mutacion*: pasar por `estado::transaccion` o `montar`.
- `c2b_edicion_en_la_plataforma_se_sobrescribe`: issue 41 con `MARCA + "EDITADO A MANO"`: `ok issue=41 actualizado=si`, el `PATCH` lleva el cuerpo generado y «EDITADO A MANO» no sale en stdout, stderr, la rama de estado ni `tareas/`. *Mutacion*: conservar o anexar el cuerpo leido.

**C3 (1 test + verificacion)**
- `tablero.rs::cuerpo_espejo_no_depende_de_la_hora` (unitario): mismos bytes con y sin `sincronizado` e `inactivas` (en un mismo idioma), y lleva `MARCA_ESPEJO`; en ingles sale el texto en ingles. *Mutacion*: no vaciar `sincronizado` o `inactivas`.
- `cargo test`, `cargo clippy -- -D warnings` y `cargo xtask verificar` en verde.

## Troceo

La duracion (65 min) pasa de 60. Propuesta de quien orquesta, si la persona quiere trocear:

### Parte a: cuerpo del espejo y helpers de test
`cuerpo_espejo` en `tablero.rs`, `FUENTE_ESPEJO`, y mover `persona_en`/`issue`/`issues_en` a `tests/comun/adaptadores.rs`.
Duracion estimada: 25 min
- [ ] `cuerpo_espejo` da los mismos bytes con y sin hora de sincronizacion e inactivas y lleva la marca (test `cuerpo_espejo_no_depende_de_la_hora`)
- [ ] Los helpers de persona e issues viven una sola vez en `tests/comun/adaptadores.rs`; `cargo test` y `cargo clippy -- -D warnings` en verde

### Parte b: orden tc2 espejo
`espejo.rs`, visibilidad de `tablero_en`/`Leido`, despacho en `lib.rs`, `USO_ESPEJO` y `ESPEJO_SIN_PERSONA`, vineta de la adenda.
Duracion estimada: 50 min
- [ ] `tc2 espejo --json` con persona da `espejo ok issue=N commit=<12>` y un unico crear con la marca y cada ID de `board --json`; sin cambios da `sin-cambios` y tras un cambio de estado `actualizado=si` (tests `c1a_crea_el_issue_con_el_tablero`, `c1b_cambio_de_estado_actualiza_el_mismo`)
- [ ] No cambia la rama de estado (local ni `origin`) ni `tareas/`, y sobrescribe un issue editado sin llevar lo leido al estado (tests `c2a_no_escribe_en_la_rama_de_estado`, `c2b_edicion_en_la_plataforma_se_sobrescribe`); `cargo test` y `cargo clippy -- -D warnings` en verde

Recomendacion de quien orquesta: **no trocear**. Pasa por 5 minutos; la parte a sola no da nada usable y un ciclo mas (plan, revision, cierre) cuesta mas que lo que ahorra.

## Lo que necesita decision de una persona

**El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

- **D1. Idioma del cuerpo y del titulo.** (a) Espanol fijo, como el `texto=` de `board --json` (recomendada). (b) El idioma de quien lo lanza.
- **D2. Si no se pueden leer los PR.** (a) Falla con el error de la lectura y no escribe (recomendada). (b) Publicar sin la columna de PR.
- **D3. Claves de la linea.** (a) `espejo <resultado> issue=N [actualizado=si] [duplicados=M] commit=<12>`, la frescura solo como aviso en stderr (recomendada). (b) Anadir `remoto=` y `sincronizado=` como `board`.
- **D4. Donde van los tests.** (a) `tests/tablero.rs`, reutilizando `con_estado` (recomendada). (b) `tests/espejo.rs` moviendo `con_estado` a `tests/comun`.
- **D5. Mover `persona_en`, `issue` e `issues_en` a `tests/comun/adaptadores.rs`** y usarlos desde `plataforma.rs` y `plataforma_gitlab.rs` (recomendado).
- **D6. Troceo** (65 min > 60): ver arriba.

**Respuestas de la persona (2026-12-08):**
- D1: (b) el idioma de quien lo lanza, para el cuerpo y el titulo (riesgo aceptado arriba).
- D2: (a) si no se pueden leer los PR, falla sin escribir.
- D3, D4 y D5: las recomendadas (linea `espejo <resultado> issue=N [...] commit=<12>`; tests en `tests/tablero.rs`; helpers movidos a `tests/comun/adaptadores.rs`).
- D6: no se trocea (65 min, pasa por poco; la parte a sola no da nada usable).
