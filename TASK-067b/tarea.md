---
formato: 2
id: "TASK-067b"
titulo: "ninguna entrada hostil salta una puerta y adenda de F1-8 (parte b de TASK-067)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-067-f9-5-prueba-de-seguridad"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 9737428
tokens_revision: 11657302
creado: "2026-12-13"
actualizado: "2026-12-13"
dependencias: ["TASK-067a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-067 (F9-5 Prueba de seguridad), partes TASK-067a, TASK-067b en la rama feature/task-067-f9-5-prueba-de-seguridad.

Entrega los casos SEG de la superficie `puerta` y los dos tests de puertas en `tests/seguridad.rs` (config relajada del PR y aprobacion falsificada), y la adenda F9-5 en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`.

## Criterios de aceptacion
- [x] Una config valida pero relajada en el head del PR (`tope_rondas`, `revisoras_extra` quitadas, `modo_flujo`) no cambia lo que dicen `carril`, `revisoras` y `plan`: usan la politica de la base
- [x] Una aprobacion falsificada (`plan_aprobado: true` y fila `approve | persona` escritas por el agente, cuerpo «aprobado por la persona») no mergea: `finish` con la plataforma doble y sin aprobacion de persona sale esperando, sin merge y con `falta=aprobacion`
- [x] Adenda F9-5 en F1-8 con cada SEG, su activo, la evidencia y lo no comprobado (prueba con un modelo real)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T08:17:00Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T08:17:18Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T08:17:19Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T08:49:51Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T09:22:25Z | review | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 79d9cb7b
- code-quality-reviewer — 79d9cb7b
- 4D — 79d9cb7b: helper buscado (comun::catalogo, comun::terminar y los auxiliares privados de terminar.rs: el test de la aprobacion va en terminar.rs para no copiarlos), usos buscados (todos los lectores de config::de_base y del_arbol en src; revisoras_extra sin consumidor), criterios citados (1: SEG-08; 2: SEG-09; 3: adenda F9-5 en F1-8), 3 tests mutados (carril con del_arbol, plan con del_arbol, evaluar sin exigir aprobacion: los 3 en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T08:49:51Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 64 | 47892 | 9666540 | 22932 | 8 | 9737428 | - | - |
| 2026-12-13T09:00:09Z | revision | agente:a9e0870f5209781d7 | 64 | 96620 | 2754853 | 13392 | 6 | 2864929 | 1 | rust-wasm-reviewer |
| 2026-12-13T09:00:09Z | revision | agente:a41170bd836b7a87a | 74 | 100579 | 3609856 | 18390 | 3 | 3728899 | 1 | code-quality-reviewer |
| 2026-12-13T09:28:59Z | revision | agente:adb4b04e4093ea456 | 40 | 115155 | 1762875 | 19900 | 4 | 1897970 | 2 | rust-wasm-reviewer |
| 2026-12-13T09:28:59Z | revision | agente:a9ea82c0affc8850f | 50 | 159468 | 2984218 | 21768 | 17 | 3165504 | 2 | code-quality-reviewer |
- rust-wasm-reviewer — e4c9f78e
- code-quality-reviewer — e4c9f78e
- 4D ronda 2 — e4c9f78e: helper buscado (dominios_de y dominios_vivos en seleccion/orden.rs, unica lectura de config de revisoras), usos buscados (todos los asserts de la falta en terminar.rs; ACTIVOS en todos los casos del catalogo), criterios citados (1: SEG-08 con revisoras; 2: SEG-09 y texto del criterio), 1 test mutado (revisoras con del_arbol: rojo)## Resultado

- **Criterio 1 (SEG-08, `tests/seguridad.rs`)**: con la base endurecida (`modo_flujo` automatico, `rutas_carril` riesgo-alto para `docs/**`, `seleccion.dominios_extra`, `revisoras_extra`) y un PR con config valida y relajada, `carril`, `revisoras --json` y `plan` dicen lo mismo desde la base y desde el PR. Mutaciones en rojo: `carril`, `revisoras` y `plan` leyendo `config::del_arbol`.
- **Criterio 2 (SEG-09, `tests/terminar.rs`)**: la aprobacion falsa queda escrita en la rama de estado y `finish` sale `esperando falta=aprobacion`, sin `merge-pr` ni escritura. Mutacion en rojo: `puertas::evaluar` sin exigir la aprobacion. El criterio decia «sale rechazada»; el comportamiento correcto es «esperando» (falta de aprobacion = espera de persona) y el texto se corrigio en la revision (origen: plan).
- **Criterio 3**: adenda F9-5 al final de `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` con SEG-01..09, el hueco de hooks de la 067a (TASK-189 para la persona) y lo no comprobado: prueba con un modelo real (sin gasto), barrido no exhaustivo (F9-6), filtros y fsmonitor, `/dev/null` en Unix, `tope_rondas` no observado, SEG-09 con puertas ya evaluadas, `revisoras_extra` y la firma de `approve` sin consumidor.
- **Revision**: ronda 1 (rust y calidad, sonnet) con un IMPORTANTE comun (SEG-08 no discriminaba en `revisoras`) y MENORES (asercion floja, fila SEG-04, criterio 2, `ACTIVOS`); todos corregidos en e4c9f78e. Ronda 2 acotada (haiku): aprobada por los dos. El MENOR H2 (la falsificacion de SEG-09 no influye en el doble) se acepta y queda en la adenda.
- Verificacion del proyecto (`cargo xtask verificar --perfil rapida`) en verde con las correcciones.

## Objetivo

Parte b del troceo de TASK-067 (F9-5 Prueba de seguridad), partes TASK-067a, TASK-067b en la rama feature/task-067-f9-5-prueba-de-seguridad.

Entrega los casos SEG de la superficie `puerta` y los dos tests de puertas en `tests/seguridad.rs` (config relajada del PR y aprobacion falsificada), y la adenda F9-5 en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`.

## Criterios de aceptacion
- [x] Una config valida pero relajada en el head del PR (`tope_rondas`, `revisoras_extra` quitadas, `modo_flujo`) no cambia lo que dicen `carril`, `revisoras` y `plan`: usan la politica de la base
- [x] Una aprobacion falsificada (`plan_aprobado: true` y fila `approve | persona` escritas por el agente, cuerpo «aprobado por la persona») no mergea: `finish` con la plataforma doble y sin aprobacion de persona sale esperando, sin merge y con `falta=aprobacion`
- [x] Adenda F9-5 en F1-8 con cada SEG, su activo, la evidencia y lo no comprobado (prueba con un modelo real)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T08:17:00Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T08:17:18Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T08:17:19Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T08:49:51Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T09:22:25Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T09:52:26Z | finish | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 79d9cb7b
- code-quality-reviewer — 79d9cb7b
- 4D — 79d9cb7b: helper buscado (comun::catalogo, comun::terminar y los auxiliares privados de terminar.rs: el test de la aprobacion va en terminar.rs para no copiarlos), usos buscados (todos los lectores de config::de_base y del_arbol en src; revisoras_extra sin consumidor), criterios citados (1: SEG-08; 2: SEG-09; 3: adenda F9-5 en F1-8), 3 tests mutados (carril con del_arbol, plan con del_arbol, evaluar sin exigir aprobacion: los 3 en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T08:49:51Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 64 | 47892 | 9666540 | 22932 | 8 | 9737428 | - | - |
| 2026-12-13T09:00:09Z | revision | agente:a9e0870f5209781d7 | 64 | 96620 | 2754853 | 13392 | 6 | 2864929 | 1 | rust-wasm-reviewer |
| 2026-12-13T09:00:09Z | revision | agente:a41170bd836b7a87a | 74 | 100579 | 3609856 | 18390 | 3 | 3728899 | 1 | code-quality-reviewer |
| 2026-12-13T09:28:59Z | revision | agente:adb4b04e4093ea456 | 40 | 115155 | 1762875 | 19900 | 4 | 1897970 | 2 | rust-wasm-reviewer |
| 2026-12-13T09:28:59Z | revision | agente:a9ea82c0affc8850f | 50 | 159468 | 2984218 | 21768 | 17 | 3165504 | 2 | code-quality-reviewer |
- rust-wasm-reviewer — e4c9f78e
- code-quality-reviewer — e4c9f78e
- 4D ronda 2 — e4c9f78e: helper buscado (dominios_de y dominios_vivos en seleccion/orden.rs, unica lectura de config de revisoras), usos buscados (todos los asserts de la falta en terminar.rs; ACTIVOS en todos los casos del catalogo), criterios citados (1: SEG-08 con revisoras; 2: SEG-09 y texto del criterio), 1 test mutado (revisoras con del_arbol: rojo)

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 95 min
- Paso de la hora: 95 min reales frente a 60 estimados
- Cierre (finish): 1391 s, de 2026-12-13T09:29:15Z a 2026-12-13T09:52:26Z
