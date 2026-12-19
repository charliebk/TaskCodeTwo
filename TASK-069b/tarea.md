---
formato: 2
id: "TASK-069b"
titulo: "cinco tareas de Topoplanet con la 2.0 (parte b de TASK-069)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-069-f9-7-piloto-topoplanet-actualizado"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 4710540
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-16"
actualizado: "2026-12-17"
dependencias: ["TASK-069a", "TASK-209e", "TASK-093a", "TASK-072"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-069 (F9-7 Piloto: Topoplanet actualizado y 10 tareas con la 2.0), partes TASK-069a, TASK-069b, TASK-069c en la rama feature/task-069-f9-7-piloto-topoplanet-actualizado.

Trabajar de principio a fin con `tc2 auto`, un PR por tarea, cinco tareas de Topoplanet; Carlos hace `approve` y el merge de cada una. Tras la primera, comprobar que el panel de Topoplanet ve la tarea y su cierre. Anotar coste, duracion, rondas y hallazgos de cada una y sacar la tabla de metricas.

Parada del 2026-12-16 (decisiones de Carlos): el piloto se reduce a cinco tareas y la parte c se cancela (sus metricas y su lista de comprobacion pasan aqui); una de las cinco es el arreglo del coste a 0 del panel de Topoplanet con el formato 2 (hallazgo B de la 069a: `herramientas/panel/src/lectura.rs` solo lee `modelo_sugerido` y el formato 2 lo guarda en `roles.implementacion.modelo`), dada de alta con `tc2`; las otras cuatro son TASK-022, 043, 044 y 045. Depende de TASK-209 (revision local y cierre sin puertas): sin ella `tc2 finish` no cierra en Topoplanet.

Reformulacion de Carlos (2026-12-17): la parte b pasa a ser la sustitucion de TaskCode actual por TaskCodeTwo en Topoplanet sin perder datos. Primero un ensayo completo en un clon (en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-069b): `tc2 actualizar` con el informe sin perdida de la TASK-212 (recuperando lo que la 069a ya descarto), desinstalacion de la 0.16 (TASK-093) y las cinco tareas con `tc2 auto`. Despues, con el visto bueno de Carlos, lo mismo en el repo real. Depende de TASK-093.

Estrategia de Carlos (2026-12-18, patron estrangulador; ver docs/plan/PLAN-CIERRE.md): Topoplanet se migra despues de la 2.0.0, como primer proyecto de Carlos tras este repo. Usa `tc2 desinstalar --taskcode --proyecto --desde <sha>` (TASK-093a); quitar TaskCode de la maquina (TASK-093b) no se hace aqui. La limpieza de lo versionado (ordenes `git rm`) y de `.claude/` la hace esta tarea, y comprueba que la 0.23 no actua en el proyecto migrado (TASK-217).


## Criterios de aceptacion
- [ ] En un clon de Topoplanet: informe sin perdida en verde (0 datos perdidos, incluido lo recuperado de la 069a) y desinstalacion de TaskCode legacy (`--taskcode --proyecto`) sin rastro, con las ordenes `git rm` ejecutadas y `.claude/` limpio; despues lo mismo en el repo real con el visto bueno de Carlos
- [ ] Cinco tareas de Topoplanet elegidas por Carlos, trabajadas de principio a fin con la 2.0 (`plan`, `approve` por Carlos, `start`, `review`, `finish` con merge de Carlos), con la version de `tc2` en sus `## Transiciones`
- [ ] Tabla de tokens por fase, minutos, rondas y hallazgos (5 de la 2.0 frente a las 5 ultimas de la 0.16 por fecha de `finish`), reproducible con `tc2 metricas --json --repo <Topoplanet>` y el filtro escrito
- [ ] Lista de comprobacion de F9-7, RR-13 y RR-04 con su evidencia (linea o SHA)
- [ ] El panel de Topoplanet ve esas tareas y sus fechas de cierre tras la primera

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T22:25:31Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T22:32:33Z | diseno | agente:aa6c1358096fe8ea6 | 100 | 141574 | 4541734 | 27132 | 66 | 4710540 | - | - |
