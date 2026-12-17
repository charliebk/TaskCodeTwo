# Plan final de cierre del proyecto

Fecha: 2026-12-17. Decidido por Carlos como plan para terminar TaskCode 2:
se sigue en este orden, en modo automatico, con el ciclo de `taskctl` de
cada tarea. Al cerrar cada tarea se marca aqui con su commit de cierre.

Las dependencias se comprobaron contra `tareas/` el 2026-12-17: todas las que
no estan en esta lista estan terminadas.

## A. Hasta la 2.0.0

| # | Tarea | Que es | Depende de | Necesita a Carlos | Estado |
|---|---|---|---|---|---|
| 1 | TASK-209c | `finish` con la rama ya mergeada | 209b | No | terminada (12e38bd7) |
| 2 | TASK-209d | TASK-206 en Ci: puerto `Plataforma` ampliado en GitHub y GitLab | 209c | Si el diseno trae decisiones | terminada (9f67ca29) |
| 3 | TASK-209e | Guias del modo sin puertas | 209d | No | terminada (d54c5b8f) |
| 4 | TASK-208 | El lote se repite sin fin si una correccion no deja commit | - | No | pendiente |
| 5 | TASK-203 | Revisoras duplicadas con los dos plugins instalados | - | No | pendiente |
| 6 | TASK-069b | Piloto: cinco tareas de Topoplanet con la 2.0 | 209e | Si: approve manual y su repo real | pendiente |
| 7 | TASK-065 | Actualizaciones entre versiones de la 2.x | - | No | pendiente |
| 8 | TASK-093 | Desinstalacion limpia de TaskCode 0.16 | - | No | pendiente |
| 9 | TASK-205 | Carril sin `pull_request_target` | - | Posible (GitHub) | pendiente |
| 10 | TASK-180b | El check `carril` impone las puertas del carril | - | No | pendiente |
| 11 | TASK-040 | Punto de relevo | 069b | No | pendiente |
| 12 | TASK-092 | Piloto final: TaskCodeTwo con la 2.0 completa | 040, 069b | Probable | pendiente |
| 13 | (tag.rs) | Candidata, sin alta todavia | - | Decidir si se crea | sin decidir |
| 14 | TASK-072 | Publicar 2.0.0 | 069b, 092, 093 | Si: push, tag y release | pendiente |

En un hueco antes de la TASK-072: TASK-210 (doctor sin avisos falsos tras
migrar y aviso del worktree de estado).

## B. Despues de la 2.0.0

| # | Tarea | Que es | Estado |
|---|---|---|---|
| 15 | TASK-194 | `primera-tarea.sh`: MENORES de la revision de TASK-071a | pendiente |
| 16 | TASK-197 | Valor por defecto de `confianza_incluye` (IMP-2 de TASK-190) | pendiente |
| 17 | TASK-198 | Resto de mensajes de `tc2` para la persona | pendiente |
| 18 | TASK-129 | F11-1 ADR del panel web | pendiente |
| 19 | TASK-130 | F11-2 Datos del panel | pendiente |
| 20 | TASK-132 | F11-4 Esqueleto web Vue servido por `tc2 panel` | pendiente |
| 21 | TASK-131 | F11-3 Coste por tarea | pendiente |
| 22 | TASK-133 | F11-5 Pestana Dashboard | pendiente |
| 23 | TASK-134 | F11-6 Pestana Planificacion | pendiente |
| 24 | TASK-135 | F11-7 Proyeccion de fechas por persona | pendiente |
| 25 | TASK-136 | F11-8 E2E del panel y paridad con Topoplanet | pendiente |

## Por que este orden

- La TASK-209 entera va primero: bloquea el piloto con Topoplanet (TASK-069b),
  que es el que valida la 2.0 de verdad.
- TASK-208 y TASK-203 van antes del piloto: son fallos que el piloto
  encontraria y harian perder rondas.
- TASK-040 y TASK-092 dependen del piloto; TASK-072 cierra porque depende de
  casi todo.
- El panel (H11) no bloquea la 2.0.0 y va despues.

## Reglas para seguirlo

- Modo automatico: se elige la opcion recomendada salvo decisiones de Carlos
  (plan de mas de 60 min y troceo, tope de rondas, acciones en su repo real o
  en GitHub, approve manual de Topoplanet, gasto).
- Ciclo corto: los MENORES se aceptan salvo los triviales.
- Una parte de una tarea troceada no se vuelve a trocear (`taskctl`).
