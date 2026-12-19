---
formato: 2
id: "TASK-164"
titulo: "Regla 4D: Seleccion"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-164-regla-4d-seleccion"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2478041
tokens_implementacion: 22989054
tokens_revision: 12695282
creado: "2026-11-26"
actualizado: "2026-11-28"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

avisos de ilegibles sin --plugin, agentes del proyecto, el test de orden del catálogo que de verdad repite la selección y comentarios al día. (docs/auditoria-4d-2026-11-25.md, ola 14)

## Criterios de aceptacion
- [ ] 4D-70 (Duplicacion IMPORTANTE, crates/tc2/src/seleccion/catalogo.rs:227) corregido y comprobado contra el informe: Caso A5-01, parcial. Sin --plugin, los skills ilegibles de inventario::leer no llegan a avisos (crates/tc2/src/seleccion/orden.rs:121-131)
- [ ] 4D-71 (Desviacion MENOR, crates/tc2/src/seleccion/orden.rs:124) corregido y comprobado contra el informe: Caso A5-04, abierto. Los agentes del proyecto siguen sin entrar en el catálogo
- [ ] 4D-72 (Disfraz IMPORTANTE, crates/tc2/src/seleccion/mod.rs:1113) corregido y comprobado contra el informe: El comentario promete repetir la selección con el catálogo en otro orden, pero solo compara Catalogo::nuevo(rs) con cat; una seleccion que dependa del orden sigue en verde. El vector hash (:1072, :1111) se rellena y no se lee. Absorbe A5-13
- [ ] 4D-73 (Disfraz MENOR, crates/tc2/tests/seleccion.rs:96) corregido y comprobado contra el informe: 7 de los 10 estratos solo se comparan con la tabla dorada generada por el propio código (crates/tc2/tests/fixtures/seleccion-taskcodetwo/tabla.md), con la columna de comprobación a mano vacía: es caracterización, no corrección
- [ ] 4D-74 (Desviacion MENOR, crates/tc2/src/tarea/modelo.rs:65) corregido y comprobado contra el informe: Caso A3-07, abierto. El comentario dice que el modelo no tiene el roles ampliado de F1-15, y sí lo tiene (modelo.rs:283-301)

## Resultado

Que se hizo, por ID, en el orden del plan (74, 72, 73, 71, 70; rutas
relativas a `crates/tc2/`):

- **4D-74 — `771ccb6`.** El comentario de `src/tarea/modelo.rs` pasa a «Sin
  `zonas` (F1-17) ni `hito` (F1-18): se conservan como claves desconocidas»
  (el `roles` ampliado ya esta en `Roles`/`Rol`). `src/plan/heuristica.rs`:
  «el tope de `hotfix` es un maximo» (el codigo hace `n.min(ROLES_HOTFIX)`).
  Solo comentarios, comprobados leyendo el codigo.
- **4D-72 — `5bbe145`.** `la_muestra_del_adr_se_reproduce` (`src/seleccion/mod.rs`):
  el vector `hash` (escrito y nunca leido) pasa a `primera`, con la terna
  entera de cada tarea y sus entradas; se construyen `cat2` e `inv2` con las
  entradas (y los plugins) invertidas, se comprueba que `cat2.huella()` e
  `inv2.huella()` son las originales y se repite `tres(...)` en las 10 tareas
  comparando con `primera`. `Tres` gana `#[derive(Debug, PartialEq)]`.
- **4D-73 — `d272cff`.** `tests/seleccion.rs::diez_tareas_de_taskcodetwo`:
  aserciones propias para `rust-y-workflow` (`rust-wasm-reviewer` en revision y
  senal `puertas-seguridad:ruta:.github/**`), `puertas-sin-ruta`
  (`puertas-seguridad` en `dominios-diseno` y ninguna senal `puertas-seguridad:ruta:`)
  y `simple-sin-dominio` (`complejidad == simple`, dominios de diseno y de
  revision `ninguno`). `seguimiento`, `H2`, `H6` y `sustituto-H5` van en un
  brazo explicito de «solo caracterizacion»; el `_ => {}` pasa a
  `otro => panic!("estrato sin regla: {otro}")`. La comprobacion de senal es
  `fn tiene_senal(c, f)` con la constante `SENAL_GITHUB`, compartida por
  `toca-github`, `rust-y-workflow` y `puertas-sin-ruta`. La doc del modulo dice
  que estratos tienen asercion propia.
- **4D-71 — `74454f4`.** `catalogo::de_base` (`src/seleccion/catalogo.rs`):
  un solo `ls-tree` con los pathspecs `.claude/skills` y `.claude/agents`; el
  cierre de filtro se sustituye por `fn de_ruta(ruta) -> Option<(Tipo, &str)>`
  privado (`skills/<n>/SKILL.md` y `agents/<n>.md`, sin subcarpeta, `.md` sin
  distinguir mayusculas); un solo lote de `leer_blobs`. Un agente entra como
  `Entrada{Agente, nombre_de(..), Proyecto}` y nunca pasa por `recurso_de` (al
  inventario, no al catalogo). Docs de `catalogo.rs`, `Lectura::entradas` y
  `orden.rs` actualizadas. Test: `catalogo::tests::de_base_lee_los_agentes_del_proyecto`
  (repo de `git::prueba`: entra `mi-agente` desde `mi-agente.MD` con origen
  `Proyecto`, no entran `sub/x.md` ni `nota.txt`, el bloque yaml `rol: revisor`
  del agente no lo mete en el catalogo y la skill si).
- **4D-70 — `cde6e58`.** `fn avisos_de_ilegibles(i: &[Incidencia])` en
  `src/seleccion/orden.rs`, unico sitio que arma `ilegible:<motivo>:<id>`; la
  usan la rama `--plugin` (sustituye al `format!` en linea) y la rama sin
  `--plugin` sobre `l.ilegibles` de `inventario::leer`. Doc de `Fuentes::avisos`
  actualizada. Test: `tests/revisoras.rs::sin_plugin_skills_ilegibles_dan_aviso`
  (`<claude>/skills` escrito como fichero, sin `--plugin`: sale
  `ilegible:no-se-lee:skills`).
- **`439e24f`**: `cargo fmt --all` sobre el test de 4D-71 (commit aparte de formato).

**Divergencias con el plan:**

1. Un commit de formato (`439e24f`) aparte de los cinco por ID.
2. 4D-72: la repeticion de la seleccion con `cat2`/`inv2` no se pone en rojo
   por si sola con ningun mutante de orden probado (M1b, M1c, M1d abajo):
   `seleccionar` solo consulta el inventario con `contiene` y ordena lo que
   elige, y en la muestra cada tarea elige como mucho una revisora de dominio
   mas la generica. Lo que detecta un `Catalogo::nuevo` o un `Inventario::nuevo`
   que dependa del orden son las aserciones de huella (M1, M1e). La repeticion
   se deja porque es lo que pide el plan y la PoC de F1-15, pero hoy no
   discrimina mas que las huellas.
3. 4D-73: siguen 4 de 10 estratos (`seguimiento`, `H2`, `H6`, `sustituto-H5`)
   solo como caracterizacion, como dice el plan; ahora explicito y con
   `panic!` para un estrato nuevo sin regla. La columna «Comprobado a mano
   (Carlos)» sigue vacia: no la puede rellenar un agente.
4. `tiene_senal` toma un predicado para servir tambien a `puertas-sin-ruta`
   (ausencia de cualquier `puertas-seguridad:ruta:`), ademas de los dos estratos
   que cita el plan.

**Tabla dorada:** no cambio (`tests/fixtures/seleccion-taskcodetwo/tabla.md`
intacta y en verde): el repo del test no tiene base y no hay ilegibles en su
carpeta de Claude Code.

**Visto fuera del plan (sin tocar):**

- `plan/mod.rs:413` descarta `f.avisos` (ya anotado en el plan), asi que los
  `ilegible:` nuevos no llegan a la fase de diseno.
- Los avisos `nombre-distinto` (`Lectura::avisos`) no llegan a ninguna de las
  dos ramas de `fuentes` (ya anotado en el plan).
- Sin `--plugin`, las skills de los plugins se leen dos veces
  (`inventario::leer` y `catalogo::de_instalados`); los ilegibles solo se toman
  de la primera, asi que no se repiten avisos (riesgo aceptado del plan).
- `inventario::leer_carpetas` (disco) y `catalogo::de_ruta` (arbol git)
  expresan la misma regla de nombres (`<n>/SKILL.md`, `<n>.md` sin distinguir
  mayusculas) sobre fuentes distintas; no se pueden unificar sin un puerto de
  listado comun, fuera de esta tarea.

**Suite:** `cargo fmt --all` (un cambio, commit `439e24f`), `cargo clippy
--workspace --all-targets -- -D warnings` sin avisos, `cargo test --workspace
--no-fail-fast`: **929 pasados, 0 fallidos, 13 ignorados** (51 suites), sin
relanzar nada.

## Autorrevision

- 4D — 439e24f: helper buscado, usos buscados, criterios citados, 4 tests mutados
  - M1 (4D-72): quitar `entradas.sort()` en `Inventario::nuevo`. ROJO:
    `la_muestra_del_adr_se_reproduce` (huella del inventario). Restaurado.
  - M1b (4D-72, informativo): M1 y sin la asercion de huella del inventario.
    VERDE: la seleccion no depende del orden del inventario. Restaurado.
  - M1c (4D-72, informativo): quitar `entradas.sort()` en `Catalogo::nuevo` sin
    la asercion de huella del catalogo. VERDE. Restaurado.
  - M1d (4D-72, informativo): M1c y ademas sin `self.sel.revisoras.sort()` y
    sin las dos huellas. VERDE (ver divergencia 2). Restaurado.
  - M1e (4D-72): quitar `entradas.sort()` en `Catalogo::nuevo` con las
    huellas puestas. ROJO: `la_muestra_del_adr_se_reproduce` (huella del
    catalogo). Restaurado.
  - M2 (4D-73): patron `**/*.rs` de la fixture de `rust-wasm-reviewer` a
    `**/*.rsx`. ROJO: `diez_tareas_de_taskcodetwo` en `rust-y-workflow`
    (TASK-053). Restaurado.
  - M3 (4D-73): toda senal se etiqueta `ruta:` en `dominios::dominios`. ROJO:
    `diez_tareas_de_taskcodetwo` en `puertas-sin-ruta` (TASK-118). Restaurado.
  - M4 (4D-73): `Senal::Palabra` casa siempre si el texto dice «intermitente».
    ROJO: `diez_tareas_de_taskcodetwo` en `simple-sin-dominio` (TASK-128).
    Restaurado.
  - M5 (4D-73): estrato ficticio `H7` en `estratos.txt`. ROJO:
    `estrato sin regla: H7`. Restaurado.
  - M6a (4D-71): quitar el pathspec `.claude/agents`. ROJO:
    `de_base_lee_los_agentes_del_proyecto`. Restaurado.
  - M6b (4D-71): el agente tambien pasa por `recurso_de`. ROJO: mismo test
    (`mi-agente` en el catalogo). Restaurado.
  - M6c (4D-71): `de_ruta` acepta subcarpetas. ROJO: mismo test (entra `x`).
    Restaurado.
  - M7 (4D-70): quitar `avisos_de_ilegibles` de la rama sin `--plugin`. ROJO:
    `sin_plugin_skills_ilegibles_dan_aviso`. Restaurado.
- rust-wasm-reviewer — 640c669
- rust-wasm-reviewer — 2989e25
- 4D ronda 2 — 2989e25: helper buscado (Fixture::subir_a_develop, revisoras), usos buscados, IMP-1 y MEN-1 citados, 2 mutantes
  - A (IMP-1): `fuentes` descarta los agentes de la base. ROJO:
    `agente_del_proyecto_cuenta_solo_desde_la_base`. Restaurado.
  - B (IMP-1): sin el filtro `origen != Proyecto`. ROJO: el mismo test. Restaurado.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T19:09:44Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T19:20:48Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T19:20:52Z | start | automatico | persona | 0.19.0 |
| 2026-11-27T20:30:46Z | review | automatico | persona | 0.19.0 |
| 2026-11-28T21:35:46Z | review | automatico | persona | 0.19.0 |
| 2026-11-28T22:36:43Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T19:20:46Z | diseno | agente:a49fab454d0156f5f | 80 | 100343 | 2348771 | 28847 | 60 | 2478041 | - | - |
| 2026-11-27T20:30:46Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 22 | 8283 | 9563617 | 3846 | 0 | 9575768 | - | - |
| 2026-11-27T20:30:46Z | implementacion | agente:a74ce667f7ab06987 | 172 | 407563 | 12958808 | 46743 | 17 | 13413286 | - | - |
| 2026-11-27T21:21:38Z | revision | agente:aa300fe3cd325d531 | 124 | 195765 | 9530516 | 38280 | 15 | 9764685 | 1 | rust-wasm-reviewer |
| 2026-11-28T22:01:18Z | revision | agente:aa90d98ceba815266 | 64 | 222175 | 2688170 | 20188 | 5 | 2930597 | 2 | rust-wasm-reviewer |

## Duracion

- Estimada: 50 min
- Real (de la rama abierta al cierre con merge, sin pausas): 1636 min
- Paso de la hora: 1636 min reales frente a 50 estimados
- Cierre (finish): 2114 s, de 2026-11-28T22:01:29Z a 2026-11-28T22:36:43Z
