---
formato: 2
id: "TASK-218"
titulo: "Ocultar la migracion desde TaskCode de la referencia y las guias"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-218-ocultar-la-migracion-desde-taskcode-de-l"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M04", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-19T22:25:47Z"
  nivel: "repo"
  n: 238
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-18"
actualizado: "2026-12-19"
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

## Autorrevision

- 4D — 6d049712: helper buscado, usos buscados, criterios citados, 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T22:21:55Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T22:25:40Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T22:25:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T23:14:58Z | review | automatico | agente | 0.1.0-rc.1 |
