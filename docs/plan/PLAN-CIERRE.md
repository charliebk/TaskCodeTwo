# Plan final de cierre del proyecto

Fecha: 2026-12-17, reordenado el 2026-12-18. Decidido por Carlos como plan para terminar TaskCode 2:
se sigue en este orden, en modo automatico, con el ciclo de `taskctl` de
cada tarea. Al cerrar cada tarea se marca aqui con su commit de cierre.

Las dependencias se comprobaron contra `tareas/` el 2026-12-17: todas las que
no estan en esta lista estan terminadas.

## A. Hasta la 2.0.0

Reformulado por Carlos el 2026-12-17 (sustitucion sin perdida y panel en Vue
antes de la 2.0.0) y de nuevo el 2026-12-18 con el patron estrangulador: tc2
y TaskCode legacy (va por la 0.23) conviven en la maquina hasta que tc2
demuestre que hace lo mismo o mejor. Este repo es el primero que se migra; el
panel y los arreglos que queden se hacen ya con tc2 (se construye a si
mismo). Topoplanet y los demas proyectos van despues de la 2.0.0, y TaskCode
se quita de la maquina al final.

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
| 8 | TASK-093a | `tc2 desinstalar --taskcode --proyecto --desde`, solo tras el informe sin perdida | 212 | No | terminada (660deeac) |
| 9 | TASK-217 | Convivencia de tc2 y TaskCode 0.23 en la misma maquina | - | No | terminada: 217a (a6aa65b0), 217b (a72b626e) |
| 10 | TASK-040 | Punto de relevo: migrar ESTE repo a tc2 (git rm, `.claude/`, `enabledPlugins` false y sin rastro) | 217b | Si: mergea el PR de la migracion | troceada: 040a terminada (e42c3dc4); migracion real entre las dos (espera a Carlos: push y merge del PR); 040b (limpieza, con tc2) pendiente |
| 11 | TASK-129 | ADR del panel: Vue, datos y puerto libre por proyecto | - | Si el diseno trae decisiones | pendiente |
| 12 | TASK-213 | Estudio y prototipo del dashboard con datos reales | 129 | Si: elige las vistas | pendiente |
| 13 | TASK-130 | Datos del panel | - | No | pendiente |
| 14 | TASK-132 | Esqueleto Vue servido por `tc2 panel`, sin choque de puertos | 129 | No | pendiente |
| 15 | TASK-131 | Coste por tarea | - | No | pendiente |
| 16 | TASK-133 | Pestana Dashboard | 213 | No | pendiente |
| 17 | TASK-134 | Pestana Planificacion | 213 | No | pendiente |
| 18 | TASK-135 | Proyeccion de fechas por persona | - | No | pendiente |
| 19 | TASK-136 | E2E del panel, paridad con Topoplanet y dos proyectos a la vez | 133, 134, 135 | No | pendiente |
| 20 | TASK-065 | Actualizaciones entre versiones de la 2.x | - | No | pendiente |
| 21 | TASK-205 | Carril sin `pull_request_target` | - | Posible (GitHub) | pendiente |
| 22 | TASK-180b | El check `carril` impone las puertas del carril | - | No | pendiente |
| 23 | TASK-218 | Ocultar la migracion desde TaskCode de la referencia y las guias | - | No | pendiente |
| 24 | TASK-210 | doctor tras migrar, worktree de estado, Atajo en `local` y test de idempotencia | - | No | pendiente |
| 25 | (tag.rs) | Candidata, sin alta todavia | - | Decidir si se crea | sin decidir |
| 26 | (E2E 209d) | Ejecucion real de los E2E `#[ignore]` de la TASK-209d | - | Si: decide y usa identidades reales | sin decidir |
| 27 | TASK-092 | Hito de pruebas en este repo: todas las funcionalidades de tc2 | 040b, 136 | Probable | pendiente |
| 28 | TASK-072 | Publicar 2.0.0 | 092, 218 | Si: push, tag y release | pendiente |

## B. Despues de la 2.0.0

| # | Tarea | Que es | Estado |
|---|---|---|---|
| 29 | TASK-069b | Sustitucion en Topoplanet: clon y despues real, con cinco tareas (approve manual y repo real de Carlos) | pendiente |
| 30 | TASK-219 | Migrar CivilBoots y los demas proyectos de Carlos a tc2 (cada repo real, con su visto bueno) | pendiente |
| 31 | TASK-093b | Quitar TaskCode de la maquina, con guarda mientras quede un proyecto sin migrar (ejecucion real: decide Carlos) | pendiente |
| 32 | TASK-220 | Quitar de tc2 la migracion desde TaskCode | pendiente |
| 33 | TASK-194 | `primera-tarea.sh`: MENORES de la revision de TASK-071a | pendiente |
| 34 | TASK-197 | Valor por defecto de `confianza_incluye` (IMP-2 de TASK-190) | pendiente |
| 35 | TASK-198 | Resto de mensajes de `tc2` para la persona | pendiente |
| 36 | TASK-214 | GitLab: `finish` lee el status `revision-ia` tras un merge a mano | pendiente |

## Por que este orden

- La TASK-209 entera fue primero: bloqueaba el piloto con Topoplanet.
- TASK-208 y TASK-203 van antes del piloto: son fallos que el piloto
  encontraria y harian perder rondas.
- La sustitucion sin perdida (211, 212, 093a) va antes de cualquier
  migracion real.
- Patron estrangulador (Carlos, 2026-12-18): primero la convivencia (217),
  despues este repo pasa a tc2 (040) y desde ahi todo se hace con tc2. El
  panel entra antes de la 2.0.0; la 213 estudia y prototipa el dashboard con
  datos reales antes de escribir Vue, y la eleccion de Carlos reescribe la
  133 y la 134. Sin puerto fijo: cada proyecto toma uno libre.
- El hito de pruebas (092) va tras el panel y antes de la 2.0.0: tc2 se ha
  construido a si mismo y esta probado lo suficiente.
- La migracion desde TaskCode es solo para Carlos: se oculta de la referencia
  (218) antes de publicar y se borra de tc2 (220) cuando ya no hay nada que
  migrar. Quitar cualquier indicio de TaskCode en un proyecto lo hace la
  tarea que lo migra (ordenes `git rm` y `.claude/`), no tc2.
- Topoplanet (069b) y los demas proyectos (219) van tras la 2.0.0. Quitar
  TaskCode de la maquina (093b) va al final, porque este repo y CivilBoots lo
  usaban.

## Reglas para seguirlo

- Modo automatico: se elige la opcion recomendada salvo decisiones de Carlos
  (plan de mas de 60 min y troceo, tope de rondas, acciones en su repo real o
  en GitHub, approve manual de Topoplanet, gasto).
- Ciclo corto: los MENORES se aceptan salvo los triviales.
- Una parte de una tarea troceada no se vuelve a trocear (`taskctl`).
