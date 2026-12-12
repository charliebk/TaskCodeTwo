---
id: TASK-066c
titulo: "recorrido, fases de solape, abandono/reasignacion y merge (parte c de TASK-066)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-12
actualizado: 2026-12-12
dependencias: [TASK-066b]
---
## Objetivo

Parte c del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

Extiende `equipo.rs` con solape, abandono reasignado y `finish` con puertas sobre el doble de plataforma.

## Criterios de aceptacion
- [ ] Solape: `start` de beto avisa con `ana`, la tarea y el fichero, tanto con el mismo fichero como con otro de la misma carpeta
- [ ] Abandono: tras `liberar`/`reasignar` a carla (sin puertas traseras: `dias_sin_actividad` bajo o actividad fechada atras), carla sigue en la misma rama con los commits de ana y ana recibe `ajena` en `review`; incluye una tarea con `asignado_a` heredado
- [ ] Merge: `tc2::terminar` de T2 con check rojo en `comun::plataforma::Doble` devuelve `rechazada` y `Apuntes` no registra merge, con T1 ya mergeada

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T22:41:12Z | plan | automatico | persona | 0.22.0 |
