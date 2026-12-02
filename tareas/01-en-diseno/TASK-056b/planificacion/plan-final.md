# Plan — TASK-056b: orden tc2 release (parte b de TASK-056)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 120 min

Senales: un modulo nuevo con la forma de `finish` (~150 lineas), extraccion de `terminar::integrar` sin cambiar `finish`, una primitiva Git pequena, mover una funcion pura a `distribucion`, textos es/en y 4 tests de integracion con bare local y plataforma doble; verificacion rapida ~30 min.

Orden de construccion (cada paso deja todo en verde):
1. **Extraer el merge comun de `terminar`** (`terminar/mod.rs:129-179`: config -> modelo -> conectar -> PR abierto por rama -> puertas -> merge). Solo cambia la rama «sin PR» (:156-168). Queda en `terminar/mod.rs` como `pub(crate) fn integrar_pr(e, principal, op, (rama, base), sin_pr: impl FnOnce(&dyn Plataforma) -> Result<Option<PrAbierto>, Informe>) -> Result<Option<PrAbierto>, Informe>`. `finish` le pasa su rama de hoy (`es_ancestro` o `sin-pr`); sus claves y orden no cambian. `PUERTAS_SIN_ORIGEN` (`i18n/catalogo/terminar.rs:16-19`) gana el hueco `{orden}` (con `finish`, igual que hoy). `tests/terminar.rs` sigue en verde sin tocar sus asserts.
2. **Primitiva Git** en `git/notas.rs`: `merge_con_segundo_padre(git, dir, op, en, padre) -> Paso<Option<String>>`, sobre un unico parser privado del `log --first-parent --merges` compartido con `notas_release` (formato `%H%x1f%P%x1f%B%x1e`).
3. **Mover `actualizar_cli::comparar`** (`actualizar_cli.rs:45-91` y su test :882-899) a `distribucion` (solo depende de `version_valida`; `distribucion` ya tiene la regla tag-version), actualizando sus 3 llamadas (`actualizar_cli.rs:208`, `:288`, `metricas/agregado.rs:96`), sin `pub use` puente.
4. **`crates/tc2/src/release/mod.rs`**, convergente: `git::traer`; argumento no `es_tag_de_release` -> `uso`; tag ya existente contenido en `origin/main` -> `tag_anotado` sobre su propio commit (`sin-cambios` o publica si faltaba), sin conectar; `ultimo_tag(origin/main)` no menor -> `rechazada motivo=version-no-mayor`; `notas_release(ultimo, origin/develop)` vacias -> `rechazada motivo=nada-que-publicar`; si `origin/develop` ya esta en `origin/main`, camino que solo pone el tag: exige `Quien::Persona` (patron `plan/aprobar.rs:72`; si no, `rechazada motivo=requiere-persona`) y toma el merge con segundo padre `origin/develop`, sin plataforma; si no, `integrar_pr(e, principal, "release", ("develop", "main"), sin_pr)` con `sin_pr` = `abrir_pr("develop", "main", "Release vX.Y.Z", notas)` (idempotente) y `esperando pr=<n>`; con el merge hecho, otro `traer` y el merge con segundo padre el `sha` evaluado; sin merge, `rechazada motivo=merge-no-encontrado` (nunca la punta a ciegas); `tag_anotado(vX.Y.Z, notas(ultimo, padre), merge)`. Linea `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k>`.
5. **Registro y textos**: `lib.rs:143` con `transicion` + `con_plataforma` como `orden_lote_informe` (`lib.rs:637-656`), no `de_una_tarea`. Catalogo `i18n/catalogo/release.rs` registrado en `i18n/catalogo/mod.rs:55`.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `terminar::integrar`: se extrae con base, orden y rama «sin PR» como parametros (copiarlo seria duplicacion IMPORTANTE).
- `git::traer`, `commit_de`, `es_ancestro`, `en_origin`, `REMOTO`; `git::ultimo_tag`, `es_tag_de_release`, `tag_anotado`, `notas_release` (TASK-056a).
- `Plataforma::prs_abiertos`, `abrir_pr`, `estado_puertas`, `merge_pr`: sin operacion nueva; `puertas::modelo_de_base(.., "main")` (`verificacion`, `carril`; sin `revisor_id`).
- `config::de_base`, `revision::Entorno`, `lib.rs::con_plataforma` y `transicion`.
- `actualizar_cli::comparar`, movida a `distribucion`: nunca otro parser semver.
- Tests: `comun::plataforma::{Doble, Parcial}`, `comun::Fixture` (`remoto_y_clon`, `subir_a_develop`, `otro_clon`), el ayudante `finish` y el `mergear` real de `tests/terminar.rs`. El doble `Apuntes`/`Nada` de `tests/terminar.rs:44-80` se mueve a `tests/comun/plataforma.rs` (con apunte de `abrir_pr`) para que lo usen `terminar.rs` y `release.rs` sin copia.

**Se crea nuevo:** `release/mod.rs` (la orden no existe; F1-4 D1a); `merge_con_segundo_padre` (fuera de `lote/primer_padre.rs`, que valida procedencia de lote, no hay buscador de merge por segundo padre); `i18n/catalogo/release.rs`.

**Evitado:** CHANGELOG (TASK-057), hotfix (056c), `.github/workflows/release.yml` (RR-14), publicar el check `carril`; modulo `integracion.rs` nuevo, operacion nueva en `Plataforma`, `base` en `PrAbierto`.

## Lo que el rol no cubrio

Solo arquitectura.
- T6/T6b/T6c: casos limite sin revisar (dos releases a la vez, `develop` que avanza entre merge y tag, PR desde `develop` contra otra base, que pasa el filtro por rama porque `PrAbierto` no lleva base).
- `Quien::Persona`: cubierto por la forma y T6d; que solo la persona mergee lo impone `merge_pr`.
- Textos `en`: los cubre `catalogo_completo` (`i18n/mod.rs:336`).
- Dominio: titulo «Release vX.Y.Z», cuerpo y encaje de la release sin tarea con `carril::politica`.

## Riesgos aceptados y que los contiene

- **El check `carril` no lo publica ningun workflow** (`verificacion.yml:438-439` publica `verificacion`; `revision-ia.yml:702-703`, `revision-ia`; no hay job `carril`), y lo exigen `main` (`puertas.rs:215`) y `develop` (:207): riesgo previo, ya lo arrastra `finish`. En un proyecto real `release` (y `finish`) se quedaria en `esperando`. Lo contienen: la espera sale tal cual sin escribir; `doctor` informa de los checks (`doctor/plataforma.rs:99`); `aplicar-puertas` no impone checks no vistos (`puertas.rs:18-24`). Publicar `carril` va a una tarea aparte (F6).
- Camino que solo pone el tag sin plataforma: guarda `Quien::Persona` y merge con segundo padre exactamente `origin/develop`.
- La extraccion podria cambiar `finish`: `tests/terminar.rs` sigue en verde sin tocar asserts.
- Mover `comparar` toca 3 llamadas: su test se mueve con ella y el compilador detecta cualquier llamada olvidada.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Todo en `crates/tc2/tests/release.rs` (bare local + clon + `otro_clon` que mergea; `Apuntes`/`Nada` desde `comun`).
- T6: (a) sin PR, `abrir_pr("develop", "main", "Release v0.1.0", notas)`, `esperando pr=N`, sin tag; (b) con PR y puertas `ok`, `merge-pr` con el `sha` evaluado, lecturas con `Rol::Persona`, modelo `[verificacion, carril]` con `ID_ACTIONS`, tag sobre el merge de `main` cuyo `^2` es el `sha`, mensaje = notas; (c) repetir con `Nada` da `sin-cambios`. Mutaciones: tag sobre `origin/main` o sobre el `sha`; `modelo_de_base(.., "develop")`; mergear sin `ok`; `abrir_pr` contra `develop`.
- T6b: `1.2.3`, `v1.2`, `v1.2.3-rc1` dan `uso`; con `v0.1.0` publicada, `v0.1.0` en otro commit y `v0.0.9` dan `version-no-mayor`; todo con `Nada`. Mutaciones: `>=`, quitar `es_tag_de_release`.
- T6c: sin merges nuevos, `nada-que-publicar` con `Nada`. Mutacion: quitar la comprobacion de notas vacias.
- T6d: merge ya hecho y sin PR: el agente recibe `requiere-persona` sin tag; la persona, `ok` con el tag sobre ese merge. Mutaciones: quitar o invertir la guarda.
- Textos: `catalogo_completo` con `release.rs` registrado.
- No regresion: `tests/terminar.rs` y el test de `comparar` en `distribucion`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. Mover `comparar` a `distribucion` (recomendado).
2. Camino que solo pone el tag: merge con segundo padre exactamente `origin/develop`; si no, `merge-no-encontrado` (recomendado).
3. Mover `Apuntes`/`Nada` a `tests/comun/plataforma.rs` (recomendado).
4. Check `carril`: aceptar el `esperando` y el aviso de `doctor` aqui y dar de alta aparte la tarea que lo publique (recomendado).
5. Titulo «Release vX.Y.Z» y cuerpo del PR = mensaje del tag = notas (recomendado).

Respuestas (2026-12-02): opcion recomendada en las cinco, por la consigna de Carlos para la cadena del H7; la tarea que publique `carril` se anota como seguimiento pendiente de crear.

## Motivo para no trocear

TASK-056b ya es una parte del troceo de TASK-056 aceptado por Carlos el 2026-12-02. De sus 120 min, ~30 son la verificacion rapida. Separar la extraccion de `integrar` de la orden dejaria un refactor sin el segundo usuario que lo justifica y duplicaria esa verificacion.

## Criterios de aceptacion de la parte

- [ ] T6, T6b y T6c en verde en `crates/tc2/tests/release.rs`, con bare local y plataforma doble
- [ ] T6d en verde: el camino que solo pone el tag rechaza al agente con `requiere-persona` sin poner el tag, y con la persona lo pone sobre el merge
- [ ] Cada mutacion de T6, T6b, T6c y T6d deja su test en rojo
- [ ] `release` registrada en `crates/tc2/src/lib.rs` sin `de_una_tarea`, con `i18n/catalogo/release.rs` registrado y `catalogo_completo` en verde
- [ ] `terminar` usa la funcion comun `integrar_pr` (sin copia en `release`) y `crates/tc2/tests/terminar.rs` sigue en verde sin modificar sus asserts
- [ ] `comparar` vive en `distribucion` con su test y sin `pub use` puente
- [ ] `cargo xtask verificar --perfil rapida` en verde
