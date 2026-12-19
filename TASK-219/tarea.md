---
formato: 2
id: "TASK-219"
titulo: "Migrar CivilBoots y los demas proyectos de Carlos a tc2"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-219-migrar-civilboots-y-los-demas-proyectos"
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
dependencias: ["TASK-069b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Estrategia de Carlos (2026-12-18): tras la 2.0.0 y tras Topoplanet (TASK-069b), Carlos migra desde este repo, como una tarea mas, el resto de sus proyectos con TaskCode legacy (CivilBoots y los que haya). Cada repo real se toca solo con su visto bueno.

## Criterios de aceptacion
- [ ] Lista de los proyectos de la maquina que usan TaskCode legacy, con su ruta
- [ ] Cada uno migrado con tc2 actualizar --informe en perdidos=0, desinstalar --taskcode --proyecto, las ordenes git rm ejecutadas en un commit y .claude/ sin hooks ni status line de la 0.23, con evidencia y el visto bueno de Carlos
- [ ] Busqueda final sin rastro de TaskCode legacy en cada proyecto (salvo historial y legado/)
