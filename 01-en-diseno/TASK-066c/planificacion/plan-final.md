# Plan — TASK-066c: recorrido, fases de solape, abandono/reasignacion y merge (parte c de TASK-066)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 70 min (de la rama abierta al cierre con merge; senales: 1 fichero de test extendido `crates/tc2/tests/equipo.rs`; 3 de `comun` tocados (`remoto.rs`, `plataforma.rs`/nuevo `terminar.rs`, `mod.rs`); 2 tests migrados sin cambiar aserciones (`solape.rs`, `terminar.rs`); 1 capa (tests); 3 criterios; 0 codigo de produccion). Pasa de 60 porque la Regla 4D obliga a sacar a `comun` los ayudantes privados de `terminar.rs` y `solape.rs` en vez de copiarlos (~20 min).

Motivo para no trocear (decision de Carlos, 2026-12-12): solo 10 min por encima de la hora; una parte mas anadiria otra ronda de revision y otro cierre.

El recorrido `equipo::recorrido_de_tres_personas` sigue: altas → tablero → toma → tablero → **solape** → tablero → **abandono** → tablero → **merge** → tablero. Cada fase es un metodo de `Equipo` con su nombre en los mensajes de fallo.

**Cambios en `Equipo`:**
- `fase_altas` devuelve tambien las otras dos tareas con su rama: `Altas { unica, otras: [(id, rama); 2] }` (`valor(linea, "rama")` de `new ok`).
- Ordenes en serie sin el «ssh» con registro: `Equipo::tc2` se apoya en un privado `tc2_con(entorno, login, args)` y se anade `en_serie(login, args)` sobre `f.entorno_ssh()`.
- Reparto fijo: ana toma la mas baja de `otras` (X) y beto la mas alta (Y), sea quien sea el ganador de la toma.

**Fase solape:**
1. ana: `start X`, `tocar(X, ["src/x/a.rs"], publicar)`.
2. beto: `start Y`, `tocar(Y, ["src/x/b.rs"], publicar)` y `start Y` otra vez: codigo 0, `solape-modulos=X:src/x`, sin `solape-ficheros`, una sola linea `aviso:` con `X`, `@ana` y `src/x`.
3. beto: `tocar(Y, ["src/x/a.rs"], publicar)` y `start Y`: `solape-ficheros=X:src/x/a.rs`, `solape-asignados=X:@ana` y `aviso:` con `X`, `@ana` y `src/x/a.rs`.
4. Rama publicada: lo fija la escena (sin `push` no hay aviso, precedente `solape.rs::c6`); no se repite.

**Fase abandono** (`dias_sin_actividad: 1` en la configuracion de `Equipo::nuevo`):
1. carla en un terminal (`como_persona_en` con `Quien::Persona(cuenta(1003, "carla"))` y `ahora + 2 dias`): `dejar_en(e, X, Some("carla"))` → `reasignar ok`, `asignado-anterior=ana`, `asignado_a: {id: 1003, login: "carla"}` en el bare.
2. carla por el binario: `start X` codigo 0; su `refs/heads/<rama X>` es la cabeza que publico ana (`merge-base --is-ancestor`, patron de `liberar.rs::c3`).
3. ana por el binario: `review X` → 3, `motivo=de-otra-persona`, `asignado=carla`, punta del bare sin cambios («ajena» del criterio = `de-otra-persona`, `src/ciclo/operacion.rs:8`, `src/revision/mod.rs:262-265`).
4. Heredada: carla `new "Tarea heredada"` (TASK-004); se siembra `asignado_a: "ana@x.com"` con `remoto::editar`; carla en persona, `ahora` real: `dejar_en(e, TASK-004, Some("carla"))` → `ok`, `asignado-anterior=ana@x.com`, sin esperar dias.
5. `tablero_igual("abandono")` compara sin la clave `ya-no-tuyas`; aparte, solo el clon de ana tiene `ya-no-tuyas=[X]` en `status --json`.

**Fase merge:**
- Y (beto) y X (carla) a `en-revision` con `comun::terminar::a_revision` (transaccion `Revisar`, `## Resultado` relleno, informe verde con `GuardarRevision`, cada una por su dueno).
- T1 = Y: `terminar::terminar_en` con `Apuntes { puertas: Ok, mergear: Some(..) }` → `ok`, rama Y antecesora de `develop` en el bare.
- T2 = X: `terminar_en` con `Apuntes { puertas: Rechazada motivo=check-rojo }` → `Rechazada`, `motivo=check-rojo`, `doble.merges` vacio, X en `en-revision`, rama X fuera de `develop`, punta de estado sin cambios.

**Orden:** 1) `comun::remoto::tocar` (sale de `solape.rs`) y `como_persona_en` (`--test solape --test liberar` verde); 2) `comun::terminar` con `a_revision`, `pr_de`, `mergear`, `finish_con` (salen de `terminar.rs`; `--test terminar` verde); 3) `equipo.rs`: `en_serie`, `Altas`, configuracion y fases solape, abandono y merge (`--test equipo` verde).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- **Tal cual**: `Fixture::{equipo, punta, publicado, crudo, git_remoto, git_ssh, entorno_ssh, otro_clon}`, `Preparar`, `remoto::{editar, cuenta, worktree}`, `comun::{correr, valor, claves_json, sin_hora}`, `comun::plataforma::{Apuntes, Doble}`, `tc2::ciclo::dejar_en`, `tc2::terminar::terminar_en`, `revision::{Revisar, GuardarRevision}`, `hallazgos::InformeTarea`, `CONFIG_REVISOR` (sin `revisor_id`, `finish` da `puertas-sin-origen`).
- **Se mueve a `comun` con migracion**: `tocar` de `tests/solape.rs` a `comun/remoto.rs`; `en_revision`, `en_revision_sin_informe` (parte posterior al `start`), `pr_de`, `mergear` y `lanzar` de `tests/terminar.rs` a un nuevo `comun/terminar.rs` (`a_revision(f, g, clon, id, quien)`, `finish_con(g, dir, quien, p, orden)`). `terminar.rs` conserva alta, `start` y commit propios; ninguna asercion cambia.
- **Se extiende**: `remoto::como_persona` sobre un nuevo `como_persona_en(dir, entorno, cuenta, ahora, op)` (firma actual sin cambio); `Equipo::tc2` con `tc2_con`; `tablero_igual` quita `claves["ya-no-tuyas"]` (de cada clon: `src/tablero.rs:634-639`, `711-716`).
- **Gemelos nombrados y no migrados**: `liberar.rs::trabajar` (otro contrato: nombre de fichero, fecha, devuelve sha); `revision.rs::review_como` (mismo `revision::Entorno` con `esperas`; migrarlo es Diluvio aqui, MENOR declarado); `envejecer` (`liberar.rs`) no se usa: reescribe filas publicadas.
- **Nuevo**: `Altas` y `en_serie`, locales a `equipo.rs`.

## Lo que el rol no cubrio

- C1: que el ganador de la toma coincida con ana o beto (se aserta por clave, no la igualdad del `solape` completo).
- C2: reglas de negocio de quien puede reasignar (dominio); orden interno de comprobaciones de `Revisar::aplicar` (se supone dueno antes que otras puertas; mirar al implementar); si `start` de carla da `ok` o `sin-cambios` (se aserta codigo 0 y rama).
- C3: si `terminar_en` funciona con `origin` en la URL de GitHub del «ssh» falso (en `terminar.rs` es ruta local); si falla, la fase merge usa un clon con `f.git_remoto()`.
- Roles de riesgos y testing: no lanzados.

## Riesgos aceptados y que los contiene

- Fila de `reasignar` fechada 2 dias en el futuro: mas alla de `MARGEN_FUTURO`, `actividad_conocida` la ignora y el resultado es igual en los tres clones; lo contiene `tablero_igual` tras la fase.
- Recorrido acumulado: un fallo en solape tapa abandono y merge; lo contiene el nombre de la fase en cada mensaje.
- `config.yml` con `dias_sin_actividad: 1` y `CONFIG_REVISOR` desde el arranque cambia lo que ven altas y toma; lo contiene que esas fases sigan verdes.
- Refactor de `terminar.rs`: lo contiene el paso 2 del orden (verde sin tocar aserciones).
- `review_como` sin migrar: MENOR declarado en `## Resultado`.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Ningun `#[test]` nuevo: las tres fases entran en `equipo::recorrido_de_tres_personas`, ya **PESADO** (~30 s mas ~20 procesos `tc2`). `cargo test -p tc2 --test equipo`; `--test solape --test liberar --test terminar` verdes sin cambiar aserciones (regresion de las migraciones).

- **C1 solape** (`fase_solape`, 1): aviso de carpeta y luego de fichero, cada uno con X, `@ana` y la ruta. Mutaciones: `solape::calcular` sin modo de carpeta; `misma_persona` siempre verdadero.
- **C2 abandono** (`fase_abandono`, 1): `reasignar ok` con `asignado-anterior=ana`; rama de carla igual a la cabeza de ana; `review` de ana con 3 `de-otra-persona asignado=carla`; heredada `ok` con `asignado-anterior=ana@x.com`; `ya-no-tuyas` solo en ana. Mutaciones: `Reasignar::aplicar` recrea la rama o `start` la parte de `develop`; `Dejar::permiso` exige los dias al heredado; `Revisar` deja pasar a quien no es dueno.
- **C3 merge** (`fase_merge`, 1): T1 `ok` y mergeada; T2 `Rechazada check-rojo`; `merges` vacio; X en `en-revision`; punta de estado sin cambios. Mutacion: `terminar` ignora `estado-puertas` rechazada y llama a `merge-pr`.

## Lo que necesita decision de una persona

Decisiones tomadas por Carlos el 2026-12-12 (fase de diseno):
- Duracion: **70 min, entera, sin trocear** (motivo arriba).
- Abandono: **reloj adelantado**: `dias_sin_actividad: 1` y carla reasigna en persona con `ahora + 2 dias` (precedente `src/ciclo/mod.rs:997`); no se usa `envejecer` (reescribe filas publicadas).
- Heredada: **se siembra como dato** con `remoto::editar` (`asignado_a: "ana@x.com"`, precedentes `liberar.rs::c12`, `roadmap.rs:468`); la reasignacion va sin atajos. Migrar desde una 0.16 es de F9-2.
- Aviso de solape: **se acepta la carpeta** (`src/x`) cuando el fichero es otro de la misma carpeta; con el mismo fichero el aviso nombra el fichero. Exigir el fichero seria cambio de producto (F3-11).
- Decididas por quien orquesta, en linea con 066a y 066b: el lado persona de `liberar`/`reasignar` va por la biblioteca (`como_persona`), porque el binario solo da persona con un token real; «ajena» = `motivo=de-otra-persona`; `ya-no-tuyas` se excluye de `tablero_igual` y se aserta aparte.
