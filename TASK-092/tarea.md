---
formato: 2
id: "TASK-092"
titulo: "F9-8b Piloto final: TaskCodeTwo con la 2.0 completa"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-092-f9-8b-piloto-final-taskcodetwo-con-la-2"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-11-14"
actualizado: "2026-12-27"
dependencias: ["TASK-040b", "TASK-136", "TASK-264", "TASK-265", "TASK-266", "TASK-267", "TASK-268", "TASK-269", "TASK-270", "TASK-271", "TASK-272", "TASK-273", "TASK-274", "TASK-275", "TASK-276", "TASK-277", "TASK-278", "TASK-284", "TASK-285", "TASK-286"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Piloto final: TaskCodeTwo actualizado a la 2.0 completa con `taskctl actualizar` y 10 tareas suyas trabajadas con ella, incluida al menos una en paralelo por dos personas o agentes

Tarea F9-8b del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-7, F4-5.

Contexto (Carlos, 2026-11-14): en H9 el último piloto es el propio TaskCodeTwo, después del piloto en Topoplanet (F9-7; ToolsaWeb, F9-8, descartada el 2026-12-01, TASK-171) y antes de publicar la 2.0.0 (F9-9). El relevo de F4-5 pasa TaskCodeTwo a la 2.0 a mitad de camino con lo que haya hasta H4; este piloto lo valida con la 2.0 completa. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5.

Estrategia de Carlos (2026-12-18, patron estrangulador; ver docs/plan/PLAN-CIERRE.md): esta tarea es tambien el hito de pruebas dentro del propio repo, despues del panel: ejercita todas las funcionalidades de tc2 y comprueba que el comportamiento es el adecuado. Ya no depende del piloto de Topoplanet (TASK-069b), que pasa a despues de la 2.0.0; las metricas se comparan con la 0.16/0.23 de este mismo repo.


## Criterios de aceptacion
- [ ] Sin pérdida de tareas ni historial
- [ ] métricas frente a TaskCode legacy en este mismo repo (el piloto de Topoplanet pasa a despues de la 2.0.0)
- [ ] lo que falle bloquea la 2.0.0
- [ ] Cumple lo que pide la tarea F9-8b del plan y los requisitos que cita
- [ ] Lista de todas las funcionalidades de tc2 y, por cada una, una prueba ejecutada en este repo con su resultado; cada fallo, una tarea nueva con su id
