---
formato: 2
id: "TASK-203"
titulo: "Revisoras duplicadas en local con taskcode-plugin y taskcodetwo instalados a la vez"
tipo: "fix"
sprint: 0
etiquetas: ["menor"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-203-revisoras-duplicadas-en-local-con-taskco"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 7007421
tokens_revision: 839258
creado: "2026-12-15"
actualizado: "2026-12-17"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Hallazgo de riesgos en el diseno de TASK-202: sin --plugin, de_instalados (seleccion/catalogo.rs) suma las revisoras de los dos plugins y casar (seleccion/mod.rs) no deduplica por nombre; con 2 dominios n=4>3 y S09 sustituye las especificas por la generica. Decision de Carlos (2026-12-15): tarea aparte; la CI no se ve afectada porque pasa --plugin.

## Criterios de aceptacion
- [x] Con los dos plugins instalados (fixture con ambos en de_instalados), tc2 revisoras elige cada revisora una sola vez, con preferencia por taskcodetwo, y n cuenta revisoras distintas (test en crates/tc2/tests/revisoras.rs)
- [x] Con un solo plugin instalado, la seleccion no cambia respecto a hoy (tests existentes de seleccion en verde)

## Resultado

Implementado en e7813a76 (fix) y 6042977b (test); `cargo test -p tc2 --test revisoras` 11/11, unitarios de `seleccion` e `inventario` 37/37 y `cargo xtask verificar --perfil rapida` en verde.

- `seleccion/catalogo.rs`: `de_instalados` devuelve `sin_repetir_nombre(salida)`, que ordena por (nombre tras `plugin:`, si es de un plugin distinto de `taskcodetwo`, la `Revisora` entera) y deduplica por nombre: el mismo nombre de varios plugins se queda con el de `taskcodetwo`; sin el, el de menor id; no depende del orden de lectura. Prefijo exacto (`taskcodetwox:` es ajeno). Reutiliza `crate::recursos::PLUGIN`. `Catalogo::nuevo` y el camino con `--plugin` sin cambios. De los dos usos, `orden.rs:132` se arregla e `inventario.rs:1370` (un plugin) no cambia.
- Tests: unitario en `el_catalogo_no_depende_del_orden` (preferencia, menor id y orden inverso) e integracion `dos_plugins_con_las_mismas_revisoras_dan_cada_una_una_vez` (sin `--plugin`, `taskcodetwo` real y `taskcode-plugin` de fixture; diff de dos dominios da `taskcodetwo:angular-vue-reviewer` y `taskcodetwo:rust-wasm-reviewer`). 3 mutaciones con rojo observado: sin deduplicar (la integracion reproduce el fallo original, cae en la generica), preferir el otro plugin, depender del orden (solo el unitario).

Desviaciones: un id sin `:` usa el id entero como nombre (no ocurre en `de_instalados`).

Pendiente: dos plugins de terceros con el mismo nombre de skill dejan solo la de menor id (previsto); la huella del catalogo cambia con los dos plugins instalados.

Revision ronda 1 (commit ba318bfe), rust-wasm-reviewer: aprobada; fmt, clippy `-D warnings`, `--test revisoras` 11/11 y `--lib seleccion` 20/20 en verde; 4 mutaciones, cada una detectada por al menos un test. MENOR aceptado: MEN-1 el desempate clona la `Revisora` en la clave de orden (coste despreciable).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T19:59:17Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T20:00:12Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-17T20:00:13Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T21:00:22Z | review | automatico | persona | 0.22.0 |
| 2026-12-17T21:42:43Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 6042977b
- 4D — 6042977b: helper buscado (de_instalados, de_carpeta, Catalogo::nuevo, recursos::PLUGIN), usos buscados (de_instalados en orden.rs e inventario.rs), criterios citados, 3 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T21:00:22Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 14 | 8344 | 1545230 | 3371 | 0 | 1556959 | - | - |
| 2026-12-17T21:00:22Z | implementacion | agente:a13aa7423a599a50c | 110 | 739528 | 4692473 | 18351 | 15 | 5450462 | - | - |
| 2026-12-17T21:06:32Z | revision | agente:ad038ab71b1ea2154 | 20 | 91142 | 742195 | 5901 | 2 | 839258 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 50 min
- Real (de la rama abierta al cierre con merge, sin pausas): 103 min
- Paso de la hora: 103 min reales frente a 50 estimados
- Cierre (finish): 2167 s, de 2026-12-17T21:06:36Z a 2026-12-17T21:42:43Z
