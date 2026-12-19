---
id: TASK-217b
titulo: "tc2 no actua en un proyecto sin migrar (parte b de TASK-217)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-18
actualizado: 2026-12-19
dependencias: [TASK-217a]
---
## Objetivo

Parte b del troceo de TASK-217 (Convivencia de tc2 y TaskCode 0.23 en la misma maquina), partes TASK-217a, TASK-217b en la rama feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la.

Entrega: la status line de tc2 queda vacia fuera del formato 2 y un test fija que el plugin de tc2 no declara hooks, de modo que en un proyecto sin migrar solo actua la 0.23.

## Criterios de aceptacion
- [ ] `tc2 estado --stdin` imprime una linea vacia y sale con 0 en un repo cuya config no es de formato 2 o no existe; en uno de formato 2 sigue imprimiendo `tc2 · sin tarea en curso` (test)
- [ ] El plugin de tc2 no declara hooks: no existe `plugin/hooks/` y `plugin.json` no tiene la clave `hooks` (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T00:38:16Z | plan | automatico | persona | 0.22.0 |
| 2026-12-19T00:38:33Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-19T00:38:34Z | start | automatico | persona | 0.22.0 |
