# Plan — TASK-056c: hotfix por review y finish y release reproducible (parte c de TASK-056)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 135 min

Senales: ~45 min de implementacion (guarda de `rama_y_base`, dos extracciones a `terminar`, flujo del hotfix, textos), ~30 min de tests (T7 es un ciclo largo en un bare), ~30 min de verificacion rapida y 30-45 de revision. Toca `revision`, `terminar`, `release` (solo extraccion), `distribucion` y el doble `Apuntes`; no `Plataforma` ni el esquema de `tarea.md`.

Comprobado: `tarea::base_de` ya da `main` para `hotfix/*` (`tarea/modelo.rs:99-105`); `base:` solo admite `lote/*` (:83); `review` abre el PR contra la base de `rama_y_base` (`revision/mod.rs:240`, `:299`); el unico freno es `rama_y_base` (:214).

1. **Guarda** (`revision/mod.rs:201-224`): `main` se rechaza solo si la rama no empieza por `hotfix/`. Constante `tarea::PREFIJO_HOTFIX` junto a `PREFIJO_LOTE` (`modelo.rs:76`), usada en `base_de` (:102), `rama_y_base` y `carril.rs:348`. Se reescriben `CARRIL_NO_SOPORTADO` (`i18n/catalogo/revision.rs:17-18`, `terminar.rs:9-10`).
2. **Extracciones comunes a `terminar`**, junto a `integrar_pr` (precedente de lo comun de finish y release; `terminar` no pasa a depender de `release`): `pub(crate) fn tag_sobre_merge(g, p, op, (tag, padre), notas_hasta, ultimo, esperas) -> Paso<(Informe, usize)>` (= `release::poner_tag`, `release/mod.rs:172-192`, con el `hasta` de las notas como parametro; `MERGE_NO_ENCONTRADO` pasa a `catalogo/terminar.rs` con `{orden}`) y `pub(crate) fn abrir_esperando(pl, op, (rama, base, titulo, cuerpo), diag) -> Informe` (= `release::abrir`, :153-167, sin ramas fijas). `release` las llama sin copia.
3. **`distribucion::siguiente_parche(v) -> Option<String>`** junto a `comparar` (`distribucion/src/lib.rs:182`) sobre `partes_version`.
4. **Flujo del hotfix** en `crates/tc2/src/terminar/hotfix.rs` (`fn integrar(e, principal, t, rama)`), llamado desde `terminar::paso` cuando la base es `main`; cada etapa la decide el estado de Git:
   - a. Rama aun no en `origin/main`: sin `ultimo_tag(origin/main)`, `rechazada motivo=sin-release-previa` sin conectar; si hay, `integrar_pr(e, p, NOMBRE, (rama, "main"), sin_pr)` (`sin-pr`) y `git::traer`.
   - b. Tag: `M = merge_con_segundo_padre(origin/main, padre)` (`pr.sha` recien mergeado u `origin/<rama>`); `ultimo = ultimo_tag(M^1)`; tag `siguiente_parche(ultimo)` con `tag_sobre_merge(..., notas_hasta = M, ...)` (idempotente).
   - c. Rama aun no en `origin/develop`: `integrar_pr(e, p, NOMBRE, (rama, "develop"), sin_pr)` con `sin_pr` = `abrir_esperando(rama, "develop", titulo_pr(t), cuerpo_pr(t))`, y `esperando vuelta=<n> tag=<t>`.
   - d. Solo despues, el paso 4 de siempre (`Terminar` con las exigencias de 055a/055c), worktree y `develop` al dia.
   Linea `finish ok id=... rama=hotfix/... [pr=<n>] tag=vX.Y.Z [vuelta=<n>] worktree=... develop=...`.
5. Textos es/en en `catalogo/terminar.rs`: `SIN_RELEASE_PREVIA`, `ESPERANDO_VUELTA`.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `terminar::integrar_pr` (dos etapas de merge del hotfix, sin copia); `git::ultimo_tag`, `merge_con_segundo_padre`, `notas_release`, `tag_anotado`, `traer`, `es_ancestro`, `en_origin`, `commit_de`, `actualizar_principal`; `distribucion::comparar`/`partes_version`; `revision::titulo_pr`/`cuerpo_pr`; `puertas::modelo_de_base` (dentro de `integrar_pr`).
- Tests: `en_revision`, `en_revision_sin_informe`, `en_revision_con_hueco` (`tests/terminar.rs:54-121`) ganan los argumentos de alta (`--tipo hotfix`) y la rama, sin copiarse (el hotfix cumple `## Resultado` y `## Regla 4D`); el constructor de `Entorno` de `finish()` se generaliza para lanzar `release::orden` (sin copiar `release_con`); dobles `Apuntes`/`Nada`.

**Duplicacion que se quita:** `release::poner_tag` y `release::abrir` pasan a `terminar`; el literal `"hotfix/"` a constante.

**Se crea nuevo:** `terminar/hotfix.rs` (ningun flujo encadena merge, tag y vuelta); `distribucion::siguiente_parche` (no existe); `Apuntes::prs_abiertos` deja fuera los PR ya mergeados (como la plataforma real).

**Evitado:** CHANGELOG (TASK-057), publicar `carril`, comando `hotfix`; campo `base` en `PrAbierto`, operacion nueva en `Plataforma`.

## Lo que el rol no cubrio

Solo arquitectura. Sin revisar: riesgos (vuelta con conflicto, release a la vez que el hotfix, release entre el merge del hotfix y su tag), dominio (parche sobre el ultimo tag antes del merge, `sin-release-previa`) y testing fino.
- T7 con bare local y plataforma doble, no contra plataformas reales.
- T8: `base:` no admite `main`, asi que «otra rama contra main» solo se construye en memoria: test unitario.
- El test que esperaba el rechazo de `hotfix/` es `rama_y_base_de_la_tarea` en `src/revision/mod.rs:585-594`: se adapta.

## Riesgos aceptados y que los contiene

Todos de arquitectura.
- `PrAbierto` sin base e `integrar_pr` busca el PR por rama: lo contiene que la etapa la decida el estado de Git (la vuelta solo con la rama ya en `origin/main`). Un PR `hotfix -> develop` abierto a mano antes del merge en `main` se evaluaria con las puertas de `main` y no se mergearia en `main`.
- Merge en `main` hecho y tag o vuelta fallidos: la tarea sigue `en-revision`; etapas idempotentes y estado al final.
- Sin merge con segundo padre `padre`: `merge-no-encontrado`; el tag nunca sobre la punta.
- Check `carril` sin publicar (seguimiento aparte): el hotfix quedaria en `esperando` en un repo real.
- El camino «merge hecho, falta el tag» no exige `Quien::Persona` (decision 1).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Repos reales (bare y clon) y plataforma doble, sin red.
- CA1, T7 `ciclo_release_hotfix_release_reproducible` en `tests/terminar.rs`: dos merges en `develop`, `release v0.1.0`, hotfix `--tipo hotfix` + `start` (sale de `v0.1.0`), correccion, `Revisar`, `GuardarRevision`, `## Resultado`; `finish` 1 mergea en `main`, pone `v0.1.1` sobre `M` con su nota y sale `esperando vuelta=<n>` (tarea `en-revision`); `finish` 2 mergea la vuelta y `terminada`; `finish` 3 con `Nada` `sin-cambios`; `release v0.2.0`. Comprueba arboles de `v0.1.1` (= `v0.1.0` + correccion) y `v0.2.0` (= develop, con correccion), notas de `v0.1.1` una sola y de `v0.2.0` sin repetir el hotfix ni su vuelta. Mutaciones: sin vuelta; `terminada` antes de la vuelta; parche sin +1 o +1 en el menor; `ultimo_tag(origin/main)` en vez de `M^1`; `notas_hasta = padre`.
- CA1, T7b: sin tags en `main`, con `Nada`, `sin-release-previa` sin escribir ni conectar. Mutacion: quitar el chequeo.
- CA1, T7c (unitario en `distribucion`): `siguiente_parche("0.1.9") == "0.1.10"`, invalida `None`. Mutacion: +1 en el menor, concatenar texto.
- CA2, T8 (unitario, adaptando `rama_y_base_de_la_tarea`): `hotfix/task-001-uno` da `Ok((rama, "main"))` con `con_lote` a `true` y `false`; `feature/...` con `base = main` da `carril-no-soportado`. Mutaciones: sin la condicion `hotfix/`; `&&` por `||`.
- CA3, T9 en `tests/revision.rs`: `review` de un hotfix abre el PR contra `main`. Mutacion: base `develop` fija.
- CA3: el resto de `tests/terminar.rs`, `tests/release.rs` y `tests/revision.rs` en verde sin tocar asserts.
- CA4: `cargo xtask verificar --perfil rapida`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. Tag del hotfix sin plataforma (merge hecho, falta el tag) sin exigir `Quien::Persona` (recomendado: la version no la elige quien llama y `Terminar` limita la orden al dueno).
2. Base del parche `ultimo_tag(M^1)` (recomendado).
3. Mover `poner_tag` y `abrir` de `release` a `terminar` (recomendado).
4. `Apuntes` deja de listar los PR mergeados (recomendado; confirmar que ningun test depende de lo contrario).

Respuestas (2026-12-02): opcion recomendada en las cuatro, por la consigna de Carlos para la cadena del H7.

## Motivo para no trocear

TASK-056c ya es la parte c del troceo de TASK-056 aceptado por Carlos. Partirla en «guarda de review» y «finish del hotfix» dejaria PR contra `main` que `finish` no sabe cerrar (estado intermedio sin valor) y repetiria verificacion y revision.

## Criterios de aceptacion de la parte

- [ ] T7 en verde en `crates/tc2/tests/terminar.rs`: ciclo release -> hotfix -> release en un bare local, con arboles iguales, la correccion presente y notas sin repetidos; la tarea queda `terminada` solo tras mergear la vuelta
- [ ] T7b en verde: hotfix sin tags previos en `main` da `rechazada motivo=sin-release-previa` sin conectar ni escribir
- [ ] T7c en verde: `distribucion::siguiente_parche` suma uno al parche y da `None` con una version invalida
- [ ] T8 en verde: `hotfix/*` contra `main` se admite y otra rama contra `main` sigue saliendo `carril-no-soportado`
- [ ] T9 en verde: `review` de un hotfix abre el PR contra `main`
- [ ] `crates/tc2/tests/terminar.rs`, `crates/tc2/tests/revision.rs` y `crates/tc2/tests/release.rs` siguen en verde, salvo `rama_y_base_de_la_tarea`, que se adapta
- [ ] Sin copias en `crates/tc2/src/release/mod.rs`: `poner_tag` y `abrir` viven solo en `terminar` como `tag_sobre_merge` y `abrir_esperando`
- [ ] Cada mutacion del plan de pruebas deja su test en rojo
- [ ] Sin textos que falten en el catalogo `en` (test de i18n)
- [ ] `cargo xtask verificar --perfil rapida` en verde
