---
formato: 2
id: "TASK-132"
titulo: "F11-4 Esqueleto web Vue servido por tc2 panel: pestanas, tema y build embebido"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-132-f11-4-esqueleto-web-vue-servido-por-tc2"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-11-18"
actualizado: "2026-12-17"
dependencias: ["TASK-129"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Primera version visible del panel: la aplicacion Vue con sus dos pestanas vacias, servida por tc2.

Tarea F11-4 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

## Criterios de aceptacion
- [ ] tc2 panel abre el navegador con las pestanas Dashboard y Planificacion (test e2e)
- [ ] Los ficheros de la web van embebidos en el ejecutable y el build sigue siendo reproducible (F2-1)
- [ ] Funciona sin Node instalado y sin red en tiempo de ejecucion; tema claro y oscuro
- [ ] Dos paneles de dos proyectos arrancan a la vez sin choque de puerto, cada uno en un puerto libre que se muestra al arrancar (test); con `--puerto N` ocupado falla con motivo
