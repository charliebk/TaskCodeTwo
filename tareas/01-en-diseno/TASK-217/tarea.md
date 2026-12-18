---
id: TASK-217
titulo: "Convivencia de tc2 y TaskCode 0.23 en la misma maquina"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 6983076
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-18
actualizado: 2026-12-18
dependencias: []
---
## Objetivo

Estrategia de Carlos (2026-12-18, patron estrangulador): tc2 y TaskCode legacy 0.23 conviven en la maquina hasta que tc2 demuestre que hace lo mismo o mejor. En un proyecto migrado a tc2 solo actua tc2; en uno sin migrar, solo la 0.23. Va antes de migrar este repo (TASK-040).

## Criterios de aceptacion
- [ ] En un proyecto migrado a tc2, los hooks y la status line del plugin TaskCode 0.23 no escriben, no bloquean ni mueven nada, con test
- [ ] En un proyecto sin migrar, tc2 no actua (ni hooks ni status line) y la 0.23 se comporta igual que antes, con test
- [ ] tc2 doctor en un proyecto migrado avisa si queda algo de la 0.23 activo en el

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T22:34:53Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T22:43:26Z | diseno | agente:a65fd1d73bd7dc14c | 108 | 203254 | 6747548 | 32166 | 67 | 6983076 | - | - |
