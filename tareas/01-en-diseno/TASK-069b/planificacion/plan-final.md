# Plan — TASK-069b: cinco tareas de Topoplanet con la 2.0 (parte b de TASK-069)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 440 min (0 ficheros de codigo en TaskCodeTwo; 5 tareas reales de Topoplanet con 45+40+60+40 min declarados y una de 10 ficheros (TASK-022); unas 3 paradas de Carlos por tarea mas 3 de arranque; la 069a estimo 160 y tardo 358). Pasa de 60 min: ver `## Troceo`.

**Hallazgo que fija la forma: con el codigo de hoy, `tc2 finish` no puede cerrar ninguna tarea en un Topoplanet sin revision IA** (leido en el codigo, no ejecutado):
- `Terminar::aplicar` (`ciclo/operacion.rs:328-343`) rechaza con `regla-4d-sin-informe` sin un `TASK-NNN/revision/revision-ia-<sha12>.json` en la rama de estado (`revision/guardar.rs:88-123`); solo lo guarda `review` al leer el check `revision-ia` del PR (`revision/mod.rs:395-404`), y sin `plataforma.revisor_id` sale `revision-ia=sin-revisor` (`:174-179`).
- `auto` se para con `rechazada motivo=sin-revisor` (`auto/mod.rs:402`).
- `finish` pide antes el modelo de puertas de `develop` (`terminar/mod.rs:274-288`, `plataforma/puertas.rs:301-323`): sin `revisor_id`, `puertas-sin-origen`, antes de mirar si la persona ya mergeo (`sin_pr`, `:187-196`).
- La config de Topoplanet no tiene `plataforma` ni `modo_flujo` (suelo `Manual`, `config/mod.rs:350`); no hay `.taskcode/personas.yml`.
- El CI de Topoplanet publica `completa` y `pesada`, no `verificacion` ni `carril`; `revision-ia.yml` usa `environment: revisor`, que un repo privado gratuito no tiene.

Con esto el ciclo llega hasta `review` y se queda ahi: los criterios 1 (`finish`) y 2 (fecha de cierre en el panel, comprobacion de TASK-1176) dependen de D1.

**Forma** (sin codigo en TaskCodeTwo; `tc2` recompilado desde `develop`):
1. Arranque: Carlos, con `TC2_TOKEN_PERSONA`, `tc2 init` en Topoplanet (personas.yml, `.gitignore`, `exclude`); el agente sube en un PR de arranque `personas.yml`, la clave `plataforma` (`proveedor: github`, `api`, `revisor_id` si D1 lo pide) y `modo_flujo: automatico` (D3); Carlos lo mergea y lanza `tc2 identidad`; Carlos instala la App del agente (D2); camino de revision segun D1.
2. Por tarea (022, 043, 044, 045, 046): `tc2 auto --json TASK-0NN` y el subagente que diga `delegar=` (skill `auto` del repo, mismo commit que el binario); antes de `review`, `tc2 autorrevision` y `tc2 pausa --sesion`/`reanudar` (coste); Carlos `tc2 approve` y merge con merge commit; el agente `tc2 resultado` y `tc2 finish`.
3. Tras TASK-022: panel de Topoplanet (lectura) con la tarea terminada y su fecha; se pega el commit `Operacion: finish|TASK-022|...` (comprobacion de TASK-1176).
4. Medida: `tc2 metricas --json --repo <Topoplanet>` tras cada `finish`; tc2 guarda `## Transiciones`, `## Duracion`, informes `revision-ia-*` y el coste de implementacion (`pausa --sesion`); los tokens de diseno y revision se anotan aparte, marcados.

## Troceo

Propuesta (decide Carlos): una parte por tarea, con el arranque en la primera.

### Parte a: arranque y TASK-022

Duracion estimada: 150 min

Arranque (init, PR de arranque, identidad, App, camino D1) y TASK-022, mas el panel y la comprobacion de TASK-1176.

- [ ] Topoplanet con personas, plataforma y modo de flujo listos, y TASK-022 cerrada con `tc2 finish` y su fecha en el panel

### Parte b: TASK-043

Duracion estimada: 70 min

TASK-043 de Topoplanet con la 2.0 (toca la puerta de `comprobar`).

- [ ] TASK-043 cerrada con `tc2 finish`, con sus metricas en el Resultado

### Parte c: TASK-044

Duracion estimada: 50 min

TASK-044 de Topoplanet con la 2.0.

- [ ] TASK-044 cerrada con `tc2 finish`, con sus metricas en el Resultado

### Parte d: TASK-045

Duracion estimada: 110 min

TASK-045 de Topoplanet con la 2.0 (estudio con cifras medidas con Tauri y revisado por la persona; puede pedir su propio troceo).

- [ ] TASK-045 cerrada con `tc2 finish`, con sus metricas en el Resultado

### Parte e: TASK-046

Duracion estimada: 60 min

TASK-046 de Topoplanet con la 2.0.

- [ ] TASK-046 cerrada con `tc2 finish`, con sus metricas en el Resultado

Alternativa: separar el arranque en una parte propia; recomendada si D1 sale por la opcion A.

## Reutilizacion (Regla 4D)

- Ordenes de `tc2` tal cual (`init`, `identidad`, `auto`, `plan`, `approve`, `start`, `autorrevision`, `pausa`/`reanudar`, `review`, `resultado`, `finish`, `metricas`, `doctor`), el panel de Topoplanet con su lector del trailer (TASK-1176) y la skill `auto` del repositorio.
- La medida sale de `tc2 metricas`; solo se anade lo que tc2 no registra.
- Descartado: copiar `revision-ia.yml` sin `environment` en Topoplanet (segunda version del revisor, Duplicacion) y publicar el check a mano con `gh api` (opcion B de D1).

## Lo que el rol no cubrio

- No se ejecuto nada: confirmar antes con `tc2 doctor`, `tc2 init --simular` y `tc2 auto --json TASK-022`.
- Si las 5 tareas son representativas y si TASK-045 vale sin medidas reales de Tauri en esta maquina (dominio).
- Si «ve sus fechas de cierre» exige tambien el coste (el panel lo pone a 0, hallazgo B).
- Sin roles de riesgos ni de pruebas.

## Riesgos aceptados y que los contiene

- El cierre no es posible sin D1: no se lanza ningun `start` hasta resolverlo.
- Panel con coste 0 (B): el coste sale de `tc2 metricas`; se anota para la parada.
- Worktree `tareas/` pisado (A): el principal se queda en `develop`; `git -C tareas status` limpio antes y despues de cada tarea.
- `tc2` 0.1.0-rc.1 local sin commit en `tc2 version`: recompilar desde `develop` y anotar el SHA y el `sha256`.
- Coste incompleto: tc2 solo registra implementacion; diseno y revision aparte.
- Plugin `taskcodetwo` sin instalar: la skill se lee del repositorio (D5).
- TASK-045 puede pasarse de su estimacion: tope de rondas y troceo en Topoplanet si `plan` lo pide.

## Plan de pruebas

Piloto sin codigo en TaskCodeTwo: comprobaciones con evidencia y su mutacion.
- C1: `## Transiciones` de cada TASK-0NN en `origin/taskcodetwo/tareas` con `plan`, `approve` (`decidido_por: persona`), `start`, `review` y `finish`, version `0.1.0-rc.1` (mutacion: sin merge de Carlos falta `finish`); un commit `Operacion: finish|TASK-0NN` por tarea y su PR mergeado con merge commit (mutacion: cerrar a mano deja sin trailer).
- C2: el panel lista TASK-022 terminada con la fecha del trailer (mutacion probada en TASK-1176: sin la rama de estado, sin fecha); la fila de `tc2 metricas --json` de cada tarea con minutos, rondas y hallazgos (mutacion: sin informe `revision-ia-*`, rondas vacias).

## Lo que necesita decision de una persona

- D1 (bloquea): como se revisa y se cierra sin revision IA en CI. (A) recomendada: antes, una tarea de codigo en TaskCodeTwo «revision local y cierre sin puertas» (`review` guarda un informe local validado por `GuardarRevision`; `finish` no pide `revisor_id` si la persona ya mergeo; absorbe TASK-206; es el modo sin rulesets de F1-10). (B) emular el CI a mano (App del revisor, `revisor_id`, revisoras en local y check publicado con `gh api`). (C) repo publico durante el piloto (ya descartado por Carlos).
- D2: App `tc2-agente-charliebk` instalada en topoplanet (recomendado) o `TC2_TOKEN_AGENTE`.
- D3: `modo_flujo: automatico` en Topoplanet (`approve` y merge siguen siendo de Carlos).
- D4: troceo.
- D5: skill del repositorio sin instalar el plugin.
- D6: recompilar `tc2` desde `develop`.

## Decidido por la persona

- P6 (Carlos, 2026-12-16): las 10 tareas son TASK-022, 043, 044, 045, 046, 047, 048, 050, 052 y 053; la 069b hace 022, 043, 044, 045 y 046, en ese orden; la 069c las otras cinco.
- Pasa de la 069a: pegar el primer commit real de `tc2 finish` en Topoplanet (comprobacion de TASK-1176).
- Topoplanet sigue privado y sin puertas (D2a de F1-5): sin rulesets, sin entorno `revisor`, sin revision IA en CI; sin gasto.
- Parada (Carlos, 2026-12-16): piloto reducido a cinco tareas; la 069c se cancela y sus metricas y lista de comprobacion pasan a esta parte. Las cinco: el arreglo del coste a 0 del panel de Topoplanet (hallazgo B, alta con `tc2`) y TASK-022, 043, 044 y 045 (046 sale). D1 resuelto: antes va TASK-209 (revision local y cierre sin puertas, absorbe TASK-206). El plan se rehace tras cerrar TASK-209.

## Cambios pedidos por la persona

Carlos, 2026-12-17: la 069b pasa a ser la sustitucion de TaskCode actual por TaskCodeTwo en Topoplanet sin perder ningun dato: ensayo completo en un clon (actualizar con el informe sin perdida de la TASK-212, recuperar lo que la 069a descarto, desinstalar la 0.16 con la TASK-093 y las cinco tareas con tc2 auto) y despues el repo real con su visto bueno. Depende de TASK-093.
