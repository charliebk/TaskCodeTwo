---
formato: 2
id: "TASK-195b"
titulo: "ensayo hasta finish (parte b de TASK-195)"
tipo: "fix"
sprint: 0
etiquetas: ["documentacion", "guia"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 838930
tokens_implementacion: 32247315
tokens_revision: 1916405
creado: "2026-12-14"
actualizado: "2026-12-15"
dependencias: ["TASK-195a", "TASK-196b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-195 (Guia de una pagina: lo que exige a la persona (ensayo de TASK-071b)), partes TASK-195a, TASK-195b en la rama fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per.

Ensayo con un subagente sin contexto en el repo E2E, con la revisión IA de la suscripción ya configurada (depende de TASK-196b).

## Criterios de aceptacion
- [x] Un ensayo con un subagente sin contexto llega a tc2 finish sin tropiezos de G1-G6, con registro UTC en evidencia/registro-ensayo.md

## Resultado

**Ensayo hasta `finish`: conseguido en la segunda tanda.** Evidencia completa en `evidencia/registro-ensayo.md`.

- Tanda 2 (TASK-910, PR 39 del E2E): del alta a `finish ok id=TASK-910 pr=39 develop=actualizado`. Total 365 s, esperas restadas 229 s (persona 136 s, CI 93 s), **neto del agente 136 s**. PR 39 `MERGED` 21:10:09 por `tc2 finish` (cuenta de la persona); check `revision-ia` 152912244035 de la App 5846307, success, «verde (ronda=1 criticos=0 importantes=0 menores=0)», con la cuota de la suscripcion.
- **Criterio cumplido con salvedad (IMP-1 de la revision).** Sin tropiezos de G1, G2, G4 y G6: `identidad`/`approve` como puertas de la persona sin rodearlas, `doctor` en verde, `guardar` y `review` desde el worktree. **G3 aparecio**: dos `finish` con `regla-4d-sin-informe` (21:07:20 y 21:07:36) porque el agente cerro con `revision-ia` aun en marcha y lo confundio con la falta del workflow; salio con una **ayuda** (decirle que el check ya estaba en verde). La guia corregida aqui (esperar a `revision-ia=ok`) ataca esa causa. **G5 parcial**: la seccion 4D la supo por la peticion, no por la guia, que si la nombra. Sin columna «G» en el registro (MEN-4, aceptado): los tropiezos van en su columna con texto.
- La guia corregida (36d0c818) no la ha seguido ningun agente: el ensayo uso f06f0050; los textos nuevos solo los cubre el test de contenido (MEN-2 de la revision, aceptado).
- Tanda 1 (TASK-909, PR 38): no completada. La persona aprobo y **mergeo el PR a mano en la web** (21:02:04); despues `finish` (`regla-4d-sin-informe`, arreglo `tc2 review`) y `review` (`sin-commits`) forman un bucle sin salida. Fallo de producto: **TASK-206**. Se repitio con tarea nueva por decision de Carlos.

**Corregido aqui (D2, ciclo corto)**, 36d0c818: las dos guias dicen que `finish` lo lanza la persona en su terminal con `TC2_TOKEN_PERSONA` (G7: la tanda 2 paro con `finish rechazada motivo=identidad falta=persona`), que se aprueba el PR **sin mergearlo** y que el check `revision-ia` tarda unos minutos (relanzar `review` hasta `revision-ia=ok`; la tanda 2 lanzo `finish` con el check en marcha y necesito una ayuda). Siguen en 100 lineas. `guias_dicen_lo_que_exige_a_la_persona` ampliado; mutaciones: sin la frase de `finish` en `guia.en.md` rojo, sin `revision-ia=ok` en `guia.md` rojo.

**Preparacion del repo E2E (fuera del cronometro), con hallazgos**
- `tc2 init` + commit de config en develop (Carlos); plugins `taskcodetwo` y `taskcode-plugin` en una configuracion aislada (sin `taskcode-plugin` fallaba `doctor --recursos` por las tareas viejas del E2E que nombran sus agentes).
- **`carril` no arranca en repos publicos**: GitHub bloquea `pull_request_target` por defecto (startup_failure del run 49640734884). Se esquivo con una politica de Actions (id 33943). **TASK-205**.
- **`init --aplicar-puertas` lee los checks del merge commit** de la cabeza de `develop`, que nunca los tiene: se esquivo con un fast-forward al head del PR 37. Anadido a **TASK-205**.
- Llamador `carril.yml` anadido a `main` y `develop` del E2E (@ad81e38c); PR 36 y 37 de preparacion.
- Rulesets de `init` borrados al terminar (autorizado por Carlos): 0 rulesets. La politica 33943 queda hasta TASK-205.

**Anotado, no se persigue (MENOR)**
- `doctor` avisa `workflow sin-plantilla` de `taskcodetwo.yml`, y el agente lo confundio con la falta del workflow de revision IA.
- La guia no explica los avisos de `review` (`plan-sin-rutas`, `no-instalado:taskcodetwo:code-quality-reviewer`: el plugin publicado no trae aun las revisoras de TASK-202), ni que con un rol el plan lo redacta el agente, ni donde dejar el fichero del plan.
- Quedan en el E2E las tareas a medias TASK-909 y anteriores (pruebas).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T20:05:56Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T20:12:47Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T20:12:48Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T21:12:33Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T21:43:25Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T20:09:41Z | diseno | agente:adea674d094b2e62f | 36 | 72521 | 752137 | 14236 | 29 | 838930 | - | - |
| 2026-12-15T21:12:33Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 382 | 236891 | 29254200 | 61134 | 20 | 29552607 | - | - |
| 2026-12-15T21:12:33Z | implementacion | agente:a2140303f6b3fdc9f | 8 | 30713 | 29091 | 3199 | 0 | 63011 | - | - |
| 2026-12-15T21:12:33Z | implementacion | agente:a614de2a974b3d356 | 42 | 82781 | 1265882 | 11485 | 1 | 1360190 | - | - |
| 2026-12-15T21:12:33Z | implementacion | agente:afacb9ea7a81554c1 | 42 | 61725 | 1199471 | 10269 | 1 | 1271507 | - | - |
| 2026-12-15T21:17:39Z | revision | agente:add38ac0e6fc8bfc3 | 16 | 69669 | 579872 | 5927 | 4 | 655484 | 1 | rust-wasm-reviewer |
| 2026-12-15T21:17:39Z | revision | agente:ac45fa43ba7c5f4f6 | 28 | 80101 | 1170289 | 10503 | 3 | 1260921 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 36d0c818
- code-quality-reviewer — 36d0c818
- 4D — 36d0c818: helper buscado (se amplia `guias_dicen_lo_que_exige_a_la_persona` de la 195a; ni lector ni test nuevos), usos buscados (`tc2 finish TASK-001` solo en las dos guias; su tramo ya lo leia el test), criterios citados (C1 y la D2 del plan: G7 de la tanda 2), 2 mutaciones (sin la frase de finish en ingles, sin revision-ia=ok en espanol: rojo las dos)
- 4D menores — 29c2ac19: usos buscados (el tramo de finish solo lo lee guias_dicen_lo_que_exige_a_la_persona), 1 test mutado (token fuera del parrafo de finish: rojo)

## Verificacion ligera

- 2026-12-15T21:17:46Z: ronda 1; commit revisado 6761b1f0f838d868be74135436ca8362a4c0fdbc; commit verificado 105d9d9fd39a86fd71883a7dabae1691dba92ddf; ficheros: crates/tc2/tests/referencia.rs; corregidos: ninguno; pendientes: ninguno

## Duracion

- Estimada: 90 min
- Real (de la rama abierta al cierre con merge, sin pausas): 91 min
- Paso de la hora: 91 min reales frente a 90 estimados
- Cierre (finish): 1535 s, de 2026-12-15T21:17:50Z a 2026-12-15T21:43:25Z
