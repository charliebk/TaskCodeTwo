---
formato: 2
id: "TASK-039"
titulo: "F4-4 Orquestador del modo automatico"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-039-f4-4-orquestador-del-modo-automatico"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 37873935
tokens_revision: null
creado: "2026-11-14"
actualizado: "2026-11-30"
dependencias: ["TASK-033", "TASK-037", "TASK-048", "TASK-085"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Orquestador del modo automático: encadena plan → start → implementación → review → correcciones y para en las puertas del carril (RF-21)

Tarea F4-4 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F3-6, F4-2, F6-2.

Contexto (Carlos, 2026-11-14, RR-17, imprescindible): para cada tarea y cada rol (diseño, implementación, revisión) hay que elegir las skills y los agentes adecuados y el modelo según complejidad y carril, solo entre lo que está instalado en la máquina y el proyecto, anotar la elección en la tarea y medir si acierta (hallazgos por revisora y coste por modelo). En la 0.16 existe con `catalogo-skills.yml`, `skills_recomendados` y `modelo_sugerido`, pero se usó en 21 / 0 / 2 tareas de ToolsaWeb / OpenDockTrading / TaskCode porque el catálogo apenas se configuró: hoy la elección la hace el agente sin criterio registrado. Nada debe decidirlo el modelo «a ojo»: reglas deterministas. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §1–4.

## Criterios de aceptacion
- [x] Una tarea fix va de planificada a PR listo sin intervención — `crates/tc2/tests/auto.rs::una_fix_de_planificada_a_pr_listo`: un bucle que solo obedece la línea de `tc2 auto` lleva una fix de `planificada` a `auto esperando fase=merge-pr accion=detener motivo=merge-pr ... pr=12 hallazgos=verde ronda=2`, con una ronda rojo → verde (plan → diseño → start → implementación → review → corrección → review → merge-pr). Con agente y revisor **dobles** (decisión D4 de la persona); con el modelo real, no verificado. `sin_revisor_para` y `un_fallo_del_entorno_para_sin_gastar_ronda`: paran sin gastar ronda.
- [x] Cumple lo que pide la tarea F4-4 del plan y los requisitos que cita — RF-21 (encadena y para solo en las puertas del carril): `carril::accion` es la única fuente de paradas; `accion_nunca_continua_en_las_paradas_fijas` recorre carril declarado × efectivo × tipo × base × modo × configuración × ronda × fase sin un `continuar` sobre `approve`, `merge-pr` ni `tag`. RR-17: `auto` delega con el agente y el modelo de `roles.*` y falla cerrado sin ellos (`sin-roles`), sin `carril:` (`sin-carril`) o con el modo congelado por la 0.16 (`sin-modo-congelado`) — `auto::fase::tests::congelado_falla_cerrado`, `plan::operacion::tests::la_fila_de_la_016_no_congela`. Filas de `start`, `review` y `ciclo` con el modo congelado y `decidido_por` de quien lanza (E2E y `la_pausa_lleva_el_modo_congelado`). La medición del acierto (hallazgos por revisora, coste por modelo) queda fuera, como dijo el plan (F8-6).

## Resultado

Commit de código `f67b0cc3`. Suite completa (`cargo test --workspace --locked --no-fail-fast`): 792 pasados, 0 fallados, 2 ignorados (52 binarios); `cargo fmt --all --check` y `cargo clippy --workspace --all-targets --locked -- -D warnings` limpios.

Hecho, según el plan aprobado (sin trocear; D2 a, D3 b, D4 a):

- `carril.rs`: `Fase`, `Accion`, `Politica`, `politica`, `minimo`, `efectivo`, `Situacion` y `accion` (F1-10 decisiones 1, 4, 5 y 6). `approve`, `merge-pr` y `tag` se resuelven antes que la política y el modo.
- `auto/` (`tc2 auto [--json] TASK-NNN`): un paso por llamada, sin estado propio; ejecuta `plan_en`, `start_en` o `review_en`, delega (`esperando` + `delegar=diseno|implementacion|correccion agente= modelo=`) o para. Fin del trabajo delegado deducido de los ficheros de la rama; worktree sucio para (`worktree-sucio`). `sin-revisor`, `revision-ia` o hallazgos sin leer e `incompleta` paran (nunca verde); un fallo del entorno sale `motivo=entorno-no-responde` sin gastar ronda; el `tope` del revisor y la ronda siguiente sobre el tope pasan por `accion` (`preguntar`).
- `modo_congelado` solo cuenta filas `plan` de tc2 (versión del binario o 2.x+); `toma::operacion::MODO` desaparece y sus tres usos (start, review, ciclo) usan `plan::operacion::modo_de_fila`. `MODOS` duplicaba `ModoFlujo`: ahora `ModoFlujo::desde`.
- `lib.rs`: orden `auto` con el entorno de `review` (`con_plataforma`, compartido con `review`). Skill `plugin/skills/auto/SKILL.md` (atajo que repite `tc2 auto`). Adenda de TASK-039 en el ADR F1-10.

Mutantes (los del plan de pruebas, todos en rojo y restaurados reescribiendo el fichero; `git diff` vacío): `accion(merge-pr)` → `continuar` (2 unitarios de `carril` y el E2E C1 en rojo); paradas fijas tomadas de `politica.paradas` (2 unitarios); sin filtro de versión en `modo_congelado` (3 unitarios); modo `manual` fijo en `ciclo` (`la_pausa_lleva_el_modo_congelado`); `sin-revisor` leído como verde (`sin_revisor_para`); `sinred` no clasificado como entorno (`un_fallo_del_entorno_para_sin_gastar_ronda`).

Ronda 1 (commit `e4dd026f`): la tabla de `review` es la función pura `auto::tras_review`, con el unitario `tabla_tras_review`; E2E `una_fix_que_toca_github_vuelve_a_plan` (subida de carril por ficheros → `vuelve-a-plan`). Los ficheros de la rama se comparan con `git::base_de_rama` (`main` para `hotfix/*`) y un fallo de git al leerlos para con `entorno-no-responde` (falla cerrado; antes se leía como «sin commits»); de `carril::minimo` solo `sin-ficheros` es benigno. `hallazgos::ronda::tope_efectivo` sustituye el cálculo repetido en `auto` y `hallazgos/orden.rs`. Suite completa: 1023 pasados, 0 fallados, 13 ignorados (52 binarios); fmt y clippy limpios. Mutantes en rojo y restaurados: `ronda + 1` → `ronda`, rojo → `Continuar`, `incompleta` → `merge-pr`, `hallazgos-incompleta` → `hallazgos-sin-leer` (`tabla_tras_review`) y `minimo.unwrap_or(declarado)` → `declarado` (el E2E nuevo). El fallo de git a mitad del paso no tiene test (sin andamiaje).

Desviaciones del plan (lo más cercano, anotado también en la adenda):

- Las delegaciones no consultan `accion` (no son fases); se consulta antes de cada orden, en `approve`/`merge-pr` y antes de delegar una corrección. Con `paradas_extra` o en `manual`, `auto` para cada vez que llega a esa fase y la persona sigue con la orden suelta.
- «Tarea con selección de F4-6» se reconoce por `roles.*.reglas` (la plantilla de F1-9 ya trae `implementacion.modelo: sonnet`), como hace `approve`.
- Las paradas que esperan a una persona salen `esperando`; las guardas, `rechazada`. `Politica` no lleva revisoras ni checks (los añade F6).
- Dictamen `incompleta` (sin cubrir en el plan): parada `hallazgos-incompleta`.
- La regla «fila de tc2» depende de la versión: hoy tc2 es `0.0.0` y la 0.16 escribe `0.16.x`/`0.20.x`; si tc2 publicara una 0.x distinta de la del binario antes de la 2.0, sus filas no congelarían (falla cerrado).

No verificado:

- Con el modelo real: el agente y el revisor del E2E son dobles; ni `revision-ia` real ni un agente real han recorrido el bucle (sin saldo de API, consigna de no gastar).
- La skill `auto` no se ha ejecutado en Claude Code.
- El E2E de `plan` lee el inventario de `~/.claude` de la máquina (como `tc2 plan`); el agente de diseño anotado depende de lo instalado.
- Riesgo aceptado A5 (token de `gh` al alcance del agente): `auto` nunca lanza `approve` ni `finish`, pero no lo impide la plataforma.
- El cerrojo de verificación queda para una tarea aparte (D4 a).

## Autorrevision

- 4D — f67b0cc3: helper buscado, usos buscados, criterios citados, 6 tests mutados
- 4D ronda 1 — e4dd026f: helper buscado, usos buscados, criterios citados, 5 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-22T20:54:40Z | plan | automatico | persona | 0.16.1 |
| 2026-11-30T07:12:19Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T07:12:20Z | start | automatico | persona | 0.20.0 |
| 2026-11-30T08:41:26Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T10:05:52Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T10:39:23Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-30T08:41:26Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 14 | 53792 | 974217 | 2817 | 1 | 1030840 | - | - |
| 2026-11-30T08:41:26Z | implementacion | agente:a6a55e67f0fa0c7d4 | 264 | 1481851 | 35250189 | 110791 | 43 | 36843095 | - | - |

## Duracion

- Estimada: — (no se entiende: 420 min (de la rama abierta al cierre con merge; senales: ~10 ficheros de codigo previstos, 4 capas carril/auto/contrato-CLI/skill, 2 criterios el segundo abierto). Conviene trocear en (a) `carril` puro y (b) `auto`: decision abajo.)
- Real (de la rama abierta al cierre con merge, sin pausas): 207 min
- Cierre (finish): 1534 s, de 2026-11-30T10:13:49Z a 2026-11-30T10:39:23Z
