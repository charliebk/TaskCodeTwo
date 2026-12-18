---
id: TASK-212d
titulo: "recuperación (120 min) (parte d de TASK-212)"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: alta
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-212-actualizar-conserva-todo-y-demuestra-que
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-17
actualizado: 2026-12-18
dependencias: [TASK-212c]
---
## Objetivo

Parte d del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

`RecuperarLegado` por `transaccion`, con fusión, relectura, cerrojo y aborto si la ref cambió, más el ensayo en la copia de Topoplanet. Tests: los de C3.

## Criterios de aceptacion
- [ ] En un proyecto ya migrado, `tc2 actualizar --desde <sha> --plan <hash>` anade bajo `legado:` solo las claves que faltan (fusion sobre el bloque leido, relectura antes del commit, un commit en `taskcodetwo/tareas` sin `--force`, aborto si la ref cambio) sin tocar el cuerpo posterior; repetirlo da 0 claves nuevas, con test de git real
- [ ] Con una base equivocada (sin tareas 0.16) se para con motivo y no escribe, con test; en una copia de Topoplanet en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-212d` desde `80a9f67^1` da 1200 tareas y 2400 claves anadidas, anotado en el Resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T11:50:32Z | plan | automatico | persona | 0.22.0 |
