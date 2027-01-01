---
formato: 2
id: "TASK-256"
titulo: "Fricciones del ciclo halladas en las TASK-236 a 238"
tipo: "fix"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-256-fricciones-del-ciclo-halladas-en-las"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:permiso", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:permiso", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:permiso", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/git.rs", "desviacion:crates/tc2/src/i18n/guarda.rs"]}
estimacion:
  calculada: "2026-12-24T21:46:34Z"
  nivel: "carril+complejidad"
  n: 9
  por_fase: {implementacion: [90, 107], rondas: [0, 0], cierre: [73, 90]}
  total: [141, 180]
  agente: null
tokens_diseno: 25455605
tokens_implementacion: 38031630
tokens_revision: 10513030
creado: "2026-12-24"
actualizado: "2026-12-25"
dependencias: []
---
## Objetivo

Corregir las fricciones 37 a 41 de la lista de hallazgos para la 210, encontradas al cerrar las TASK-236, 237 y 238, antes del piloto final (TASK-092).

## Criterios de aceptacion

- [ ] tc2 start rechaza una tarea sin plan aprobado (en-diseno o replanificada) con un motivo claro y sin cambiarla de estado (test)
- [ ] plan o start avisan cuando la tarea toca .github/workflows de que la rama la sube la persona porque la App del agente no tiene permiso workflows (test)
- [ ] el rechazo con motivo=identidad dice como lanzar tc2 identidad con TC2_TOKEN_PERSONA en el terminal de la persona (test)
- [ ] plan guardar de plan-final.md avisa si falta la seccion Reutilizacion (Regla 4D) rellena, antes de que la persona lance approve (test)
- [ ] en la ronda 2 de una revision local, el diagnostico de review y la guia dan los pasos completos para pasar los abiertos (revisoras --detalle, hallazgos abiertos, validar --abiertos, veredicto --ronda) (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado en 43c4200a (cinco fases), merge de develop 05bfafd2 y 100c593c (tests de seguridad), PR 39. Corrige las fricciones 37 a 41 de la lista de hallazgos.

- C1, fricción 38. `start` rechaza con `motivo=plan-sin-firmar` y `arreglo=tc2 approve`, sin cambiar la tarea de estado, cuando se cumplen las tres:
  - la tarea esta `en-diseno`;
  - no tiene el plan aprobado;
  - o fue replanificada (fila `replanificar` en Transiciones) o su carril exige plan.
  - Para la segunda condicion se usa `carril::politica_efectiva` y `exige_plan`, extraidas de `auto` (Regla 4D). La usan `auto`, `panel` y `start`.
  - El candado va en `Tomar::aplicar`: despues de la salida de las tareas ya empezadas y de la pausa, y en cada intento de la transaccion.
  - `auto` y `panel` tambien tienen en cuenta «replanificada», asi que `auto` se para en la puerta `approve` en vez de mandar un `start` que se rechazaria.
  - No se exige plan si la tarea es fix o errata sin replanificar, tiene `carril: null` o esta `planificada`. La politica de carriles de F1-10 no cambia.
- C2, fricción 37. Cuando GitHub rechaza el push por falta del permiso `workflows` («refusing to allow a GitHub App ... workflow»), el diagnostico dice que la rama la sube la persona. El motivo sigue siendo `remoto-rechaza`. Ademas, `plan guardar` avisa si el plan cita rutas de `.github/workflows`.
- C3, fricción 39. Texto nuevo `COMO_LANZAR_IDENTIDAD`, incluido en los rechazos de identidad. Dice que `tc2 identidad` se lanza en tu terminal, no en la del agente, con `TC2_TOKEN_PERSONA`, y que la identidad se guarda en cada clon. No interpola nada del entorno ni muestra el token.
- C4, fricción 40. `plan guardar` de `plan-final.md` avisa, sin rechazar, si falta `## Reutilizacion (Regla 4D)` rellena. Reutiliza `reutilizacion_rellena`, que pasa a `pub(crate)`. Se corrige el titulo con tilde de `guia.md:38` y `guia.en.md:38`, que `approve` no reconocia.
- C5, fricción 41. El diagnostico `ronda-repetida` da los seis pasos de la ronda 2 local en orden:
  1. `hallazgos ronda --local`;
  2. `revisoras --rutas --detalle`;
  3. `hallazgos abiertos`;
  4. `validar --abiertos`;
  5. `veredicto --ronda`;
  6. `review --informe`.
  - Las guias nombran los pasos y remiten al diagnostico, que es la unica fuente con las opciones completas. Un test comprueba cada opcion contra el parser de su orden.
- Guias en 100 lineas, el tope.

Evidencia:
- 18 mutaciones, todas matadas.
- Tests:
  - lib: 919.
  - Integracion: aprobar 11, auto 11, ciclo 26, identidad 9, lote 20, panel 14, plan 10, referencia 14, revision 18, seguridad 8, toma 14.
  - clippy y fmt limpios.
- `tc2 verificar --perfil rapida`:
  - primer intento en rojo: SEG-01 y SEG-06 de `tests/seguridad.rs` lanzaban `start` sobre una tarea en diseno sin aprobar, y el candado nuevo los rechazaba;
  - se corrigio en 100c593c: el fixture aprueba el plan con `comun::remoto::editar` y los tests siguen probando que no se ejecuta nada del repo;
  - segundo intento en verde (2939 s).

Desviaciones de los criterios, previstas en el plan:
- Criterio 2: el aviso previo no lo da `start` ni depende de que «la tarea toque» workflows. Lo da `plan guardar` cuando el plan cita esas rutas. La garantia sin falsos positivos es el diagnostico del push. Avisar por el texto de la tarea daba falsos positivos: de 6 tareas con la señal, 3 no tocaban workflows, y esta misma tarea los cita en un criterio.
- Criterio 5: la guia nombra los pasos y remite al diagnostico, para que la forma completa este en un solo sitio (Regla 4D).
- Los avisos de `plan guardar` salen por stdout, tras la linea de contrato, como todos los avisos desde la TASK-231. Por eso se ajustaron dos tests de `tests/plan.rs`.

Revision independiente (opus, taskcodetwo:code-quality-reviewer), ronda 1: verde, 0 CRITICO, 0 IMPORTANTE, 3 MENOR, aceptados sin corregir (ciclo corto):
- H1: ningun test prueba `start` con una base que exija plan por config (por ejemplo `politica_carriles.fix.plan_aprobado: true`); el mutante «con_config no guarda la config» sobrevive.
- H2: la regla «replanificada» del panel (`panel/mod.rs:137`) no tiene test.
- H3: `plan/mod.rs:84` y el comentario de `guardar_con_avisos` dicen «stderr», pero los avisos salen por stdout.
- La revisora confirma que el candado no rompe reanudar, pausa ni las fix, que no hay carrera con `replanificar`, que el diagnostico del push no da falsos positivos y que los textos de identidad no filtran ni el token ni el PATH.
- Incidencia: la revisora modifico por error dos ficheros del worktree (rutas relativas) y los restauro con `git checkout`. Se comprobo antes del cierre que el worktree estaba limpio y en 100c593c.

Seguimientos:
- H1, H2 y H3.
- `start` dice `sin-cambios` aunque escribe `en-curso` cuando la rama y el worktree ya existen (`toma/mod.rs:312-330`).
- `finish` conservo el worktree con `worktree-motivo=error` sin decir cual (fricción 42, TASK-214).

## Autorrevision

- 4D — 100c593c: helper buscado (politica_efectiva extraida de auto, reutilizacion_rellena pub(crate), con_aviso, comun::remoto::editar en seguridad.rs), usos buscados (exige_plan de auto, panel y lote; usos de start sobre en-diseno en tests; textos de identidad y ronda-repetida), criterios citados (criterios 1-5 y fases del plan), 18 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 90 | 149 | 59 | 0.39 | 0.61 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 73 | 31 | 42 | 1.36 | 2.36 |
| total | 141 | 180 | 39 | 0.21 | 0.79 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-24T20:00:36Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T20:28:39Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T21:46:34Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T00:34:46Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T01:05:40Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-25T01:05:40Z | diseno | agente:aa468a82852b8d498 | 130 | 199846 | 9900922 | 34986 | - | 10135884 | - | - |
| 2026-12-25T01:05:40Z | diseno | agente:aef4d39f2bb67b937 | 168 | 191920 | 11099348 | 51765 | - | 11343201 | - | - |
| 2026-12-25T01:05:40Z | diseno | agente:ab117d3aec35243b6 | 60 | 164812 | 3773065 | 38583 | - | 3976520 | - | - |
| 2026-12-25T01:05:40Z | implementacion | agente:a462532bef81fc22c | 322 | 663959 | 37271967 | 95382 | - | 38031630 | - | - |
| 2026-12-25T01:05:40Z | revision | agente:a0aae84f0f9168c64 | 128 | 212454 | 10266685 | 33763 | - | 10513030 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a0aae84f0f9168c64 | claude-opus-5-5 |
| agente:a462532bef81fc22c | claude-opus-5-5 |
| agente:aa468a82852b8d498 | claude-opus-5-5 |
| agente:ab117d3aec35243b6 | claude-opus-5-5 |
| agente:aef4d39f2bb67b937 | claude-opus-5-5 |
