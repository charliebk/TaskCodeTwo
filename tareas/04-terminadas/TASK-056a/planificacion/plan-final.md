# Plan — TASK-056: F7-3 release y hotfix con tag y notas desde los PR

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 90 min (parte a del troceo; la tarea entera estimaba 345 min)

Senales: tres partes de 90, 120 y 135 min (implementacion, verificacion rapida ~30 min y revision 30-45 min cada una); toca `review` y `finish`, crea `release` y anade tres primitivas en `git/`. El hotfix cambia el contrato de `finish`. Va troceada (ver `## Troceo`).

Se reutiliza todo y se crea una sola orden. **`hotfix` no es un comando nuevo**: ADR F1-3, decision 2, fila `hotfix`: `tc2 new --tipo hotfix` + `start` + `review` + `finish`. Ya funcionan `alta.rs:187` (`--tipo hotfix`) y `toma::base_de` (`toma/mod.rs:249-287`, rama `hotfix/` desde el ultimo tag de `origin/main` o su punta). Falta que `review` y `finish` acepten la base `main` cuando la rama es `hotfix/*` (hoy `carril-no-soportado` en `revision::rama_y_base`, `revision/mod.rs:214`).

1. **Primitivas Git** (parte a), en `crates/tc2/src/git/`: `ultimo_tag(g, dir, op, "origin/main") -> Paso<Option<String>>` (el `for-each-ref --merged --sort=-v:refname --count=1` de `toma::base_de`, que pasa a llamarla); `notas_release(g, dir, op, desde: Option<&str>, hasta: &str) -> Paso<Vec<String>>` (merges del primer padre en `desde..hasta`, omitiendo los de segundo padre ya contenido en `desde` con `git::es_ancestro`, divergencia 1 de F1-3; cada merge da el titulo del PR y su `#N`/`!N` por una funcion pura, con respaldo al asunto); `tag_anotado` gana `mensaje` (hoy el mensaje es el nombre, `git/tag.rs:75`).
2. **`tc2 release vX.Y.Z`** (parte b), modulo nuevo `crates/tc2/src/release/mod.rs` con la forma de `terminar/mod.rs`, convergente: `git::traer`; version valida (`distribucion::version_valida`) y mayor que `ultimo_tag` (`actualizar_cli::comparar`); tag ya sobre un merge de `origin/main` -> `sin-cambios`; PR abierto de `develop`: si no hay, `abrir_pr("develop", "main", "Release vX.Y.Z", notas)` y `esperando`; si hay, `estado_puertas` con `puertas::modelo_de_base(.., "main")` y en verde `merge_pr(n, sha)`; tras otro `traer`, `tag_anotado(vX.Y.Z, <merge de origin/main con segundo padre sha>, notas(ultimo_tag..sha))`. Sin merges nuevos: `rechazada motivo=nada-que-publicar`. Linea: `release ok tag=vX.Y.Z commit=<c> pr=<n> notas=<k>`.
3. **Hotfix por `review` y `finish`** (parte c): `rama_y_base` admite `main` solo con rama `hotfix/`; `terminar::integrar` en un hotfix mergea en `main` con las puertas de `main`, pone el tag de parche (`ultimo_tag` + 1) con la nota de ese merge, abre la vuelta `abrir_pr(rama, "develop", titulo_pr(t), cuerpo_pr(t))` y, con la vuelta en verde, la mergea y solo entonces escribe `terminada`. Cada ejecucion avanza lo que puede y repetir converge.
4. **Textos i18n** es/en (`i18n/catalogo/release.rs` y entradas en `terminar.rs`).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `git::tag_anotado` (idempotente, rechaza tag en otro commit): se extiende con el mensaje.
- La busqueda del ultimo tag de `toma::base_de` (:268-286): se mueve a `git::ultimo_tag` y la usan `start`, `release` y `finish` (copiarla daria dos «ultimo tag»).
- `git::traer`, `commit_de`, `es_ancestro`, `en_origin`, `REMOTO`.
- `Plataforma::prs_abiertos`, `abrir_pr`, `estado_puertas`, `merge_pr` (`plataforma/mod.rs:417-466`): sin operacion nueva.
- `puertas::modelo_de_base` (:335) para `main` y `develop`.
- La forma de `terminar::integrar` (`terminar/mod.rs:129-179`): si `release` queda igual, se extrae `integrar` con la base como parametro en vez de copiarlo.
- `revision::titulo_pr`/`cuerpo_pr` (:111-126) para el PR de vuelta.
- `actualizar_cli::comparar` y `distribucion::version_valida` (se recomienda mover `comparar` a `distribucion`; nunca otro parser semver).
- `carril::politica` (:337-358) ya tiene las filas `release` y `hotfix`: no se toca.
- Tests: `comun::plataforma::{Doble, Parcial}`, el patron `Apuntes` con `mergear` real en el bare (`tests/terminar.rs:44-73`), `comun::Fixture`, `git::prueba::{carpeta, aislar, sh}`.

**Se crea nuevo:** `git::notas_release` (`lote/primer_padre.rs:33` valida procedencia de lote y falla ante merges ajenos; solo comparten un `git log --first-parent`); el modulo `release/` (la orden no existe; F1-4 D1a).

**Desviacion evitada:** sin CHANGELOG ni fichero de notas (TASK-057, que consumira `notas_release`); sin tocar `.github/workflows/release.yml` (RR-14). **Diluvio evitado:** sin comando `hotfix`, sin operacion nueva en `Plataforma`, sin objeto «GitHub Release».

## Lo que el rol no cubrio

Solo arquitectura. Sin revisar: riesgos (dos releases a la vez, vuelta del hotfix con conflicto, release con `develop` en rojo: preguntas abiertas del ADR F1-3), dominio (calculo de version, quien lanza la release, si necesita tarea) y testing fino.
- «Release reproducible en un repo de pruebas»: cubierto con remotos bare locales y plataforma doble (T7); no contra GitHub ni GitLab reales.
- «Cumple F7-3 y sus requisitos» (RF-53, RR-06, RF-26, decisiones de F1-3): cubierto salvo la firma de tags por una persona de la lista (F1-10, D3a): `tag_anotado` usa `-a`, no `-s`.

## Riesgos aceptados y que los contiene

Todos de arquitectura.
- El check `carril` puede no estar publicado por ningun workflow: `release` se quedaria en `esperando`; la espera sale tal cual sin escribir. Comprobar antes de usarlo en un proyecto real.
- Mensaje de merge distinto (p. ej. `merge_commit_template` propio de GitLab): respaldo al asunto del merge.
- Hotfix en `main` con el tag o la vuelta fallidos: la tarea sigue `en-revision`; cada paso es idempotente y el estado se escribe al final.
- Merge al que colgar el tag no encontrado: `rechazada`, nunca el tag sobre la punta a ciegas.
- El camino «merge hecho, falta el tag» no llama a la plataforma: `release` exige `Quien::Persona` antes de poner el tag.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Repos git reales (bare local + clon) y plataforma doble, sin red.
- CA-a1: T1 (unitario `git/`: `v0.1.0`, `v0.10.0`, `v0.9.0` en `main` y `v9.9.9` fuera dan `v0.10.0`; sin tags `None`; mutaciones: `refname` en vez de `-v:refname`, sin `--merged`); T2 (tests de `start` con hotfix en `tests/toma.rs` siguen en verde).
- CA-a2: T3 (historia del PoC 3 de F1-3: las notas de v0.2.0 omiten la vuelta del hotfix; mutacion: quitar el filtro `es_ancestro`); T4 (formato puro con mensajes de GitHub, GitLab, 0.16 y uno desconocido; mutaciones: patron `#N`/`!N`, respaldo).
- CA-a3: T5 (el tag anotado lleva las notas; repetir con otro mensaje da `sin-cambios`; mutacion: `-m tag`).
- CA-b: T6 en `tests/release.rs` (abre el PR con notas y `esperando`; en verde `merge-pr` con el `sha` evaluado y tag sobre el merge; tercera vez `sin-cambios` sin plataforma; mutaciones: tag sobre `origin/main`, mergear sin `ok`); T6b (version no mayor o invalida: `rechazada`/`uso` sin conectar); T6c (sin merges nuevos: `nada-que-publicar`).
- CA-c: T7 (ciclo completo: dos tareas a `develop`, release v0.1.0, hotfix con v0.1.1 y vuelta, release v0.2.0; arboles iguales, v0.1.1 sin trabajo posterior, v0.2.0 con la correccion, notas sin repetidos; mutaciones: sin vuelta, parche no +1, `terminada` antes de la vuelta); T8 (`feature/*` contra `main` sigue `carril-no-soportado`).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. Version: la da la persona (`tc2 release v1.2.0`) y el hotfix calcula parche + 1 (recomendado); no semver desde los PR.
2. Hotfix sin tags previos en `main`: `rechazada motivo=sin-release-previa` (recomendado).
3. Release sin tarea propia (recomendado; depende de que `carril` acepte un PR `develop`->`main` sin tarea).
4. Notas en la descripcion del PR de release y en el mensaje del tag, sin fichero en el repo (recomendado); enmienda la fila `notas-release` del ADR F1-4 («reescribe el mismo fichero»).
5. El hotfix pasa a `terminada` solo con la vuelta a `develop` mergeada (recomendado).
6. Sin comando `hotfix` (recomendado); enmienda la fila del ADR F1-4 (D1a) que lo pone en la superficie publica.
7. Troceo en tres partes.

Respuestas (Carlos, 2026-12-02): 7) trocear en a, b y c; 4 y 6) aceptadas, enmendando el ADR F1-4 con una adenda (va en la parte a). 1, 2, 3 y 5: opcion recomendada (consigna de la cadena del H7).

## Troceo

### Parte a: primitivas Git de tag y notas

Duracion estimada: 90 min

Entrega: `git::ultimo_tag` (con `start` ya usandola), `git::notas_release` con el filtro de F1-3 y el formato de las tres plataformas, y `tag_anotado` con mensaje. Sin orden nueva todavia.

- [ ] T1 y T2 en verde: el ultimo tag es el de mayor version contenido en `origin/main` y `start` de un hotfix no cambia (tests en `crates/tc2/src/git/` y `crates/tc2/tests/toma.rs`)
- [ ] T3 y T4 en verde: las notas de v0.2.0 omiten la vuelta del hotfix y el formato reconoce `#N`, `!N` y el respaldo
- [ ] T5 en verde: el tag anotado lleva las notas y repetirlo da `sin-cambios`
- [ ] Cada mutacion de T1 a T5 deja su test en rojo
- [ ] Adenda en `docs/adr/F1-4-*.md`: sin comando `hotfix` (basta `new --tipo hotfix` + `start`/`review`/`finish`, F1-3) y las notas de la release en la descripcion del PR y en el mensaje del tag, sin fichero en el repo (el fichero es el CHANGELOG de TASK-057), con el motivo y la fecha
- [ ] `cargo xtask verificar --perfil rapida` en verde

### Parte b: orden tc2 release

Duracion estimada: 120 min

Entrega: la orden `release` registrada en `lib.rs` con textos es/en: abre el PR `develop`->`main` con las notas, mergea por la plataforma con las puertas de `main` y pone el tag anotado sobre el merge; repetirla converge.

- [ ] T6, T6b y T6c en verde en `crates/tc2/tests/release.rs`, con bare local y plataforma doble
- [ ] El camino que solo pone el tag exige `Quien::Persona`, con un test
- [ ] Sin textos que falten en el catalogo `en` (test de i18n)
- [ ] `cargo xtask verificar --perfil rapida` en verde

### Parte c: hotfix por review y finish y release reproducible

Duracion estimada: 135 min

Entrega: `review` y `finish` aceptan `hotfix/*` contra `main`; `finish` mergea en `main`, pone el tag de parche, abre y mergea la vuelta a `develop` y solo entonces escribe `terminada`; test de ciclo completo que demuestra la release reproducible.

- [ ] T7 en verde: ciclo release -> hotfix -> release en un bare local, con arboles iguales, la correccion presente y notas sin repetidos
- [ ] T8 en verde: otra rama contra `main` sigue saliendo `carril-no-soportado`
- [ ] `crates/tc2/tests/terminar.rs` y `crates/tc2/tests/revision.rs` siguen en verde, salvo el test que esperaba el rechazo de `hotfix/`, que se adapta
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-02: TASK-056a, TASK-056b, TASK-056c, todas en la misma rama. Este plan es el de TASK-056a; las demas partes se planifican al empezarlas.

## Motivo para no trocear mas

TASK-056a ya es una parte del troceo de TASK-056 aceptado por Carlos. De sus 90 min, unos 30 son la verificacion rapida; partirla otra vez dejaria primitivas sueltas sin valor propio y duplicaria esa verificacion.
