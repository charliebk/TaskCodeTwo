# Informe de revision — TASK-056b (ronda 1)

- Commit revisado: e9884e9b7be8c2c9485eb008ab992cd8af06c5f3
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-056b-r1)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/release/mod.rs:79 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/release/mod.rs:155 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/release.rs:119 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — el atajo «tag ya publicado» da `sin-cambios` con un tag que no esta sobre el merge de la release

`release/mod.rs:79-84`: el atajo da por publicada la release si el commit del tag es ancestro de `origin/main` (`es_ancestro(c, main)`) y `develop` no trae merges desde el tag. Pero «ancestro de main» incluye cualquier commit que entro por el segundo padre de un merge, p. ej. la punta de `develop`. El tag de una release debe estar sobre el merge de `main` (C-tag sobre el merge, nunca otro commit), y el atajo no lo comprueba.

Reproduccion (sonda temporal en el clon, ya descartada): remoto con un merge `--no-ff` de `feature/a` en `develop`; `v0.1.0` anotado y publicado sobre `origin/develop` (error previo de una persona).
1. `release v0.1.0` con el PR `develop`->`main` abierto y en verde: mergea (`merge-pr` con el `sha`) y acaba `rechazada motivo=existe-en-otro-commit donde=local pr=12`; `main` ya tiene el merge (ver MEN-1).
2. Repetir `release v0.1.0` como persona: `release sin-cambios tag=v0.1.0 commit=4c07fe65c9ba`. El commit es la punta de `develop` (segundo padre del merge), no el merge de `main`: la orden dice «convergido» y el tag sigue donde no debe, sin aviso.

Refuerzo: el mutante que quita `es_ancestro(c, main)` del atajo (M4) sobrevive a los 5 tests de `release`; ese guardia no tiene test. Correccion sugerida: exigir que `c` sea un commit del primer padre de `origin/main` (o, mas estricto, un merge de `main`) en vez de un ancestro cualquiera, y un test con el tag sobre la punta de `develop`.

### MEN-1 — el merge de `main` se hace antes de saber que el tag no se podra poner

`release/mod.rs:155-187`: un tag con ese nombre ya existente (local o en el remoto) en otro commit solo se descubre en `tag_anotado`, despues de `merge-pr`. En la sonda de IMP-1 el merge a `main` queda hecho y la orden acaba `rechazada existe-en-otro-commit`. Es irreversible y evitable (la comprobacion es barata y previa). Se arregla quitando el tag a mano, por eso MENOR; seria bueno comprobarlo en el paso 3 (rechazo `tag-existe-en-otro-commit` antes de abrir o mergear).

### MEN-2 — huecos de test: dos mutantes sobreviven

Mutados con rutas absolutas en el clon (`release/mod.rs`), `cargo test -p tc2 --test release`:
- M4 (quitar `es_ancestro(c, main)` del atajo): sobrevive (ver IMP-1).
- M10 (`(pr.sha, ..)` -> `(develop, ..)` en el padre del merge): sobrevive, porque en T6 `develop` no avanza tras evaluar el PR y `sha == develop`; si `develop` avanzara entre la lectura de puertas y el merge, la busqueda del merge usaria otro padre y daria `merge-no-encontrado`. Falta un test con `develop` avanzando tras el PR.
- M6 (quitar `if !t.resultado.es_exito()`) sobrevive pero es casi equivalente: el informe sigue siendo `rechazada`, solo se pierde el motivo en la salida.
Los 8 mutantes restantes (tag sobre la punta de `main` en lugar del merge, sin exigir persona, sin la guarda de notas del atajo, version igual aceptada, siempre PR, sin `nada-que-publicar`, sin `ultimo`) mueren.

## Correccion: respuestas a lo pedido

- ¿Camino que ponga el tag sin merge verificado o sobre la punta? No: el tag va sobre `merge_con_segundo_padre(origin/main, padre)`; con la punta de `main` en su lugar (M1) falla T6. Sin ese merge, `merge-no-encontrado`. La unica excepcion es el atajo (IMP-1), que no pone tag nuevo pero da por bueno uno que ya existe.
- ¿Se puede mergear sin puertas ok? No: `integrar_pr` evalua `estado_puertas` con el `sha` y mergea con ese `sha`; el test (a) con puertas `esperando` no mergea ni etiqueta. Sin origen de puertas, `puertas-sin-origen` antes de conectar. `merge_pr` de la plataforma exige persona.
- ¿Solo-tag exige persona de verdad? Si: `Quien::Persona` en el paso 4; sin el (M2) falla T6d. Sin plataforma.
- ¿Dos releases compitiendo? La apertura del PR es idempotente y el merge lleva el `sha` evaluado, asi que el segundo rechaza en plataforma; el tag es idempotente por commit. Sin hallazgo.
- ¿`develop` avanza entre merge y tag? El tag busca el merge por el segundo padre `pr.sha`, no por la punta: bien. Si el tag falla tras el merge y `develop` avanza, un reintento abre otro PR (la release nueva incluye lo posterior y el primer merge queda sin tag propio): comportamiento aceptable, anotado sin hallazgo.

## Regla 4D

- Duplicacion: cumple. `comparar`, `partes_version` y `comparar_pre` solo existen en `distribucion` (grep: unica `fn comparar` de versiones; la de `roadmap/mod.rs:423` es otra cosa); la copia vieja de `actualizar_cli` no queda, ni su test; las 3 llamadas apuntan a `distribucion::comparar`. `integrar_pr` y el parser `merges_del_primer_padre` son comunes. `release_en`/`terminar_en` y `orden` parecidos son el patron de orden del proyecto, no copia de logica.
- Desviacion: cumple con la divergencia declarada en la autorrevision (atajo solo si `develop` no trae merges nuevos), sujeta a IMP-1.
- Diluvio: cumple.
- Disfraz: cumple. El `else` de `integrar_pr` inalcanzable en `release/mod.rs:134` devuelve un error comentado, no un `unwrap`.

## Ejecucion

- `cargo test -p distribucion`, `-p tc2 --lib -- git:: terminar:: release::` (35 ok), `--test release` (5 ok), `--test terminar` (8 ok), `--test actualizar_cli` (12 ok). La primera vez `actualizar_cli` fallo por no tener compilados los ejemplos `tc2_falso`/`gh_falso` al filtrar (`cargo build -p tc2 --examples` y repetido: verde); es entorno, no hallazgo. Sin «Acceso denegado».

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/tag.rs y crates/tc2/src/git/remoto.rs (`tag_anotado`, `ultimo_tag`, `es_tag_de_release`, `fetch`): para razonar el atajo y el orden de comprobaciones del tag (IMP-1, MEN-1).
- crates/tc2/src/plataforma/github.rs (`merge_pr`): para confirmar que el merge exige persona y el `sha`.

Veredicto propuesto: aprobada-con-correcciones (corregir IMP-1 con su test; MEN-1 y MEN-2 a criterio).

## Correcciones y decisiones (orquestador)

- IMP-1: corregido en b4288471 y 86c09e3c: el atajo exige que el tag este sobre un merge del primer padre de origin/main (`git::es_merge_del_primer_padre`, sobre el parser comun); test `release_con_el_tag_fuera_del_merge_de_main_no_converge`; el mutante del guardia viejo sale en rojo.
- MEN-1: aceptado: un tag homonimo en otro commit solo se detecta tras el merge; la orden acaba `existe-en-otro-commit` sin mover el tag y el merge a main es el que se pidio. Comprobarlo antes del merge queda como mejora aparte.
- MEN-2: corregido en 86c09e3c: en T6(b) develop avanza tras el merge; el mutante `develop` en vez de `pr.sha` sale en rojo. El de `es_exito` es casi equivalente y se deja.
