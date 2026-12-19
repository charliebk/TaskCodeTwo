---
formato: 2
id: "TASK-072"
titulo: "F9-9 Publicar 2.0.0"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-072-f9-9-publicar-2-0-0"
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
actualizado: "2026-11-14"
dependencias: ["TASK-068b", "TASK-071b", "TASK-092", "TASK-218"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Publicar 2.0.0 (ejecutables, instaladores y plugin en el marketplace)

Tarea F9-9 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-6, F9-7, F9-8b, F9-9a, F9-10.

Contexto (Carlos, 2026-11-14): en H9 el último piloto es el propio TaskCodeTwo, después del piloto en Topoplanet (F9-7; ToolsaWeb, F9-8, descartada el 2026-12-01, TASK-171) y antes de publicar la 2.0.0 (F9-9). El relevo de F4-5 pasa TaskCodeTwo a la 2.0 a mitad de camino con lo que haya hasta H4; este piloto lo valida con la 2.0 completa. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5.

Estrategia de Carlos (2026-12-18, patron estrangulador; ver docs/plan/PLAN-CIERRE.md): la 2.0.0 sale cuando tc2 se ha construido a si mismo (TASK-040) y el hito de pruebas (TASK-092) esta en verde. Topoplanet (TASK-069b), los demas proyectos (TASK-219) y quitar TaskCode de la maquina (TASK-093b) van despues.


## Criterios de aceptacion
- [ ] Changelog, guía de actualización y release
- [ ] Cumple lo que pide la tarea F9-9 del plan y los requisitos que cita
