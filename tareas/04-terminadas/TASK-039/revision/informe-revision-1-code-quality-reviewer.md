# Informe de revision — TASK-039 (ronda 1)

- Commit revisado: 88bde45f (rama `feature/task-039-f4-4-orquestador-del-modo-automatico`; codigo en `f67b0cc3`)
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/auto/mod.rs:332 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/auto/mod.rs:186 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/auto/mod.rs:236 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/plan/operacion.rs:210 | plan |

- **IMP-1.** `Ctx::review` (332-352): la tabla que traduce `(revision-ia, hallazgos)` en parada, correccion o `merge-pr` solo la ejercitan los E2E de verde, rojo -> verde, `sin-revisor` y fallo de entorno. El tope de rondas (`ronda + 1` en l.339, dictamen `tope` en l.345), `incompleta`, `pendiente` y `sin-leer` no tienen test que se ponga rojo al quitarlos. Reproducido: M1 (off-by-one en el tope), M2 (sin consulta a `accion` en el rojo) y M3 (`incompleta` tratada como PR listo) dejan lib y `test auto` en verde. Cerrar con un unitario de la tabla ria x hallazgos x ronda x tope.
- **MEN-1.** `auto/mod.rs:186` y `:202`: `git::ficheros_de_rama(...).ok()` y `carril::minimo(...).ok()` tragan el error. Si el diff falla, `con_commits` queda en `false` y el carril minimo por ficheros se pierde. Es el unico sitio de `auto` que falla abierto. No reproducido (requiere un fallo de git a mitad).
- **MEN-2.** `auto/mod.rs:236-237`: `tope = tope_rondas + rondas_extra(cuerpo)` repite el calculo de `hallazgos/orden.rs:543-550`. Un helper `tope_efectivo` lo unifica.
- **MEN-3.** `de_tc2` compara con `crate::VERSION` (`0.0.0`) o 2.x; una fila escrita por `0.0.0` deja de congelar al subir a `0.1.0` (falla cerrado). Ya anotado en el Resultado como riesgo aceptado.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-039-r1-calidad` (target propio; borrado al terminar).
- `cargo test -p tc2 --locked --test auto`: 4 pasados. `--lib`: 509 pasados, 0 fallados, 2 ignorados.
- Integracion: `toma` 14, `revision` 7, `ciclo` 15, `aprobar` 10, `plan` 7, todos en verde.
- `tc2 auto` a mano: sin id, id invalido y argumentos de mas dan `uso` (codigo 2); fuera de un repo, `rechazada motivo=no-es-repo` (codigo 3).
- Mutantes (restaurados con `git checkout --` y `touch`): M1 `ronda + 1` -> `ronda` (l.339), M2 decision del rojo sustituida por `Continuar`, M3 `hallazgos-incompleta` decidido como `merge-pr` (l.348): los tres sobreviven (IMP-1).

## Regla 4D

- Duplicacion: MEN-2 (los otros 28 candidatos son homonimos o `match` por variante; se elimino `MODOS` y el `MODO` fijo).
- Desviacion: cumple (desviaciones declaradas y recogidas en la adenda del ADR).
- Diluvio: cumple.
- Disfraz: cumple.

## Criterios de aceptacion

- Criterio 1: reproducido con `una_fix_de_planificada_a_pr_listo` (agente y revisor dobles, aceptado en D4).
- Criterio 2: `approve`, `merge-pr` y `tag` se resuelven antes de politica y modo en `carril::accion`; `congelado` falla cerrado. Cumplido con la salvedad de IMP-1.
- La skill `plugin/skills/auto/SKILL.md` es coherente con el contrato de la linea y nunca lanza `approve`, `finish` ni merge.

## Lecturas fuera del contexto permitido

`git/diff.rs`, `git/worktree.rs`, `hallazgos/orden.rs`, `hallazgos/ronda.rs`, `progreso/calculo.rs`: para comprobar los candidatos 4D que pide la peticion.

## Veredicto propuesto

aprobada-con-correcciones: corregir IMP-1 con un unitario de la tabla; aceptar los MENOR.

## Estado de los hallazgos (ronda 1)

- IMP-1: corregido. La tabla de `Ctx::review` sale a la funcion pura `auto::tras_review` y el unitario `auto::tests::tabla_tras_review` recorre `revision-ia` x hallazgos x ronda x tope (frontera `ronda + 1`, dictamen `tope`, `incompleta`, `pendiente`, `sin-revisor`, `hallazgos-sin-leer`, `revision-ia-sin-leer`) y el rojo en `manual` y `semiautomatico`. M1 (`ronda + 1` -> `ronda`), M2 (rojo -> `Continuar`) y M3 (`incompleta` -> `merge-pr`) lo ponen en rojo.
- MEN-1: corregido. `paso()` ya no traga el error: un fallo de `ficheros_de_rama` para con `fallo(...)` (`motivo=entorno-no-responde`) y de `carril::minimo` solo `sin-ficheros` es benigno; el diff va contra `git::base_de_rama(&rama)`. Sin test propio (no hay andamiaje para un fallo de git a mitad del paso).
- MEN-2: corregido. `hallazgos::ronda::tope_efectivo(config, cuerpo)` junto a `rondas_extra`, usado en `auto/mod.rs` y en `hallazgos/orden.rs` (`extra_de_tarea` pasa a `cuerpo_de_tarea`); sin cambio de comportamiento.
- MEN-3: aceptado. Riesgo ya declarado en el Resultado: falla cerrado (`sin-modo-congelado`), nunca abierto.
