---
formato: 2
id: "TASK-152"
titulo: "Regla 4D: Saneado de texto y escape de ordenes"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-152-regla-4d-saneado-de-texto-y-escape-de-or"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 9501755
tokens_revision: 9403699
creado: "2026-11-26"
actualizado: "2026-11-26"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

tablero::sanear y plataforma/errores pasan por dato::es_de_formato; una sola función de comillas por Sistema para init y desinstalar, con sus tests juntos. (docs/auditoria-4d-2026-11-25.md, ola 2)

## Criterios de aceptacion
- [ ] 4D-04 (Duplicacion IMPORTANTE, crates/tc2/src/tablero.rs:282) corregido y comprobado contra el informe: Divergente. tablero::sanear tiene su propia lista de caracteres Unicode de formato y le faltan los que sí quita dato::es_de_formato (crates/tc2/src/dato.rs:120-145): 600-605, 6DD, 70F, 206A-206F, FFF9-FFFB y las etiquetas E0001 y E0020-E007F. board,...
- [ ] 4D-05 (Duplicacion IMPORTANTE, crates/tc2/src/init/inventario.rs:52) corregido y comprobado contra el informe: comillas(s, windows) repite el escape de órdenes para el shell de la persona de orden_borrar (crates/tc2/src/desinstalar/mod.rs:371-380). Ya difieren en cómo eligen el sistema (cfg!(windows) frente a Sistema) y sus tests están separados. Es lógica contra...

## Resultado

Ola 2 de la auditoria 4D: una sola lista de caracteres de formato y un solo escape de comillas para el shell de la persona.

| ID | Commit | Que queda |
|---|---|---|
| 4D-04 | 39946c5 | `tablero::sanear` deja su lista propia y filtra con `crate::dato::es_de_formato`; su doc ya no enumera la lista. `plataforma::errores::sanear` filtra tambien con `es_de_formato` antes de cortar a 200 (los diagnosticos de `lectura`, `plan`, `identidad`, `conexion`, `app_github`, `github`, `gitlab` y `ciclo` dejan de citar texto bidi). Las dos funciones no se fusionan (decision 2 del plan). Docs ajustados: cabecera y `mensaje_api` de `errores.rs` y la cabecera de `lectura.rs` |
| 4D-05 | 6a27d96 | Nueva `Sistema::comillas(self, &str)` en `instalacion.rs` (`''` en Windows, `'\''` en Mac y Linux). Se borra `init::inventario::comillas`; su llamada usa `Sistema::actual().comillas(..)` en vez de `cfg!(windows)`. `desinstalar::orden_borrar` usa `sistema.comillas(&r)` en las dos ramas; su test de orden completa se queda |

Tests: nuevos `tablero::tests::sanear_quita_los_de_formato_de_dato` (U+E0041, U+FFF9, U+2066) y `plataforma::errores::tests::sanear_quita_los_de_formato` (U+202E; `errores.rs` no tenia modulo de tests). `init::inventario::tests::comillas_para_sh` y `comillas_para_powershell` se mueven, juntos, a `instalacion::tests::comillas_para_sh_y_powershell` sobre la funcion unica, con los mismos casos mas la ruta con `'` de `orden_borrar` en los tres sistemas.

Balance de funciones de produccion: −1 (`init::inventario::comillas`), +1 (`Sistema::comillas`), y desaparece el escape en linea de `orden_borrar`. Tests: +2 (4D-04), −2 +1 (4D-05).

Comprobacion final con `git grep`: el escape (`replace('\'', "''")`, `'\\''`) solo queda en `Sistema::comillas`; la lista de formato (`200B`) solo en `dato::es_de_formato` y en tests.

**Divergencias del plan.**
- Fuera del plan, sin tocar: `progreso/linea.rs:253` repite en un test (no en produccion) una lista parcial de caracteres de formato (`200B..200F`, `202A..202E`, `2066..2069`, `FEFF`) para comprobar la linea de progreso; podria usar `dato::es_de_formato`. Es MENOR y no estaba en el informe ni en el plan.
- El plan contaba "una funcion menos"; en funciones con nombre el balance es 0 (una se borra y otra se crea); lo que desaparece ademas es la copia en linea de `orden_borrar`.
- El ajuste de `cargo fmt` (orden del `use crate::instalacion::Sistema`) se incorporo con `--amend` al commit de 4D-05, que no estaba subido.

**Verificacion.** `cargo fmt --all`, `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos y `cargo test --workspace` (target propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-152\target`) en verde: 51 binarios, 873 ok, 0 fallidos, 13 ignorados, sin relanzamientos.

## Autorrevision

- 4D — 6a27d96: helper buscado, usos buscados, criterios citados, 3 tests mutados
  - `tablero::sanear` vuelta a su lista propia (la de antes) → rojo `tablero::tests::sanear_quita_los_de_formato_de_dato` (quedan U+E0041 y U+FFF9)
  - `errores::sanear` sin el filtro de `es_de_formato` → rojo `plataforma::errores::tests::sanear_quita_los_de_formato` (queda U+202E)
  - `Sistema::comillas` en Windows con `'\''` en vez de `''` → rojo `instalacion::tests::comillas_para_sh_y_powershell`
  - Helper buscado: `git grep "fn comillas|fn entrecomillar|fn citar"` (solo existia `init::inventario::comillas`). Usos buscados: `replace('\'', "''")`, `'\\''`, `200B`, `sanear(`, `orden_borrar`. Criterios citados: 4D-04 y 4D-05 de `docs/auditoria-4d-2026-11-25.md`
- rust-wasm-reviewer — 28ea173
- 4D menores — f7ad5fe: usos buscados (orden_borrar, es_de_formato en tests), 1 test mutado (rama Windows de orden_borrar con el escape de sh: rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T02:38:23Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T02:38:50Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T02:38:51Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T03:24:02Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T04:41:16Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T03:24:02Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 24 | 15911 | 4219217 | 4508 | 1 | 4239660 | - | - |
| 2026-11-26T03:24:02Z | implementacion | agente:adcba51a025ebd6f0 | 100 | 501840 | 4739907 | 20248 | 10 | 5262095 | - | - |
| 2026-11-26T04:01:06Z | revision | agente:ad151f4aa36d223b7 | 156 | 162600 | 9217473 | 23470 | 11 | 9403699 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-11-26T04:03:45Z: ronda 1; commit revisado e14f2d50355d898fc97fedec3dff8e38228362d1; commit verificado f7ad5fe4ca5c836e6ce858e3bac16d8d2eb93b6e; ficheros: crates/tc2/src/desinstalar/mod.rs, crates/tc2/src/progreso/linea.rs; corregidos: MEN-1, MEN-2; pendientes: ninguno

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 122 min
- Paso de la hora: 122 min reales frente a 45 estimados
- Cierre (finish): 2240 s, de 2026-11-26T04:03:56Z a 2026-11-26T04:41:16Z
