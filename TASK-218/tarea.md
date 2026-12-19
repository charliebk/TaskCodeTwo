---
formato: 2
id: "TASK-218"
titulo: "Ocultar la migracion desde TaskCode de la referencia y las guias"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-218-ocultar-la-migracion-desde-taskcode-de-l"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-18"
actualizado: "2026-12-18"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Decision de Carlos (2026-12-18): la migracion desde TaskCode legacy (actualizar desde TaskCode y desinstalar --taskcode) es solo para sus proyectos, no para los usuarios de tc2. Se queda en el binario pero no aparece en la referencia ni en las guias publicas; se borrara cuando todos sus proyectos esten migrados.

## Criterios de aceptacion
- [ ] actualizar desde TaskCode y desinstalar --taskcode no aparecen en docs/referencia*.md ni en las guias publicas, y siguen funcionando igual, con test
- [ ] La referencia generada sigue coincidiendo con la publicada (referencia_publicada_es_la_generada en verde)
