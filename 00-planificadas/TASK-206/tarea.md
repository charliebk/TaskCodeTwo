---
id: TASK-206
titulo: "finish sin salida tras mergear el PR a mano"
tipo: fix
sprint: 0
etiquetas: [cli, github]
complejidad: media
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: fix/task-206-finish-sin-salida-tras-mergear-el-pr-a-m
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-15
dependencias: []
---
## Objetivo

Ensayo de TASK-195b: con el PR de la tarea mergeado a mano en GitHub (TASK-909, PR 38 del E2E) antes de que review guardara el informe de revision-ia, tc2 finish da regla-4d-sin-informe con arreglo 'tc2 review', y review da sin-commits (GitHub: Validation Failed). No hay salida: la tarea queda sin cerrar para siempre.

## Criterios de aceptacion
- [ ] con el PR ya mergeado, tc2 review lee el check revision-ia del PR mergeado y guarda el informe, o finish lo lee el mismo, y la tarea llega a terminada; test con el doble de la plataforma
- [ ] el mensaje de finish y review en ese estado dice lo que paso (PR mergeado fuera de tc2) en vez de mandar a un bucle
- [ ] docs/guia.md y docs/guia.en.md dejan de decir que un merge a mano deja la tarea sin cerrar (frase de TASK-195b, MEN-3 de su revision), con el test de referencia.rs ajustado
