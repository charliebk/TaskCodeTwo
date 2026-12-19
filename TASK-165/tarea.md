---
formato: 2
id: "TASK-165"
titulo: "Regla 4D: init, desinstalar y doctor"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-165-regla-4d-init-desinstalar-y-doctor"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1914779
tokens_implementacion: 10518764
tokens_revision: 5190976
creado: "2026-11-26"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Accion, Paso y Hecho compartidos, avisos de hooks en un ayudante, un solo envoltorio del fallo de publicar con su test y los restos de doctor. (docs/auditoria-4d-2026-11-25.md, ola 15)

## Criterios de aceptacion
- [x] 4D-75 (Duplicacion IMPORTANTE, crates/tc2/src/init/mod.rs:188) corregido y comprobado contra el informe: Caso A7-01, parcial. Siguen copiados entre init y desinstalar los métodos de Accion (init/mod.rs:188-226 frente a crates/tc2/src/desinstalar/mod.rs:213-251), impl Paso (:269-280 frente a :303-314) y struct Hecho (:292-308 frente a :328-344); el plan de...
- [x] 4D-76 (Diluvio MENOR, crates/tc2/src/init/mod.rs:228) corregido y comprobado contra el informe: Caso A7-08, abierto. linea() y json() repiten extra y comun(); desinstalar/mod.rs:264-276 ya lo resuelve
- [x] 4D-77 (Duplicacion IMPORTANTE, crates/tc2/src/desinstalar/maquina.rs:483) corregido y comprobado contra el informe: El bloque de avisos de hooks (hooks_con_tc2 y Accion ajeno con motivo nombra-tc2) está copiado en crates/tc2/src/desinstalar/proyecto.rs:338-348
- [x] 4D-78 (Desviacion MENOR, crates/tc2/src/init/aplicar.rs:160) corregido y comprobado contra el informe: Si falla publicar, el diagnóstico se envuelve dos veces en FALLO_AL_APLICAR (init/mod.rs:451 y :499-503) y stderr repite el mensaje; ningún test cubre ese fallo
- [x] 4D-79 (Diluvio MENOR, crates/tc2/src/doctor/plataforma.rs:301) corregido y comprobado contra el informe: Vuelve a buscar la lectura de RAMA_CHECKS que ya se buscó en :277-282
- [x] 4D-80 (Diluvio MENOR, crates/tc2/src/doctor/recursos.rs:41) corregido y comprobado contra el informe: Casos A5-11 y A5-12, abiertos. Dos enums Estado con un match que traduce (doctor/mod.rs:55-64) y los dos bucles de skills y agentes (recursos.rs:162-190)

## Resultado

Que se hizo, por ID, en el orden del plan (76, 75, 77, 78, 79, 80; rutas
relativas a `crates/tc2/`):

- **4D-76 — `6b2dcaf`.** `src/init/mod.rs`: `Accion::comun` pasa a
  `comun<R>(&self, f)` con `motivo` y `orden` dentro, como en desinstalar;
  `linea()` y `json()` solo llaman a `comun`; se borran las dos copias de
  `extra`.
- **4D-75 — `f472093`.** `src/plan_dato.rs`: `trait Decision` (`APLICA`,
  `PENDIENTE`, `texto`), `struct Accion<D, E, X>` (con `nueva`, `con_efecto`,
  `motivo`, `orden` y `comun(mas, f)`), un solo `impl Paso` y `Hecho<A>` con
  `solo`. En `init` y `desinstalar`: `pub type Accion`, `pub type Hecho`,
  `struct Extra` con lo propio (`propuesta`, `diagnostico`, `faltan` /
  `sha`, `bloquea`), `impl Decision` y `#[derive(Default)]` con `#[default]
  Ninguno` en los dos `Efecto`. `crea` y `borra` desaparecen en favor de
  `con_efecto` (D1). Los accesos pasan a `a.extra.*`. Se borran los dos
  `impl Paso`, las dos structs `Hecho` y los dos bloques de metodos de
  `Accion` (no `linea`/`json`/`aviso`/`salida_en`, que son de cada orden).
  Los tests de `plan_dato` usan ya el `Accion` real con una `Decision` de
  prueba (se quita la linea falsa `L`) y se anade
  `comun_lleva_motivo_orden_y_las_claves_de_la_orden`.
- **4D-77 — `afac8f1`.** `desinstalar::avisos_de_hooks(settings, valor) ->
  Vec<Accion>` (junto a `orden_borrar`); `maquina.rs` y `proyecto.rs` hacen
  `v.extend(avisos_de_hooks(..))`. Test `avisos_de_hooks_uno_por_hook_que_nombra_tc2`
  (cubre tambien el lado `--proyecto`, que no tenia test).
- **4D-78 — `7b445d9`.** `init/aplicar.rs::ramas_raiz`: el fallo de publicar
  devuelve `Informe` con `externo("refs/heads/{r}: {ultimo}")` (D2);
  `FALLO_AL_APLICAR` queda solo en `init/mod.rs`. Test
  `tests/init.rs::fallo_al_publicar_un_solo_envoltorio` (bare con
  `hooks/pre-receive` que hace `exit 1`).
- **4D-79 — `eb842b2`.** `doctor/plataforma.rs`: `let de_checks = ...find(..)`
  una sola vez y las dos lecturas parten de ella.
- **4D-80 — `324e02f`.** `recursos::Estado` gana `texto()` y las docs de las
  dos variantes; `doctor::Estado` pasa a `pub use crate::recursos::Estado`
  (D3); se borra el `match` de `doctor/recursos.rs::hallazgo`; los dos
  bucles pasan a `fn de_roles(fuente, r) -> impl Iterator<Item = Recomendado>`.
  Test `de_roles_ordena_skills_agentes_y_lanzador`.

**Divergencias con el plan:**

1. `private_interfaces`: el alias `pub type Accion` con `init::Efecto` en
   `pub(crate)` dio aviso. Se aplica la salida que preveia el plan:
   `init::Efecto` pasa a `pub`, como ya lo era `desinstalar::Efecto`.
2. El `pre-receive` del test de 4D-78 funciona en Windows con el `sh` de Git
   for Windows: no hizo falta `receive.maxInputSize`.
3. Un test que el plan no citaba: `comun_lleva_motivo_orden_y_las_claves_de_la_orden`
   (en `plan_dato`), porque `comun(mas, f)` es nuevo y generico.
4. `Extra` es `pub struct` con campos `pub(crate)` en las dos ordenes (el
   alias es publico y su tercer parametro no puede ser mas privado).
5. El commit de 4D-75 se reescribio (`--amend`) para incluir `cargo fmt`; no
   hay commit de formato aparte.
6. `plan_dato.rs` estaba con CRLF en el disco (sin pasar por Git); se dejo en
   LF como indica `.gitattributes`.
7. 4D-78: el test se vio en ROJO contra el codigo anterior (dos envoltorios:
   cuentas 2 y 2) antes del arreglo; no hay mutante aparte.
8. 4D-79 y 4D-76 sin test nuevo, como dice el plan.

**Visto fuera del plan (sin tocar):**

- `hooks_con_tc2` devuelve `Vec<String>` con los `command` y los dos sitios
  solo cuentan resultados; el texto no se usa en los avisos.
- `plan_dato::Accion::comun` crea un `Vec` temporal por linea (concat de
  `motivo`/`orden` y `mas`); irrelevante para el tamano de los planes.
- `Roles::fases()` en `tarea/modelo.rs` seguiria sin existir; `de_roles`
  construye su propio array de fases (el plan lo descarta).

**Suite (con `CARGO_TARGET_DIR` propio):** `cargo fmt --all --check` sin
cambios, `cargo clippy --workspace --all-targets --locked -- -D warnings`
sin avisos, `cargo test --workspace --no-fail-fast --locked`: **934
pasados, 0 fallidos, 13 ignorados** (51 suites), una sola pasada.

## Autorrevision

- 4D — 324e02f: helper buscado (`plan_dato::externo`, `orden_borrar`,
  `texto::hooks_con_tc2`, `recursos::Estado`), usos buscados (accesos a
  `sha`/`bloquea`/`propuesta`/`diagnostico`/`faltan`/`efecto` en `src` y
  `tests`), criterios citados (4D-75 a 4D-80), 10 mutantes
  - M1 (4D-76): quitar `orden` de `extra` en `init::Accion::comun`. ROJO:
    `linea_y_json_con_propuesta`. Restaurado.
  - M2a (4D-75): `aplazar` pone `D::APLICA` en vez de `D::PENDIENTE`. ROJO:
    `corta_en_el_primer_fallo` y `rechazar_aplaza_las_aplicables`.
    Restaurado.
  - M2b (4D-75): `aplicable` con `!=` en vez de `==`. ROJO: los mismos dos
    tests. Restaurado.
  - M2c (4D-75): `comun` ignora `mas`. ROJO:
    `comun_lleva_motivo_orden_y_las_claves_de_la_orden`. Restaurado.
  - M3a (4D-77): motivo `otro` en vez de `nombra-tc2`. ROJO:
    `avisos_de_hooks_uno_por_hook_que_nombra_tc2`. Restaurado.
  - M3b (4D-77): `take(1)` en `avisos_de_hooks`. ROJO: el mismo test.
    Restaurado.
  - M4 (4D-78): el codigo anterior (el envoltorio `FALLO_AL_APLICAR` en
    `aplicar.rs`). ROJO: `fallo_al_publicar_un_solo_envoltorio` (cuentas 2).
    Es el estado previo al arreglo, no se vuelve a introducir.
  - M5a (4D-80): quitar `.chain(&r.revision.agente)`. ROJO:
    `de_roles_ordena_skills_agentes_y_lanzador`. Restaurado.
  - M5b (4D-80): las skills salen con tipo `Agente`. ROJO: el mismo test.
    Restaurado.
  - M5c (4D-80): `agentes.chain(skills)` (orden invertido). ROJO: el mismo
    test. Restaurado.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-28T22:36:55Z | plan | automatico | persona | 0.19.0 |
| 2026-11-28T22:46:43Z | approve | automatico | persona | 0.19.0 |
| 2026-11-28T22:46:53Z | start | automatico | persona | 0.19.0 |
| 2026-11-28T23:34:42Z | review | automatico | persona | 0.19.0 |
| 2026-11-29T00:29:12Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-28T22:46:41Z | diseno | agente:acb599d61eba164d2 | 54 | 101986 | 1785214 | 27525 | 45 | 1914779 | - | - |
| 2026-11-28T23:34:42Z | implementacion | agente:a6810cf62109c89e0 | 146 | 162912 | 9020691 | 39580 | 9 | 9223329 | - | - |
| 2026-11-28T23:34:42Z | implementacion | sesion:1dfb9d75-4b39-4e7e-8f18-412fcaaa0e30 | 18 | 11042 | 1280487 | 3888 | 1 | 1295435 | - | - |
| 2026-11-29T00:07:29Z | revision | agente:adb50ea1e5fdf3331 | 88 | 117719 | 5054887 | 18282 | 2 | 5190976 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 120 min
- Real (de la rama abierta al cierre con merge, sin pausas): 102 min
- Paso de la hora: 102 min reales frente a 120 estimados
- Cierre (finish): 1296 s, de 2026-11-29T00:07:36Z a 2026-11-29T00:29:12Z
