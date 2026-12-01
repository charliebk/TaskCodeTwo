---
id: TASK-172
titulo: "F3-14 Parar una tarea guardando todos sus datos"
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
tokens_diseno: 1193448
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-01
actualizado: 2026-12-01
dependencias: []
---
## Objetivo

Peticion de Carlos (2026-12-01): un comando de TaskCodeTwo para parar una tarea en cualquier fase sin perder nada, para retomarla despues (otro dia, otra maquina u otra persona). Hoy tc2 pausa (TASK-034, F3-7) solo anota una fila de pausa en ## Transiciones: el trabajo sin commitear del worktree, el coste de la sesion, el progreso en vivo y lo que estaba haciendo el agente se pierden o quedan solo en local. El comando (extender tc2 pausa o uno nuevo, a decidir en el diseno, sin duplicar lo de TASK-034) guarda en un solo paso: los cambios del worktree en un commit de trabajo en la rama de la tarea y su push; el coste registrado hasta ese momento (registrar-coste); la fase y el paso en que estaba, con una nota de retomada; la fila de pausa; y deja el progreso en vivo como pausado. Reanudar restaura todo y dice por donde seguir. No pierde datos aunque falle la red (lo pendiente se publica al volver) y nunca toca develop.

## Criterios de aceptacion
- [ ] Con cambios sin commitear en el worktree, parar deja un commit de trabajo en la rama de la tarea publicado en origin y el worktree limpio; reanudar en otra copia recupera esos cambios (test)
- [ ] Parar guarda el coste acumulado, la fase y una nota de retomada en la tarea, y reanudar los muestra y continua en la misma fase (test)
- [ ] Sin red, parar guarda todo en local y lo publica en la siguiente orden con red, sin perder nada (test)
- [ ] Reutiliza la pausa de TASK-034 (Cuerpo::en_pausa, operacion Pausar) sin duplicarla, y la status line muestra la tarea como pausada

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T15:52:31Z | plan | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T15:59:32Z | diseno | agente:a11aa6b636682821e,a17a576cd8de8706b,a3f5be549e3b21854 | 60 | 136819 | 1031449 | 25120 | 47 | 1193448 | - | - |
