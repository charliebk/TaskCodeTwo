---
formato: 2
id: "TASK-198"
titulo: "Mensajes de tc2 para la persona: finish sin workflow, ayuda de identidad y plan, URL del PR"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "mensajes"]
complejidad: "simple"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-198-mensajes-de-tc2-para-la-persona-finish-s"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-15"
actualizado: "2026-12-15"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Arreglar en el codigo los tropiezos G3 y G6 del ensayo de TASK-071b que TASK-195a dejo fuera: finish sin workflow de revision IA no debe mandar relanzar review, tc2 ayuda identidad y plan deben explicar TC2_TOKEN_PERSONA y el terminal, y review debe dar la URL del PR

Nota (parada del 2026-12-16): el punto de finish sin workflow de revision IA pasa a TASK-209.

## Criterios de aceptacion
- [ ] tc2 ayuda identidad y tc2 ayuda plan citan TC2_TOKEN_PERSONA y el terminal, con test
- [ ] tc2 review da la URL del PR ademas de pr=N, con test
