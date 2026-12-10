---
id: TASK-178
titulo: "candidatos 4D en el prompt del revisor IA de CI"
tipo: feature
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-178-candidatos-4d-en-el-prompt-del-revisor-i
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

Apartado de TASK-170: el revisor IA en CI no recibe los candidatos de tc2 hallazgos candidatos.

## Criterios de aceptacion
- [ ] el prompt del revisor IA de CI incluye la seccion Candidatos 4D de la rama
- [ ] sin candidatos o con fallo de git el prompt se genera igual

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T03:16:05Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T03:17:18Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T03:17:20Z | start | automatico | persona | 0.22.0 |
