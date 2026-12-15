# Plan — TASK-091: F9-4b Prueba nocturna de un lote de 10 tareas

(Lo consolida el agente unificador a partir de 3 roles de brainstorm lanzados en paralelo: arquitectura, riesgos, testing. Se lanzaron 3 por complejidad alta por heuristica (6 dependencias). No hubo rol de rendimiento. Los desacuerdos se senalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto

Duracion estimada: 45 min (parte a del troceo; la tarea entera estimaba 90 min)

HECHO COMPROBADO (orquestador, manda sobre las salidas): el check `revision-ia` que exige `tc2 lote` para integrar sale de `.github/workflows/revision-ia.yml`, que llama a la API de Anthropic con `ANTHROPIC_API_KEY` (linea 506) y necesita `TC2_APP_REVISOR_ID`/`TC2_APP_REVISOR_CLAVE`. Carlos prohibio el gasto extra y el repo E2E es publico sin secretos. Con las restricciones de hoy el lote no puede integrar ninguna tarea, y el criterio «PR del lote, informe y ninguna integracion en rojo» NO se puede cumplir de verdad. La duracion de 90 min vale solo si se elige la salida (b) o (c) de la ultima seccion; con (a) la tarea se bloquea.
- No se construye nada en `tc2 lote` (rol arquitectura): la tarea es un ensayo. Se amplia `crates/tc2/tests/lote.rs` (rol testing) y se hace un ensayo corto con evidencia en `evidencia/`.
- Orden: leer que asevera hoy cada test de `lote.rs` -> ampliar a 10 tareas con fallos inyectados -> mutacion -> ensayo en E2E hasta donde llegue -> evidencia de lo verificado y lo no verificado.

## Reutilizacion (Regla 4D)
- `crates/tc2/tests/lote.rs` (repo bare local con dobles de la forja; `nunca_integra_en_rojo_ni_sobre_ajeno`, `rojo_aparta_con_dependientes_y_sigue`, `pr_final_lleva_informe`, `informe_sin_dar_paso`) — se amplian, no se duplican.
- `tc2 lote --informe` (`informe::informe`), `--reanudar`, diario `lotes/<nombre>.yml` y evento `reconciliada` (`lote/diario.rs`) — ya cubren F9-4b; no se toca `lote/`.
- Skill `auto` como arnes de bucle (rol arquitectura) y ensayo de la TASK-071b como modelo de `evidencia/`.
- Nuevo: ninguna pieza de produccion. Un script determinista que sustituya al agente en el E2E (rol testing) solo si se elige (b)/(c).
- Sin cubrir de 4D: nadie busco todos los usos de la deteccion del check `revision-ia`; hay que listarlos antes de implementar.

## Desacuerdos entre roles, y como se resuelven
- Alcance del ensayo — arquitectura: solo 3-4 tareas, el «10» y lo «nocturno» quedan no verificados / testing: ejecucion unica de 10 con evidencia — gana arquitectura para lo real; el 10 se prueba en `lote.rs` con dobles (testing) — hoy no hay forma de integrar 10 reales y el hecho del orquestador lo refuerza.
- Agente real o script — arquitectura: bucle con el agente (`auto`) / testing: script determinista en el E2E para no gastar — gana testing — respeta «sin gasto»; el coste: no se prueba el agente (tampoco lo pide el criterio).
- Revision IA ausente — arquitectura: instalar el workflow a mano en el E2E vale si no gasta; el parche es del ensayo, la correccion es otra tarea / riesgos: una puerta ausente aparta la tarea, nunca cuenta como verde — gana riesgos; el workflow instalado SI gasta (hecho del orquestador), asi que el parche de arquitectura queda descartado.
- Llamar a `finish` — arquitectura: el cierre exige la puerta / testing: se prueba hasta el PR sin `finish`, un doble seria probar el doble — gana testing; queda sin verificar el cierre.
- Honestidad del enunciado — riesgos: prometer «10 reales desatendidas, aprobadas y revisadas» no es honesto hoy; arquitectura lo comparte — no hay conflicto de fondo; el plan lo declara.
- Salida que falto: ninguna. Alarma parcial: los tres asumieron antes de la comprobacion que el workflow podia no gastar; solo el orquestador lo desmintio.

## Riesgos aceptados y que los contiene
- Integracion «verde» sobre puerta vacia — riesgos — el informe declara por tarea que puertas se ejecutaron y cuales no existian; puerta ausente aparta.
- Sesion de suscripcion cortada a mitad de noche — riesgos — diario antes/despues de cada paso; informe generable desde diario incompleto.
- Muerte entre merge y evento `integrada` — riesgos — `--reanudar` reconcilia contra git (evento `reconciliada`).
- Dano al E2E publico compartido, restauracion no limpia — riesgos — SHA y refs anotados antes, solo se restaura lo creado, sin force-push a ramas ajenas.
- Presupuesto de tokens no medible con suscripcion — riesgos — fiable solo el de tiempo; tokens como estimacion en el informe.
- Squash en el PR final — riesgos — merge `--no-ff`; si se fuerza squash, el lote espera.
- Sin cubrir: la integracion real con revision IA (el criterio) — ningun rol la resolvio — sube a decision humana.
- Suposicion no verificada: `--reanudar` reconcilia en ambos sentidos — riesgos — probar con fallo inyectado en `lote.rs`.
- Suposicion no verificada: el diario guarda motivo del apartado y dependientes; `auto` expone tokens; los dobles reproducen GitHub; los tests existentes aseveran lo que dicen sus nombres (solo se leyeron nombres) — testing — leerlos antes.
- Suposicion no verificada: 10 tareas reales baratas en carril permitido; `automatico` acepta recomendaciones en todas las fases — arquitectura — mirar el backlog.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- Ninguna integracion en rojo con 10 tareas (1 en rojo, 1 con CRITICO, 1 dependiente): primer padre de cada merge es el anterior y las apartadas no estan en la rama — repo bare de `lote.rs` — `integrar_en_lote` salta la comprobacion de verde o se invierte el orden — testing.
- Mutacion obligatoria: con la puerta forzada a verde, `nunca_integra_en_rojo_ni_sobre_ajeno` se pone roja; si no, es un disfraz — testing.
- Diario tras un rojo: tarea apartada con motivo y dependientes — ampliar los tests existentes — dejar de escribir el motivo — testing.
- PR del lote con informe (cifras contrastadas con diario y git) — `lote.rs` y, si hay (b)/(c), E2E `#[ignore]` con `TC2_E2E_*` — `--informe` omite apartadas — testing.
- Fallo inyectado (muerte tras merge, antes de `integrada`) y `--reanudar` sin repetir — `lote.rs` — quitar la reconciliacion — riesgos.
- Un E2E real de 2-3 tareas con script en vez de agente — solo si (b)/(c) — `git log --first-parent origin/lote/<n>` distinto del diario — testing.

## Troceo

### Parte a: ampliar lote.rs a 10 tareas
Duracion estimada: 45 min
`crates/tc2/tests/lote.rs` con dobles: 10 tareas con una en rojo, una con CRITICO y una dependiente; mutacion de la puerta forzada a verde; diario con motivo y dependientes; muerte tras merge y `--reanudar` sin repetir. 45 min, sin red ni gasto.

- [ ] lote.rs lleva un lote de 10 tareas con una en rojo, una con CRITICO y una dependiente: integra las demas, aparta esas tres con su motivo en el diario y nunca integra en rojo (mutacion de la puerta forzada a verde: rojo)
- [ ] lote.rs mata el lote tras un merge y antes de `integrada`; `tc2 lote --reanudar` reconcilia sin repetir la integracion

### Parte b: lote real de 4 tareas en el E2E
Duracion estimada: 50 min
Ampliar `lote_real_contra_github` (TASK-196b) o una prueba hermana `#[ignore]`: 4 tareas, dos que se integran con `revision-ia` verde, una en rojo que se aparta y su dependiente; PR final con informe; evidencia en `evidencia/`. 45 min; una ronda de revision IA de la suscripcion por tarea integrada. Depende de la parte a.

- [ ] Un lote real de 4 tareas en charliebk/taskcodetwo-e2e-github integra 2 con revision-ia verde de la App 5846307, aparta la roja y su dependiente, y abre el PR final del lote con su informe, sin ninguna integracion en rojo; evidencia en el Resultado

## Lo que necesita decision de una persona
- Salida (a), RECOMENDADA: bloquear TASK-091 hasta una tarea nueva «revision IA sin API de pago»; respeta «sin gasto», pero retrasa F9-4b. Solo 091-1 puede adelantarse.
- Salida (b): autorizar gasto de la API de Anthropic y poner `ANTHROPIC_API_KEY` y `TC2_APP_REVISOR_*` en el repo E2E publico; es la unica que cumple el criterio hoy, pero contradice «sin gasto» y exige secretos en un repo publico (los roles riesgos y arquitectura lo descartaron por diseno).
- Salida (c): ensayo corto hasta donde llegue sin integrar; poco valor, no demuestra «ninguna integracion en rojo» porque no integra nada.
- Duracion de 90 min y troceo en 091-1/091-2 — la estimacion es del unificador, no de ningun rol.

## Decision tomada (2026-12-13)

Salida (a), la recomendada, por la regla de la cadena («si necesita respuestas
escoge la recomendada») y la restriccion de Carlos «sin gasto extra»: TASK-091
queda bloqueada hasta la tarea nueva «Revision IA sin API de pago» (TASK-196),
que pasa a ser su dependencia. No se aprueba ni se trocea hasta entonces; si
Carlos autoriza gasto y secretos en el repo E2E (salida b), se retoma desde
aqui con `/taskcode-plugin:approve TASK-091`.

## Actualizacion (2026-12-16, decidido por Carlos)

El bloqueo de la salida (a) ya no existe: TASK-196b dejo `revision-ia` con `CLAUDE_CODE_OAUTH_TOKEN` (cuota de la suscripcion, sin API de pago) y un lote real de 2 tareas integradas con su check verde (`lote_real_contra_github`). Carlos decide trocear en 091a y 091b y que el lote real sea de **4 tareas** (dos integradas, una en rojo apartada y su dependiente); el «10» se prueba en local con dobles en la parte a.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-15: TASK-091a, TASK-091b, todas en la misma rama. Este plan es el de TASK-091a; las demas partes se planifican al empezarlas.
