---
formato: 2
id: "TASK-091b"
titulo: "lote real de 4 tareas en el E2E (parte b de TASK-091)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1037039
tokens_implementacion: 7918015
tokens_revision: 1369987
creado: "2026-12-15"
actualizado: "2026-12-16"
dependencias: ["TASK-091a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-091 (F9-4b Prueba nocturna de un lote de 10 tareas), partes TASK-091a, TASK-091b en la rama feature/task-091-f9-4b-prueba-nocturna-de-un-lote-de-10-t.

Ampliar `lote_real_contra_github` (TASK-196b) o una prueba hermana `#[ignore]`: 4 tareas, dos que se integran con `revision-ia` verde, una en rojo que se aparta y su dependiente; PR final con informe; evidencia en `evidencia/`. 45 min; una ronda de revision IA de la suscripcion por tarea integrada. Depende de la parte a.

## Criterios de aceptacion
- [x] Un lote real de 4 tareas en charliebk/taskcodetwo-e2e-github integra 2 con revision-ia verde de la App 5846307, aparta la roja y su dependiente, y abre el PR final del lote con su informe, sin ninguna integracion en rojo; evidencia en el Resultado

## Resultado

**Implementado** (solo tests, `crates/tc2/tests/plataforma_e2e.rs`; y `pub fn git` en `tests/agente_git/mod.rs`):
- `LoteReal` extrae de `lote_real_contra_github` (TASK-196b) el clon y entorno del agente, la limpieza, `alta`, `conducir` (el bucle que obedece a `tc2 lote`, con el contenido por tarea y fase), `pr_final`, `merges`, `revision_verde` y `diario`; la prueba de 196b los llama con lo mismo que asevera (no se relanzo: coste).
- `lote_real_aparta_roja_y_dependiente` (`#[ignore]`): A y B verdes, R cuya implementacion y correcciones rompen `scripts/verificar.sh` (informe F5-4 en rojo y `exit 1`) y D con `--dependencia R`. Asevera: PR final `lote/<n>` -> `develop`; 2 merges en el primer padre (A y B), cada uno con `revision-ia` success de la App 5846307 y titulo `revision-ia: verde (ronda=`; R y D sin merge; en el diario R `apartada` (`tope-con-bloqueantes` o `verificacion-en-rojo`) y D `depende-de-apartada`, sin `integrada`; cuerpo del PR final con `integradas: 2; apartadas: 2 (1 en cascada)`.
- `conducir` exige que `guardar` deje commit y espera tambien `verificacion-pendiente`.

**Evidencia, tres ejecuciones contra charliebk/taskcodetwo-e2e-github** (logs en `evidencia/`):
1. `lote-real-1-sin-cambios.log`: A y B integradas; R en rojo en la ronda 1; su correccion reescribia el mismo fichero, `guardar` daba `sin-cambios` y el lote pedia la correccion otra vez (unas 35 veces) hasta un corte de red. Fallo de la prueba, corregido (b7b1b912). **Hallazgo aparte**: el lote no tiene freno propio si el agente no deja commit en una correccion; repite la fase sin fin.
2. `lote-real-2-roja-integrada.log`: **la revision IA dio verde (ronda 1, 0 hallazgos) a R con `verificacion` en failure y el lote la integro**, y a D detras. Fallo de seguridad de `tc2`: el lote solo miraba `revision-ia`. Carlos decidio arreglarlo ya: **TASK-207** (develop 59cfa624), puerta de `verificacion` en `Lote::integrar`.
3. `lote-real-3-ok.log` (tras TASK-207, 882 s): **1 passed**. TASK-919 (A) merge a902588, check-run 153104425761; TASK-920 (B) merge 1cb6b12, check-run 153106225543; los dos `revision-ia: verde (ronda=1 criticos=0 importantes=0 menores=0)` de la App 5846307. TASK-921 (R): la IA volvio a darle verde y la puerta la aparto (`etapa=apartar motivo=verificacion-en-rojo apartadas=TASK-921,TASK-922` en el log). El veredicto de la IA no esta en el log: se leyo despues en GitHub (`gh api`), PR #50 head f7f30ab1: check-run 153108445695 `revision-ia` success «revision-ia: verde (ronda=1 criticos=0 importantes=0 menores=0)» y 153107348283 `verificacion` failure. PR final #51 con `Tareas en el manifiesto: 4; integradas: 2; apartadas: 2 (1 en cascada)`. Tras la ejecucion, `gh pr list --state open` dio 0 PR abiertos (comprobado aparte, no esta en el log).
- Coste: revisiones IA con la cuota de la suscripcion (unas 9 en las tres ejecuciones), sin API de pago.

**Lo que demuestra**: la revision IA no es una puerta fiable por si sola (dio verde dos veces de tres a un cambio que rompe la verificacion); con TASK-207 el lote no integra en rojo aunque la IA se equivoque.

**Revision** (ronda 1, rust-wasm-reviewer, `aprobada-con-correcciones`): MEN-1 (el Resultado afirmaba el verde de la IA sobre R y los 0 PR abiertos sin que lo mostrara el log) corregido citando la lectura en GitHub. Aceptados: MEN-2, la prueba no asevera el check `verificacion` de cada cabeza y acepta `tope-con-bloqueantes` para R (los dos caminos reales; lo de cada cabeza queda en la evidencia de GitHub de arriba); MEN-3, `conducir` no tiene reloj global (240 vueltas; lo mitiga el aserto de `guardar` sin commit).

**Pendiente fuera de esta tarea**: el freno del lote ante una correccion sin commit (ejecucion 1); el test `actualizar_cli::ejecutar_con_limite_devuelve_lo_leido_si_un_nieto_retiene_stdout` fallo una vez en la verificacion del freno del plugin con el E2E compilando a la vez y paso 3/3 aislado (intermitente por carga).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T22:47:35Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T22:52:07Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T22:52:08Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T03:05:37Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T03:33:32Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T22:52:01Z | diseno | agente:a0ddf0b7904fa56fa | 46 | 67489 | 954477 | 15027 | 30 | 1037039 | - | - |
| 2026-12-16T03:05:37Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 82 | 306646 | 7583034 | 28253 | 7 | 7918015 | - | - |
| 2026-12-16T03:09:42Z | revision | agente:a1c755a4eaa00b766 | 28 | 112908 | 1245952 | 11099 | 5 | 1369987 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 9be4165b
- 4D — 9be4165b: helper buscado (`Arnes`, `Limpieza`, `agente_app`, `agente_git::clonar`/`identificar`, `Clon::git` hecho `pub` en vez de copiarlo, `comun::{correr, hasta_no_agotada, valor}`; el bucle de 196b extraido a `LoteReal`, no copiado), usos buscados (`lote_real_contra_github` llama a los mismos helpers), criterios citados (C1), 0 tests mutados contra el E2E (coste; las mutaciones de la puerta y el arrastre las matan los dobles de 091a y TASK-207)
- 4D menores — (sin codigo): MEN-1 corregido en el Resultado, 0 tests nuevos

## Verificacion ligera

- 2026-12-16T03:09:43Z: ronda 1; commit revisado 052c8c4042f24c2e3be7b630ff0c613af3457b41; commit verificado 5b3028248f1d335ef05bfa7f08b46f9851d5127e; ficheros: ninguno; corregidos: ninguno; pendientes: ninguno

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 281 min
- Paso de la hora: 281 min reales frente a 55 estimados
- Cierre (finish): 1425 s, de 2026-12-16T03:09:47Z a 2026-12-16T03:33:32Z
