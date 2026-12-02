# Plan — TASK-057b: hotfix, convergencia y adendas de ADR (parte b de TASK-057)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 70 min

Senales: ~10 lineas en `hotfix.rs`, cambio de firma pequeno en `changelog::publicar` (un unico llamador), una linea en `con_changelog`, un test que se extiende y otro nuevo en `tests/terminar.rs`, tres ADR, verificacion rapida (~30 min) y revision.

**Hallazgo verificado:** el criterio 3 (`release` sale `ok`) hoy no se cumple: con el tag ya publicado, `git::tag_anotado` da `sin-cambios` (`git/tag.rs:12-15`) y el paso 2 de `release` anade `changelog=escrito` pero mantiene ese resultado (`release/mod.rs:88-95`, `:179`). Hace falta un cambio de produccion, no solo el test del MEN-1 de 057a.

1. `release/changelog.rs:127`: `publicar` devuelve `Result<&'static str, Informe>` (`"escrito"` o `"sin-cambios"`; otro resultado, `Err` con el informe de la transaccion). La correspondencia sale de `con_changelog` (`release/mod.rs:177-182`) y queda en un solo sitio para release y hotfix.
2. `release/mod.rs:170` `con_changelog`: usa el `publicar` nuevo; con `escrito`, el informe pasa a `Resultado::Ok`. La linea del paso 5 no cambia.
3. `terminar/hotfix.rs`: entre `claves.push(("tag", ..))` (:94) y la etapa c (:95) se llama a `changelog::publicar(g, principal, e.base.catalogo, &tag, &notas)` con las notas que hoy se descartan en :89 (`let (ti, _)` pasa a `(ti, notas)`); un `Err` vuelve por `con(i, &claves)` antes de la vuelta; si va bien, `("changelog", v)`. Repetir es idempotente. Cabeceras de `hotfix.rs:1-13` y linea de `terminar/mod.rs:30-32` con `[changelog=<escrito|sin-cambios>]`.
4. Tests en `tests/terminar.rs`: extender `ciclo_release_hotfix_release_reproducible` (:577) y un test nuevo de convergencia.
5. ADR: F1-1, seccion `## Adenda (F7-4, TASK-057) — la rama de estado gana CHANGELOG.md` al final (como la de :174), ampliando la decision 3 (:127-134); F1-4, vineta `- Adenda (2026-12-02, TASK-057, F7-4)` tras la de TASK-056 (:589) y anotacion de la fila `notas-release` (:411); F1-11, `tareas/CHANGELOG.md` en la fila `derivados[].escribe` (:566) y vineta de adenda en la cabecera (como :8-9).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `release::changelog::publicar` y `PublicarChangelog` (`changelog.rs:83-136`): unica escritura del CHANGELOG.
- `terminar::tag_sobre_merge` (`terminar/mod.rs:209-220`): ya devuelve las notas.
- `con(i, &claves)` de `hotfix.rs:70-78`.
- Fixtures de `tests/terminar.rs`: `repo`, `merge_en_develop`, `mergear`, `lanzar` con `Nada`, `release_en_verde`, `notas_de`, `changelog_de`, `rama_estado`, `rev`; el tag a mano como `tests/release.rs:264-268`; la fecha como :589.

**Se crea nuevo:** solo el test `release_con_el_tag_a_mano_y_sin_seccion_la_escribe` (en `tests/terminar.rs`, donde ya estan `changelog_de` y `mergear`).

**Duplicacion evitada:** la correspondencia resultado -> valor de `changelog=` va a `changelog.rs`, no a `release` y `hotfix`.

**Dependencias:** `terminar::hotfix` pasa a depender de `release::changelog` (hoja: solo `estado`, `git`, `contrato`); no hay ciclo real. Mover el modulo a `crate::changelog` se descarta (cambia la API publica que usa `tests/terminar.rs:595`).

**Fuera de alcance:** TASK-170, el check `carril`, el `CHANGELOG.md` de la raiz, los MEN-2/3/4 aceptados de 057a.

## Lo que el rol no cubrio

Solo arquitectura.
- Criterio 1: si la seccion de un parche debe llevar mas que la linea del PR, sin revisar desde dominio.
- Criterio 2: depende del filtro de F1-3 de `notas_release`, ya cubierto por `notas_de(v0.2.0)`; sin revision de riesgos.
- Criterio 3: que `ok` sea el resultado correcto al escribir solo el CHANGELOG se deduce del contrato (`sin-cambios` = nada escrito, `transaccion.rs:234-237`).
- Criterio 4: texto de las adendas sin contraste de dominio.
- Concurrencia y fallos a mitad del hotfix: confiados al CAS, sin revisar.

## Riesgos aceptados y que los contiene

- Tag puesto y transaccion del CHANGELOG fallida en el hotfix (arquitectura): `Err` antes de la vuelta y repetir rehace la etapa b; sin test de inyeccion de fallo.
- Linea de `finish` con `changelog=` (arquitectura): clave opcional anadida, como `tag=` y `vuelta=` (D1).
- Paso 2 de `release` de `sin-cambios` a `ok` al escribir la seccion (arquitectura): solo si la transaccion escribio algo; repetir sigue `sin-cambios`.
- Fecha UTC con cambio de dia en mitad del test (heredado de 057a).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Todos en `crates/tc2/tests/terminar.rs`, con las secciones esperadas en literal (no con `con_seccion`).
- Criterio 1 (extiende `ciclo_release_hotfix_release_reproducible`): T1 tras `finish 1`, cabecera + `## v0.1.1 (<hoy>)` con la linea del PR del hotfix encima del CHANGELOG de `v0.1.0`, byte a byte, y `changelog=escrito` (mutaciones: sin `publicar` en `hotfix.rs`; llamarlo tras la etapa c; notas vacias); T2 tras `finish 2`, sin cambios y `changelog=sin-cambios` (mutacion: sin idempotencia).
- Criterio 2: T3 tras `release v0.2.0`, su seccion encima y `v0.1.1`/`v0.1.0` intactas byte a byte, sin la vuelta `#13` (mutaciones: regenerar entero, anadir al final, sin el filtro de F1-3).
- Criterio 3: T4 `release_con_el_tag_a_mano_y_sin_seccion_la_escribe`: merge a mano en `main`, tag `v0.1.0` a mano y publicado, `release v0.1.0` con `Nada` sale `ok` con `changelog=escrito` y la plantilla literal (mutaciones: notas vacias en el paso 2; sin `con_changelog` en el paso 2; sin el paso a `Ok`).
- Criterio 4: documentacion; `rg -n "CHANGELOG.md" docs/adr/F1-1-*.md docs/adr/F1-4-*.md docs/adr/F1-11-*.md`.
- Criterio 5: `cargo xtask verificar --perfil rapida`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

- D1. La linea de `finish` de un hotfix lleva `changelog=<escrito|sin-cambios>` como `release` (recomendado).
- D2. El paso 2 de `release` sale `ok` cuando escribe la seccion (recomendado; lo pide el criterio 3).

Respuestas (2026-12-02): opcion recomendada en las dos, por la consigna de Carlos para la cadena del H7.

## Motivo para no trocear

TASK-057b ya es la parte b de un troceo aceptado por Carlos el 2026-12-02; ~30 de sus 70 min son la verificacion rapida. Partirla duplicaria esa verificacion y dejaria el hotfix sin su test de extremo a extremo o el cambio de `con_changelog` repartido entre ramas.

## Criterios de aceptacion de la parte

- [ ] Tras el hotfix `v0.1.1`, su seccion, con la linea del PR del hotfix, queda encima de `v0.1.0` en el `CHANGELOG.md` de la rama de estado (T1), y repetir `finish` no la cambia (T2), en `crates/tc2/tests/terminar.rs`
- [ ] Tras `release v0.2.0` despues del hotfix, su seccion queda encima, sin la vuelta del hotfix, y las de `v0.1.1` y `v0.1.0` siguen intactas byte a byte (T3)
- [ ] Con el tag de la release ya puesto sobre el merge y sin seccion en el CHANGELOG, `tc2 release` sale `ok` con `changelog=escrito` y la escribe (T4)
- [ ] La correspondencia `escrito`/`sin-cambios` vive solo en `crates/tc2/src/release/changelog.rs` (`rg -n "\"escrito\"" crates/tc2/src` da un unico sitio)
- [ ] Las adendas de 2026-12-02 en `docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md` y `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md` nombran `CHANGELOG.md` en la rama de estado y TASK-057, y la fila de `derivados[].escribe` de `docs/adr/F1-11-extensiones-declaradas.md` nombra `tareas/CHANGELOG.md`
- [ ] Cada mutacion del plan de pruebas pone rojo su test
- [ ] `cargo xtask verificar --perfil rapida` en verde
