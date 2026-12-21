---
formato: 2
id: "TASK-132"
titulo: "F11-4 Esqueleto web Vue servido por tc2 panel: pestanas, tema y build embebido"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: "funcionalidad"
estado: "descartada"
motivo: "Troceada por la regla de una hora (plan de 500 min) en TASK-240 (parte a, servidor) y TASK-241 (parte b, app Vue); el plan unificado sigue en planificacion/plan-final.md"
plan_aprobado: false
rama: "feature/task-132-f11-4-esqueleto-web-vue-servido-por-tc2"
asignado_a: null
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-11-18"
actualizado: "2026-12-21"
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T13:39:10Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T13:52:14Z | descartar | automatico | agente | 0.1.0-rc.1 |
