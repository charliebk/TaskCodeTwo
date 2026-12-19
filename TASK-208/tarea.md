---
formato: 2
id: "TASK-208"
titulo: "el lote se repite sin fin si una correccion no deja commit"
tipo: "fix"
sprint: 0
etiquetas: ["cli"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-208-el-lote-se-repite-sin-fin-si-una-correcc"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1017115
tokens_implementacion: 16428253
tokens_revision: 2166946
creado: "2026-12-16"
actualizado: "2026-12-17"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

En el lote real de TASK-091b (ejecucion 1) el agente guardo una correccion identica: tc2 guardar dio sin-cambios y tc2 lote volvio a pedir delegar=correccion unas 35 veces seguidas hasta un corte de red. El lote (o auto) debe detectar una correccion sin commit nuevo y parar o apartar la tarea en vez de repetir la fase sin fin.

## Criterios de aceptacion
- [x] si tras delegar=correccion la rama de la tarea sigue en el mismo sha, la siguiente llamada de tc2 lote no vuelve a delegar la misma correccion sin fin: para o aparta la tarea con un motivo propio; test con dobles en lote.rs y mutacion

## Resultado

Implementado en 2158dd19 (fix) y 8d187ca1 (test); `cargo test -p tc2 --test lote` 20/20, `--lib lote::` 34/34 y `cargo xtask verificar --perfil rapida` en verde.

- `lote/diario.rs`: evento `CORRECCION = "correccion"` (con `id` y `sha`) y `Diario::correcciones()` sobre `de_clase`; `ida_y_vuelta` lo cubre.
- `lote/paso.rs`: `CORRECCION_SIN_COMMIT` y la funcion pura `correccion_sin_commit(i, previa)`: verdadera con `delegar=correccion` y el mismo sha que la ultima correccion anotada, y tambien sin `sha` o con un sha invalido (cierre en fallo decidido por Carlos). `efecto` aparta con `correccion-sin-commit`.
- `lote/mod.rs`, `Lote::tarea`: antes de `tras_auto` busca la ultima correccion del `id`; si se repite el sha, `TrasAuto::Parar("correccion-sin-commit")` y `apartar_o_parar` aparta la tarea y sus dependientes; si no, anota el evento `correccion` (si la anotacion falla, devuelve el fallo y no delega). El brazo `Parar` ya no arrastra `delegar`.
- Suposiciones comprobadas: `review` solo da `hallazgos=rojo` desde un informe guardado, que siempre lleva `sha` (`revision/mod.rs`), y `auto` lo copia (`auto/mod.rs:389`); los lectores del diario filtran por clase.
- Tests: unitarios `correccion_sin_commit_y_su_efecto` y `correccion_sin_sha_cierra_en_fallo`; integracion `correccion_sin_commit_aparta_y_sigue` y `correccion_con_commit_no_aparta` (doble con `rojas_hasta` y `con_commit`). 8 mutaciones con rojo observado (comparacion de sha, condicion `delegar`, brazo de `efecto`, sin sha, no anotar, no consultar, primera frente a ultima, apartar sin mirar el sha).

Desviaciones: el test de integracion hace una correccion con commit y otra sin commit (asi detecta primera frente a ultima); tope de 3 rondas en los dos tests; maximo de 40 vueltas; el caso sin sha solo en unitario (`auto` no emite `delegar=correccion` sin `sha`).

Pendiente: posible falso positivo en modo CI si la revision del head nuevo termina pero no se puede leer y `review` devuelve el informe previo con su sha viejo (sin probar); `--reanudar` tras apartar por este motivo sin probar; `tc2 auto` suelto fuera por decision de Carlos.

Revision ronda 1 (commit 84bbc8c3), rust-wasm-reviewer: aprobada con correcciones; fmt, clippy `-D warnings`, `--lib lote::` 34/34 y `--test lote` 20/20 en verde; 5 mutaciones en rojo. MENORES aceptados (ciclo corto): MEN-1 el falso positivo en modo CI ya declarado en Pendiente (correccion posible: comparar tambien `punta_de(id)`); MEN-2 el filtro de `delegar` en el brazo `Parar` no tiene test (solo importa con `diario=no-escrito`); MEN-3 `correcciones` ~ `integradas`, envolturas sobre `de_clase`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T17:36:37Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T17:41:24Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T17:41:25Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T19:01:44Z | review | automatico | persona | 0.22.0 |
| 2026-12-17T19:59:06Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T17:39:40Z | diseno | agente:a7d0183b463718808 | 38 | 80100 | 926954 | 10023 | 22 | 1017115 | - | - |
| 2026-12-17T19:01:44Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 18 | 12477 | 1634508 | 4167 | 0 | 1651170 | - | - |
| 2026-12-17T19:01:44Z | implementacion | agente:a67780aaa310e47b8 | 196 | 591523 | 14142140 | 43224 | 36 | 14777083 | - | - |
| 2026-12-17T19:23:08Z | revision | agente:aee63d8883a3c43ac | 42 | 115871 | 2038894 | 12139 | 10 | 2166946 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 8d187ca1
- 4D — 8d187ca1: helper buscado (paso::efecto, apartar_o_parar, Anotar, Diario::de_clase, clave sha de auto), usos buscados (lectores del diario en informe.rs y mod.rs, brazo Parar), criterios citados, 8 tests mutados

## Duracion

- Estimada: 90 min
- Real (de la rama abierta al cierre con merge, sin pausas): 138 min
- Paso de la hora: 138 min reales frente a 90 estimados
- Cierre (finish): 2154 s, de 2026-12-17T19:23:12Z a 2026-12-17T19:59:06Z
