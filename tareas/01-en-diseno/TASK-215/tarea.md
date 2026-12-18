---
id: TASK-215
titulo: "Ensayo de recuperacion del legado en una copia de Topoplanet"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: media
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-215-ensayo-de-recuperacion-del-legado-en-una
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
actualizado: 2026-12-18
dependencias: [TASK-212d]
---
## Objetivo

Sacado de TASK-212d por decision de Carlos (2026-12-18): ensayar tc2 actualizar --desde <sha> --simular y --plan sobre una copia de Topoplanet desde 80a9f67^1, con origin apuntando a un bare local copiado (nunca al remoto real), y dejar las cifras en el Resultado.

## Criterios de aceptacion
- [ ] En una copia de Topoplanet en C:\Users\nullcad2025\AppData\Local\pruebas-claude\taskcodetwo\<carpeta de la tarea>, con origin a un bare local copiado (git remote -v anotado en el Resultado) y tras confirmar que 80a9f67^1 es la base de la migracion, tc2 actualizar --desde 80a9f67^1 da 1200 tareas y 2400 claves anadidas, y repetirlo da 0, anotado en el Resultado
- [ ] El diff de git por tarea entre la punta anterior y el commit de recuperacion solo cambia lineas bajo legado: en las 1200 tareas, con el comando y su salida en el Resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T14:45:01Z | plan | automatico | persona | 0.22.0 |
