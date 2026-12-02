# Plan — TASK-057: F7-4 CHANGELOG generado al publicar, no en cada cierre

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 80 min (parte a del troceo; la tarea entera estimaba 150 min)

Senales: 2 llamadas en `release`, 1 en el hotfix, un modulo nuevo pequeno y puro, cambio de firma de `tag_sobre_merge` (2 llamadores), tests de extremo a extremo con bare local que extienden `tests/terminar.rs:550`, dos adendas de ADR, verificacion (~30 min por parte) y revision (30-60 min por parte). Pasa de 60: ver `## Troceo`.

**Forma (decision D1): el CHANGELOG.md vive en la rama de estado `taskcodetwo/tareas`, junto a `ROADMAP.md`, no en las ramas de codigo; lo escribe la transaccion de estado de quien publica, al final de `tc2 release` y en la etapa b del hotfix de `finish`.** Evidencia: `ROADMAP.md` ya vive ahi y se regenera sin mergearse (F1-1 decision 3; `estado/mod.rs:58-60`), precisamente para acabar con los conflictos entre ramas (F1-1:17, RR-11; la auditoria externa H8 propone lo mismo para el CHANGELOG, `AUDITORIA-EXTERNA-2026-11-13.md:81`). La rama de estado no exige PR (`puertas.rs:224-229`); escribe la persona que lanza `release`/`finish`, por el punto unico de escritura (CAS sin force). Las ramas de codigo no cambian: ninguna tarea toca CHANGELOG.md, el arbol de `main` sigue siendo el de `develop` (RF-42, RR-07) y `verificacion.yml` sigue reconociendo la release como PR `develop`->`main` (:133, :191).

1. `estado::CHANGELOG = "CHANGELOG.md"` junto a `estado::ROADMAP` (`estado/mod.rs:60`).
2. Modulo `crates/tc2/src/release/changelog.rs`: funcion pura `con_seccion(actual: Option<&str>, tag, fecha, notas: &[String]) -> Option<String>` (inserta `## vX.Y.Z (AAAA-MM-DD)` con sus `- <nota>` delante del primer `## `; sin fichero, con la cabecera fija; seccion ya presente, `None`); `struct PublicarChangelog { tag, fecha, notas }` que implementa `estado::Operacion` (`estado/transaccion.rs:94`) con `exige_red() = true` (nunca pendiente, fuera del catalogo de `lib.rs:822`); `pub(crate) fn publicar(g, dir, catalogo, tag, notas) -> Informe` sobre `estado::transaccion(&Contexto::nuevo(g, dir, catalogo, None), &op)` como `estimacion/mod.rs:224`.
3. `terminar::tag_sobre_merge` (`terminar/mod.rs:208`) devuelve las notas (`Vec<String>`) en vez de su numero: el CHANGELOG lleva exactamente las lineas del tag, calculadas una vez.
4. `release/mod.rs` llama a `changelog::publicar` tras el tag del paso 5 y en la convergencia del paso 2 (`:76-81`, notas de `notas_release(ultimo_tag(<c>^1), <c>^2)`), con `changelog=<escrito|sin-cambios>` en la linea.
5. `terminar/hotfix.rs` llama a `changelog::publicar` entre la etapa b (tag) y la c (vuelta); si falla, `Err` antes de la vuelta y repetir lo rehace.
6. Adendas: F1-1 decision 3 (la rama de estado gana `CHANGELOG.md`) y F1-4 fila `notas-release` (el fichero es el CHANGELOG de TASK-057, en la rama de estado).

Formato estable (test de comparacion exacta):

```
# Changelog

Lo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.

## v0.2.0 (2026-12-02)
- TASK-010 informes (#4)
```

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `git::notas_release` y `linea_de_merge` (unica fuente de las lineas); `terminar::tag_sobre_merge` (se extiende para devolver las notas); `git::ultimo_tag`; `terminar::merge_en_main`, `integrar_pr`, `abrir_esperando` sin cambios.
- `estado::transaccion` + `Contexto::nuevo(.., None)` (precedente `estimacion/mod.rs:224`), `Operacion`, `Cambio`: unico punto de escritura de la rama de estado.
- `crate::fecha::hoy()` y el patron `con_fecha` (`alta.rs:328`) para fijar la fecha en tests.
- Tests: `ciclo_release_hotfix_release_reproducible` (`tests/terminar.rs:550`), `release_en_verde`, `notas_de`, `rama_estado`, `merge_en_develop`, doble de `tests/comun`, `git::prueba`.

**Se crea nuevo:** `release/changelog.rs` (no hay formateador de un documento de versiones; como modulo propio lo usan release y hotfix); `estado::CHANGELOG` (el nombre una sola vez).

**Descartado:** orden `tc2 changelog`, primitiva Git u operacion de plataforma nuevas; `roadmap::transaccion_con_roadmap` (regeneraria el ROADMAP sin motivo); tocar `verificacion.yml`, `carril` o TASK-170; tocar el `CHANGELOG.md` de la raiz de este repo (taskctl 0.16, RR-14).

**Alternativas descartadas:** (b) PR `changelog/vX.Y.Z`->`develop` (la puerta de `develop` exige `revision-ia`, otra espera y verificacion, y su merge se cuela en las notas); (c) rama `release/vX.Y.Z`->`main` (contradice F1-3 D3a, rompe `verificacion.yml:133/191`, el arbol de `main` dejaria de ser el de `develop`).

## Lo que el rol no cubrio

Solo arquitectura.
- «Sin conflictos entre ramas»: la forma lo garantiza (las ramas de codigo no llevan el fichero); concurrencia (dos releases, release y hotfix a la vez en la rama de estado) confiada al CAS, sin revisar.
- «Cumple F7-4 y sus requisitos» (RF-52: «CHANGELOG por tarea y por version, generado desde los PR al publicar»): sin revisar desde dominio si «por tarea» queda cubierto con las lineas de PR (`TASK-NNN` en el titulo), ni si un CHANGELOG fuera de la raiz de `main` es lo esperado (D1).
- Formato (fecha UTC, cabecera, orden) sin validar con dominio. Migracion del CHANGELOG de proyectos de la 0.16: fuera de alcance (F1-12).

## Riesgos aceptados y que los contiene

- El CHANGELOG no esta en la raiz de `main` (arquitectura): las mismas lineas estan en el tag y en el PR de release, y hay URL fija `.../blob/taskcodetwo/tareas/CHANGELOG.md` como el ROADMAP (D1).
- Tag puesto y transaccion del CHANGELOG fallida (arquitectura): convergencia por el paso 2 (release) y por repetir la etapa b (hotfix), con test.
- Fecha en UTC (H23 de la auditoria) (arquitectura): mismo `fecha::hoy()` que `creado` (D2).
- Edicion a mano en la rama de estado (arquitectura): la cabecera dice que no se edita y la deteccion mira solo la linea exacta del encabezado.
- `exige_red() = true` (arquitectura): test unitario que lo fija.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Formato estable (unitarios en `release/changelog.rs`): 1) sin fichero, cabecera y seccion byte a byte (mutaciones: cabecera, formato del encabezado, guion); 2) con `## v0.1.0`, `v0.1.1` encima y el resto identico (mutaciones: anadir al final, regenerar entero); 3) seccion ya presente da `None` (mutacion: sin idempotencia).
- La release lo genera (extiende `ciclo_release_hotfix_release_reproducible`): 4) tras `release v0.1.0`, la plantilla con `notas_de(v0.1.0)` (mutaciones: sin `publicar` en el paso 5, notas de otro rango); 5) `ls-tree origin/main` = `ls-tree origin/develop` y ninguno con `CHANGELOG.md` (mutacion: escribirlo en una rama de codigo); 6) repetir no deja commit nuevo y sale `changelog=sin-cambios` (mutacion: escribir siempre).
- El hotfix lo actualiza: 7) seccion de `v0.1.1` encima de `v0.1.0` (mutacion: sin `publicar` en `hotfix.rs`); 8) tras `release v0.2.0`, su seccion encima sin la vuelta del hotfix y las anteriores intactas (mutacion: notas sin el filtro de F1-3 o sin `ultimo`).
- Convergencia: 9) con el tag puesto a mano y sin CHANGELOG, `release` sale `ok` y lo escribe (mutacion: sin `publicar` en el paso 2).
- Paralelo: 10) dos tareas cerradas con `finish` no tocan `CHANGELOG.md` en ningun commit de `develop` ni de la rama de estado (mutacion: `publicar` en el `finish` normal).

Formato y release llevan 3 tests cada uno: cada uno cubre una mutacion distinta.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

- D1. Donde vive el CHANGELOG: (a) en la rama de estado junto a `ROADMAP.md` (recomendado); (b) en la raiz de `develop` con un PR previo; (c) rama `release/vX.Y.Z`->`main`. Con (b) o (c) el plan se rehace.
- D2. Fecha del encabezado: UTC con `fecha::hoy()` (recomendado) o sin fecha.
- D3. El `CHANGELOG.md` de la raiz de este repo no se toca (taskctl 0.16-0.20, RR-14; su retirada va con el relevo F1-12) (recomendado).
- D4. Troceo en dos partes (recomendado) o de una vez.

Respuestas (Carlos, 2026-12-02): D1 (a) rama de estado; D4 trocear en a y b. D2 y D3: opcion recomendada (consigna de la cadena del H7).

## Troceo

### Parte a: CHANGELOG en la rama de estado al publicar una release

Duracion estimada: 80 min

Entrega: el modulo `release/changelog.rs` (funcion pura y operacion de estado), la constante `estado::CHANGELOG`, `tag_sobre_merge` devolviendo las notas y la llamada en el paso 5 de `tc2 release` con `changelog=` en la linea; tras esta parte `tc2 release vX.Y.Z` deja la seccion en la rama de estado y ninguna rama de codigo lleva el fichero.

- [ ] Unitarios de `con_seccion` en `crates/tc2/src/release/changelog.rs`: comparacion exacta sin fichero, insercion encima de una seccion existente con el resto identico, e idempotencia (`None`)
- [ ] Tras `release v0.1.0` en el bare local, el `CHANGELOG.md` de la rama de estado es igual byte a byte a la plantilla con las lineas del mensaje del tag
- [ ] Tras la release, el arbol de `origin/main` es igual al de `origin/develop` y ninguno contiene `CHANGELOG.md`
- [ ] Repetir `release v0.1.0` no deja commit nuevo en la rama de estado y sale `changelog=sin-cambios`
- [ ] Dos tareas cerradas en paralelo con `finish`: ningun commit de `origin/develop` ni de la rama de estado toca `CHANGELOG.md`
- [ ] `cargo xtask verificar --perfil rapida` en verde

### Parte b: hotfix, convergencia y adendas de ADR

Duracion estimada: 70 min

Entrega: la llamada a `changelog::publicar` en la etapa b del hotfix de `finish`, la escritura en la convergencia del paso 2 de `release` y las adendas en F1-1 y F1-4 que nombran `CHANGELOG.md` en la rama de estado.

- [ ] Tras el hotfix `v0.1.1`, su seccion, con la linea del PR del hotfix, queda encima de `v0.1.0` en el `CHANGELOG.md` de la rama de estado
- [ ] Tras `release v0.2.0` despues del hotfix, su seccion queda encima, sin la vuelta del hotfix, y las de `v0.1.1` y `v0.1.0` siguen intactas byte a byte
- [ ] Con el tag de la release ya puesto sobre el merge y sin seccion en el CHANGELOG, `tc2 release` sale `ok` y la escribe
- [ ] Las adendas de 2026-12-02 en `docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md` y `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md` nombran `CHANGELOG.md` en la rama de estado y TASK-057
- [ ] `cargo xtask verificar --perfil rapida` en verde

Suposiciones no verificadas: que `estado::transaccion` acepta una operacion sin `TASK-NNN` que escribe en la raiz otra ruta distinta de `ROADMAP.md` (mirar `config/validar.rs:382`, que reserva `ROADMAP.md`); que el lector de tareas (`estado/tareas.rs:291`) ignora `CHANGELOG.md` como ignora `ROADMAP.md`; que en el paso 2 `<c>^2` es el `develop` mergeado.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-02: TASK-057a, TASK-057b, todas en la misma rama. Este plan es el de TASK-057a; las demas partes se planifican al empezarlas.

## Motivo para no trocear mas

TASK-057a ya es una parte del troceo de TASK-057 aceptado por Carlos. De sus 80 min, unos 30 son la verificacion rapida; partirla otra vez dejaria el formateador sin su primer uso y duplicaria esa verificacion.
