---
id: TASK-172b
titulo: "coste al parar (parte b de TASK-172)"
tipo: feature
sprint: 3
etiquetas: []
complejidad: media
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-172-f3-14-parar-una-tarea-guardando-todos-su
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-01
dependencias: [TASK-172a]
---
## Objetivo

Parte b del troceo de TASK-172 (F3-14 Parar una tarea guardando todos sus datos), partes TASK-172a, TASK-172b en la rama feature/task-172-f3-14-parar-una-tarea-guardando-todos-su.

Objetivo: operacion `RegistrarCoste` en la transaccion, con su fuente, y `pausa` la compone.

## Criterios de aceptacion
- [ ] Parar registra el coste acumulado en `## Coste` y `reanudar` lo muestra (test)
- [ ] Repetir la pausa o volver a ejecutar la pendiente no duplica el coste (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T18:29:16Z | plan | automatico | persona | 0.20.0 |
