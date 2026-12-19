---
formato: 2
id: "TASK-213"
titulo: "Estudio y prototipo del dashboard del panel con datos reales"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-213-estudio-y-prototipo-del-dashboard-del-pa"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-17"
actualizado: "2026-12-17"
dependencias: ["TASK-129"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Antes de construir el panel en Vue, estudiar como mostrar los datos del proyecto para un dashboard profesional (decision de Carlos 2026-12-17: estadistica, visualizacion y avance del proyecto son lo mas importante; prototipo visual antes de escribir Vue). Propuestas de indicadores y graficas: avance por hito, burn-up y burn-down, ritmo de 7 y 28 dias, flujo acumulado, lead time y cycle time, coste por fase y por modelo, prevision de fin con intervalo y carga por persona, sobre los datos reales de Topoplanet y de TaskCodeTwo. Carlos elige y su eleccion reescribe los criterios de las TASK-133 y TASK-134.

## Criterios de aceptacion
- [ ] Documento en docs/ con cada vista propuesta: que pregunta responde, de que datos sale (contrato de la TASK-129) y por que esa grafica
- [ ] Prototipo navegable con datos reales de Topoplanet y TaskCodeTwo, publicado como artifact privado para que Carlos lo revise
- [ ] Eleccion de Carlos anotada y criterios de TASK-133 y TASK-134 reescritos con ella
