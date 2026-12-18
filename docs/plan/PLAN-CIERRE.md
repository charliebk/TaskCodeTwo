# Plan final de cierre del proyecto

Fecha: 2026-12-17. Decidido por Carlos como plan para terminar TaskCode 2:
se sigue en este orden, en modo automatico, con el ciclo de `taskctl` de
cada tarea. Al cerrar cada tarea se marca aqui con su commit de cierre.

Las dependencias se comprobaron contra `tareas/` el 2026-12-17: todas las que
no estan en esta lista estan terminadas.

## A. Hasta la 2.0.0

Reformulado por Carlos el 2026-12-17, tras cerrar el bloque 209: la
sustitucion de TaskCode actual por TaskCodeTwo sin perder ningun dato
(probada con Topoplanet, primero en un clon y despues en el real) y el panel
en Vue entran antes de la 2.0.0.

| # | Tarea | Que es | Depende de | Necesita a Carlos | Estado |
|---|---|---|---|---|---|
| 1 | TASK-209c | `finish` con la rama ya mergeada | 209b | No | terminada (12e38bd7) |
| 2 | TASK-209d | TASK-206 en Ci: puerto `Plataforma` ampliado en GitHub y GitLab | 209c | Si el diseno trae decisiones | terminada (9f67ca29) |
| 3 | TASK-209e | Guias del modo sin puertas | 209d | No | terminada (d54c5b8f) |
| 4 | TASK-208 | El lote se repite sin fin si una correccion no deja commit | - | No | terminada (2db1784b) |
| 5 | TASK-203 | Revisoras duplicadas con los dos plugins instalados | - | No | terminada (7d5eabc7) |
| 6 | TASK-211 | Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0 | - | No | terminada (c6553739) |
| 7 | TASK-212 | `actualizar` conserva todo y demuestra que no pierde datos | 211 | No | terminada: 212a (96bc7d1a), 212b (d4508c8a), 212c (d7ca98d0), 212d (2ca02ab8) |
| 7a | TASK-215 | Ensayo de recuperacion del legado en una copia de Topoplanet (sacado de la 212d) | 212d | No | terminada (859c9865) |
| 7b | TASK-216 | `actualizar --informe` tiene en cuenta las recuperaciones del legado | 212d | No | terminada (e4c7e53c) |
| 8 | TASK-093 | Desinstalacion limpia de TaskCode 0.16, solo tras el informe sin perdida | 212 | No | pendiente |
| 9 | TASK-069b | Sustitucion en Topoplanet: clon y despues real, con cinco tareas | 209e, 093 | Si: approve manual y su repo real | pendiente |
| 10 | TASK-129 | ADR del panel: Vue, datos y puerto libre por proyecto | - | Si el diseno trae decisiones | pendiente |
| 11 | TASK-213 | Estudio y prototipo del dashboard con datos reales | 129 | Si: elige las vistas | pendiente |
| 12 | TASK-130 | Datos del panel | - | No | pendiente |
| 13 | TASK-132 | Esqueleto Vue servido por `tc2 panel`, sin choque de puertos | 129 | No | pendiente |
| 14 | TASK-131 | Coste por tarea | - | No | pendiente |
| 15 | TASK-133 | Pestana Dashboard | 213 | No | pendiente |
| 16 | TASK-134 | Pestana Planificacion | 213 | No | pendiente |
| 17 | TASK-135 | Proyeccion de fechas por persona | - | No | pendiente |
| 18 | TASK-136 | E2E del panel, paridad con Topoplanet y dos proyectos a la vez | 133, 134, 135 | No | pendiente |
| 19 | TASK-065 | Actualizaciones entre versiones de la 2.x | - | No | pendiente |
| 20 | TASK-205 | Carril sin `pull_request_target` | - | Posible (GitHub) | pendiente |
| 21 | TASK-180b | El check `carril` impone las puertas del carril | - | No | pendiente |
| 22 | TASK-040 | Punto de relevo | 069b | No | pendiente |
| 23 | TASK-092 | Piloto final: TaskCodeTwo con la 2.0 completa | 040, 069b | Probable | pendiente |
| 24 | (tag.rs) | Candidata, sin alta todavia | - | Decidir si se crea | sin decidir |
| 25 | TASK-210 | doctor tras migrar, worktree de estado, Atajo en `local` y test de idempotencia | - | No | pendiente |
| 26 | (E2E 209d) | Ejecucion real de los E2E `#[ignore]` de la TASK-209d | - | Si: decide y usa identidades reales | sin decidir |
| 27 | TASK-072 | Publicar 2.0.0 | 069b, 092, 093 | Si: push, tag y release | pendiente |

## B. Despues de la 2.0.0

| # | Tarea | Que es | Estado |
|---|---|---|---|
| 28 | TASK-194 | `primera-tarea.sh`: MENORES de la revision de TASK-071a | pendiente |
| 29 | TASK-197 | Valor por defecto de `confianza_incluye` (IMP-2 de TASK-190) | pendiente |
| 30 | TASK-198 | Resto de mensajes de `tc2` para la persona | pendiente |
| 31 | TASK-214 | GitLab: `finish` lee el status `revision-ia` tras un merge a mano | pendiente |

## Por que este orden

- La TASK-209 entera fue primero: bloqueaba el piloto con Topoplanet.
- TASK-208 y TASK-203 van antes del piloto: son fallos que el piloto
  encontraria y harian perder rondas.
- La sustitucion sin perdida (211, 212, 093) va antes de la 069b, que la
  prueba en Topoplanet: primero en un clon y despues en el repo real.
- El panel entra antes de la 2.0.0 (decision de Carlos 2026-12-17). La 213
  estudia y prototipa el dashboard con datos reales antes de escribir Vue;
  la eleccion de Carlos reescribe la 133 y la 134. Sin puerto fijo: cada
  proyecto toma uno libre.
- TASK-040 y TASK-092 dependen del piloto; TASK-072 cierra porque depende de
  casi todo.

## Reglas para seguirlo

- Modo automatico: se elige la opcion recomendada salvo decisiones de Carlos
  (plan de mas de 60 min y troceo, tope de rondas, acciones en su repo real o
  en GitHub, approve manual de Topoplanet, gasto).
- Ciclo corto: los MENORES se aceptan salvo los triviales.
- Una parte de una tarea troceada no se vuelve a trocear (`taskctl`).
