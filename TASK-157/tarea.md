---
formato: 2
id: "TASK-157"
titulo: "Regla 4D: Adaptadores de plataforma"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-157-regla-4d-adaptadores-de-plataforma"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1621064
tokens_implementacion: 20444862
tokens_revision: 6986220
creado: "2026-11-26"
actualizado: "2026-11-26"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

entrada neutral de estado_puertas y leer_plan en operaciones, tests en rojo para el revisor y la validación de abrir-pr, constantes y fixture comunes, fuera las funciones sin llamador. (docs/auditoria-4d-2026-11-25.md, ola 7)

## Criterios de aceptacion
- [ ] 4D-22 (Duplicacion IMPORTANTE, crates/tc2/src/plataforma/github.rs:466) corregido y comprobado contra el informe: La entrada neutral de estado_puertas (revisor rechazado y exigir_persona) es idéntica en crates/tc2/src/plataforma/gitlab.rs:599-607, y el rechazo del revisor de leer_plan en github.rs:793-795 y gitlab.rs:932-934. TASK-139 sacó la de merge-pr a...
- [ ] 4D-23 (Disfraz IMPORTANTE, crates/tc2/tests/plataforma.rs:531) corregido y comprobado contra el informe: La aserción del revisor en estado_puertas solo mira el código 3 con un adaptador que solo tiene token de persona. Si se borra github.rs:467-469, sale identidad falta=revisor, también código 3, y sigue en verde. La regla de gitlab.rs:600-602 no tiene test
- [ ] 4D-24 (Disfraz IMPORTANTE, crates/tc2/src/plataforma/operaciones.rs:70) corregido y comprobado contra el informe: La validación de entrada de abrir-pr (rama-invalida y titulo-invalido, :70-75) y la de rama en validar_puertas (:221-223) no tienen ningún test: borrarlas sigue en verde
- [ ] 4D-25 (Duplicacion IMPORTANTE, crates/tc2/tests/plataforma.rs:100) corregido y comprobado contra el informe: Leer el fixture y sacar politica.exigir_impuestas está en línea; equivale a fixture() y exigidas() de crates/tc2/tests/plataforma_gitlab.rs:65-80. Resto de A1-04
- [ ] 4D-26 (Duplicacion MENOR, crates/tc2/src/plataforma/github.rs:33) corregido y comprobado contra el informe: LEER_PERMISOS_CI, FIRMA_COMMIT, IDENTIDAD y LEER_PLAN repetidas en crates/tc2/src/plataforma/gitlab.rs:33-36, más literales en conexion.rs:283 y mod.rs:504; operaciones.rs:18-28 ya centraliza otras cuatro
- [ ] 4D-27 (Diluvio MENOR, crates/tc2/src/plataforma/puertas.rs:120) corregido y comprobado contra el informe: pub fn mergeado y pub fn pr_cerrado ya no tienen llamadores
- [ ] 4D-28 (Diluvio MENOR, crates/tc2/src/plataforma/gitlab.rs:681) corregido y comprobado contra el informe: Caso A1-12, abierto (frente a solo_nivel en gitlab.rs:104-108)

## Resultado

Ola 7 de la auditoria 4D: adaptadores de plataforma, mas el arrastre MEN-2 de TASK-153. Un commit por ID, en el orden del plan.

| ID | Commit | Que queda |
|---|---|---|
| 4D-26 | 48b60da | `LEER_PERMISOS_CI`, `FIRMA_COMMIT`, `IDENTIDAD` y `LEER_PLAN` pasan como `pub(crate) const` a `operaciones.rs` (fuera los 4 pares de `github.rs` y `gitlab.rs`). Los literales de `mod.rs` (`leer-plan` del `leer_plan` por defecto) y de `doctor/plataforma.rs` (`leer-permisos-ci` en `permiso()` y en `permisos_ci`) usan las constantes. `head_cambiado` se traslada de `conexion.rs` a `operaciones.rs` y usa `MERGE_PR` (era el literal `"merge-pr"` de conexion) |
| 4D-22 | 760793f | `operaciones::sin_revisor(op, rol) -> Paso<()>` sustituye los 7 bloques `if rol == Rol::Revisor { rol_no_valido }`: `estado_puertas` (los dos, via `entrada_estado`), `leer_plan` (github y gitlab), `leer_revision` (github), `prs_abiertos` y `validar_puertas`. `operaciones::entrada_estado(rol, exigir_persona)`, con el patron de cierre de `entrada_merge`, es la entrada de `estado_puertas` en los dos adaptadores. Tests: `leer-plan` con revisor en `tests/plataforma.rs::protecciones_y_bordes` y `tests/plataforma_gitlab.rs::protecciones_de_gitlab` (linea exacta y sin peticion) |
| 4D-23 | 3fe5c4c | El test del revisor de `estado-puertas` de `errores_dirigidos_a_la_persona` usa un adaptador con token de revisor y compara la linea exacta `estado-puertas rechazada motivo=identidad rol=revisor`, sin ninguna peticion al mock. Mismo caso nuevo en GitLab (`protecciones_de_gitlab`). Fuera el `use tc2::contrato::Resultado`, que se quedaba sin uso |
| 4D-24 | edda41e | En `protecciones_y_bordes`, junto a `sha-invalido`: `abrir-pr` con rama no valida, base no valida, titulo vacio y titulo con tabulador (`uso motivo=rama-invalida` / `titulo-invalido`) y `leer-puertas` con `a..b` (`uso motivo=rama-invalida`), todo sin peticiones |
| 4D-25 | 009aa0e | `fixture(plataforma, caso)` y `exigidas(&f)` pasan de `tests/plataforma_gitlab.rs` a `tests/comun/adaptadores.rs`; la bateria de `tests/plataforma.rs` las usa (fuera la lectura en linea y la carpeta) |
| 4D-27 | b9e5a1c | Borradas `puertas::mergeado` y `puertas::pr_cerrado` (sin llamadores en `crates/` ni `xtask/`; quedan `mergeado_en` y `pr_cerrado_en`) |
| 4D-28 | abf5ea6 | G01 de `estado_puertas` de GitLab: `!p.allow_force_push && solo_nivel(&p.merge_access_levels, MAINTAINER)`, el mismo criterio que ya usaba `solo_nivel` |
| MEN-2 (TASK-153) | 5992862 | `head_cambiado` pasa a `operaciones::mismo_head(pr, leido: Option<&str>, sha) -> Paso<()>`, que compara con `==`; la usan `merge_pr` de github (`Some(&p.head.sha)`) y de gitlab (`m.sha.as_deref()`). Test: `merge_pr(12, &SHA.to_ascii_uppercase())` da `merge-pr uso motivo=sha-invalido` sin peticion. **Cambio de salida, consecuencia de TASK-153:** `merge-pr --sha` en mayusculas sale ahora con `uso motivo=sha-invalido` (lo decide la regla unica de `es_sha`; decision 1 del plan) |

Balance de funciones de produccion: +2 (`sin_revisor`, `entrada_estado`), −2 (`puertas::mergeado`, `puertas::pr_cerrado`); `head_cambiado` → `mismo_head` es traslado. Recuento de `fn` en `crates/tc2/src` con `git grep`: 2377 en 3fbb198 y 2377 en 5992862. Ninguna de las nuevas es envoltorio de una sola llamada (`sin_revisor` sustituye 7 bloques; `entrada_estado`, 2).

Comprobacion final con `git grep` en `crates/` (y `xtask/` para las borradas):
- `== Rol::Revisor` + `rol_no_valido`: solo dentro de `sin_revisor` (`operaciones.rs`); `rol_no_valido` sigue definida en `conexion.rs` y solo la llama `sin_revisor`.
- Constantes de operacion: una sola definicion de cada una, todas en `operaciones.rs` (`LEER_REVISION` sigue en `mod.rs`, decision 2).
- `eq_ignore_ascii_case` en `src/plataforma`: ninguno.
- `mergeado(` / `pr_cerrado(` sin `_en`: ninguno.

**Divergencias del plan.** Ninguna de fondo. Detalles:
- 4D-26: el literal de `conexion.rs:283` del informe era el `"merge-pr"` de `head_cambiado` (las lineas ya se habian movido); queda resuelto con el traslado del paso 1, como dice el plan.
- 4D-22: los tests de `leer-plan` con revisor van en `protecciones_y_bordes` y `protecciones_de_gitlab`, junto al patron de `leer-puertas` con revisor (el plan no fija el sitio). No habia ningun test de `leer_plan` antes.

**Duplicacion vista y no tocada (fuera de la ola, anotada sin hacer):**
- `modelo()` de `tests/plataforma.rs` y de `tests/plataforma_gitlab.rs` (decision 3: cambiaria mas de 20 llamadas).
- `doctor/plataforma.rs:292` llama a `permiso(prov, "leer-puertas")` con el literal; `LEER_PUERTAS` es `pub(crate)` en `operaciones` y podria usarse. El plan solo cubria los `leer-permisos-ci` de doctor. El `"leer-puertas"` de `:290` es el nombre del hallazgo, otro concepto.
- Los nombres de operacion de `plataforma/prueba.rs` y los de `tablero.rs` (tests) siguen en literal; el plan excluye `prueba.rs`.

**Mutante equivalente (MEN-2).** Volver de `leido == Some(sha)` a `leido.is_some_and(|l| l.eq_ignore_ascii_case(sha))` en `mismo_head` deja la suite en verde: `entrada_merge` ya rechaza todo sha que no sea de 40 hex en minusculas antes de leer el head, asi que las dos comparaciones solo difieren si la API devuelve el head en mayusculas, y entonces `==` falla cerrado (`head-cambiado`). Comprobado empiricamente (verde con el mutante) y aceptado en el plan.

**No ejecutado.** Los E2E con tokens reales (`#[ignore]`: `tests/plataforma_e2e.rs`, `tests/plataforma_gitlab_e2e.rs`) no se han lanzado.

**Verificacion.** `cargo fmt --all`, `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos y `cargo test --workspace --no-fail-fast` (target propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-157\target`) en verde sobre 5992862: 51 binarios, 893 ok, 0 fallidos, 13 ignorados, sin relanzamientos por intermitencia. Antes de cada commit pasaron los tests afectados (`tests/plataforma.rs`, `tests/plataforma_gitlab.rs`, `tests/prs_abiertos.rs` en 4D-25 y `--lib plataforma` / `--lib gitlab`).

## Autorrevision

- 4D — 5992862: helper buscado, usos buscados, criterios citados, 11 tests mutados
  - 4D-22 (mutante del plan): `sin_revisor` vaciado (`&& false`) → rojo `plataforma::protecciones_y_bordes` (leer-puertas), `plataforma::leer_revision_filtra_por_origen_y_pagina` y `plataforma_gitlab::protecciones_de_gitlab`
  - 4D-22: sin la llamada a `sin_revisor` en `leer_plan` de github y gitlab → rojo `protecciones_y_bordes` y `protecciones_de_gitlab` (`leer-plan denegada motivo=no-existe-o-sin-acceso rol=revisor` frente a `rechazada motivo=identidad rol=revisor`)
  - 4D-23: sin la llamada a `sin_revisor` en `entrada_estado` → rojo `plataforma::errores_dirigidos_a_la_persona` y `plataforma_gitlab::protecciones_de_gitlab` (`estado-puertas denegada ... rol=revisor`)
  - 4D-24: sin `!rama_valida(rama)` en `abrir_pr` → rojo `protecciones_y_bordes`
  - 4D-24: sin `!rama_valida(base)` en `abrir_pr` → rojo `protecciones_y_bordes`
  - 4D-24: sin `titulo.trim().is_empty()` → rojo `protecciones_y_bordes`
  - 4D-24: sin `titulo.chars().any(char::is_control)` → rojo `protecciones_y_bordes`
  - 4D-24: sin la comprobacion de rama de `validar_puertas` (`&& false`) → rojo `protecciones_y_bordes`
  - MEN-2: `entrada_merge` aceptando mayusculas (`es_sha(&sha.to_ascii_lowercase())`) → rojo `protecciones_y_bordes` (`merge-pr rechazada pr=12 motivo=pr-cerrado` frente a `uso motivo=sha-invalido`)
  - MEN-2: `mismo_head` siempre `Ok` → rojo `plataforma::bateria_de_la_poc_m_e_idempotencia` y `plataforma_gitlab::protecciones_de_gitlab` (tests existentes de `head-cambiado`)
  - MEN-2 (equivalente, verde): `==` → `eq_ignore_ascii_case` en `mismo_head`; motivo arriba
  - 4D-25, 4D-26, 4D-27 y 4D-28: refactor o borrado sin test nuevo; cubiertos por las baterias que comparan linea a linea (G01 de GitLab en `protecciones_de_gitlab`)
- rust-wasm-reviewer — e7d8971
- 4D menores — f11194d: usos buscados (mismo_head), 1 test mutado (leido.map_or(true, ..): rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T19:02:28Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T19:12:04Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T19:12:05Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T20:11:58Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T21:36:37Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T19:12:03Z | diseno | agente:a71828ce6b443b6ef | 56 | 88930 | 1508574 | 23504 | 44 | 1621064 | - | - |
| 2026-11-26T20:11:58Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 22 | 14106 | 6351498 | 4860 | 2 | 6370486 | - | - |
| 2026-11-26T20:11:58Z | implementacion | agente:a4ea1e24317d56ada | 186 | 392880 | 13635275 | 46035 | 16 | 14074376 | - | - |
| 2026-11-26T20:59:19Z | revision | agente:a2db608d08fb91324 | 102 | 159863 | 6806135 | 20120 | 7 | 6986220 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-11-26T21:00:16Z: ronda 1; commit revisado 12a96e5e3c52c43aa74c15374d5d697d793836ed; commit verificado f11194d0a6fc93cb6851c1e75a4b256d2a8d75a7; ficheros: crates/tc2/src/plataforma/operaciones.rs; corregidos: MEN-1; pendientes: ninguno

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 145 min
- Paso de la hora: 145 min reales frente a 75 estimados
- Cierre (finish): 2180 s, de 2026-11-26T21:00:17Z a 2026-11-26T21:36:37Z
