# Brainstorm — TASK-091, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a472cc6ba0a03475d (sonnet)

## Riesgos, de mayor a menor dano

- **Integración en rojo por una puerta vacía.** En el ensayo de la 071b, `finish` se paró con `regla-4d-sin-informe`: el repo E2E no tiene el workflow de revisión IA (N4), así que allí no existe la puerta de revisión.
  - Consecuencia: si alguien salta la puerta para que el lote avance, el PR de la mañana presenta como verdes tareas sin revisar.
  - Mitigación: el informe declara, por tarea, qué puertas se ejecutaron y cuáles no existían. Una puerta ausente aparta la tarea; nunca cuenta como verde por omisión.
- **Nadie revisa en el E2E.** Sin API de pago, la revisión solo puede hacerla el agente de suscripción que llama. El lote depende de que esa sesión siga viva toda la noche, y puede cortarse por el límite de uso, un cierre de sesión o una compactación.
  - Consecuencia: el lote se para a mitad y no hay informe de cierre.
  - Mitigación: cada paso queda en el diario (`lote/diario.rs`) antes y después, y el informe se genera desde el diario aunque el lote esté incompleto.
- **Muerte a mitad de tarea**, entre el merge en `lote/<nombre>` y el evento `integrada`. Puede quedar la rama avanzada sin diario, o el diario con `integrada` sin merge.
  - Consecuencia: `--reanudar` repite o salta una tarea.
  - Mitigación: reanudar reconcilia contra git (el evento `reconciliada` existe) y el orden merge → diario es idempotente.
- **`identidad` y `approve` exigen a la persona en un terminal con `TC2_TOKEN_PERSONA`.**
  - Consecuencia: el lote se para en la primera aprobación, o el token de la persona queda guardado y expuesto durante la noche.
  - Mitigación: el lote no aprueba. Las tareas entran ya aprobadas por la persona, y el lote falla pronto si alguna no lo está.
- **Daño al repo E2E compartido.** Es público y lo usan otros E2E; el lote crea ramas `lote/*`, ramas de tarea, PRs y merges.
  - Consecuencia: otros E2E fallan o dan falsos verdes.
  - Mitigación: espacio de nombres propio, no solapar con otros E2E y restaurar al acabar, también en el camino de fallo.
- **Restaurar el repo público no es limpio.** Los PRs cerrados y las ejecuciones quedan en el historial, y un force-push puede pisar el trabajo de otro E2E.
  - Mitigación: anotar SHA y refs antes, restaurar solo lo creado por el lote y no hacer force-push a ramas ajenas.
- **El presupuesto de tokens no se puede medir con suscripción.** La suscripción se agota por ventana de uso, no por tokens contados, y el CLI no ve el consumo real del agente que llama.
  - Mitigación: el presupuesto fiable es el de tiempo; el de tokens se declara como estimación en el informe.
- **Squash en el PR final.** Pierde la historia por tarea y deja SHA huérfanos.
  - Mitigación: merge `--no-ff`. Si se fuerza squash, el lote espera y no cierra nada.

## Puntos sin retorno

- El merge del PR del lote en `develop` del E2E público: solo se deshace con un revert.
- El push de ramas y la apertura de PRs en el repo público: su rastro no se borra.
- El consumo de la ventana de suscripción.

## Descartado a proposito

- Que dos lotes escriban a la vez en el diario: con un solo lote por repo basta.
- Secretos en el repo E2E: es público y no tiene secretos por diseño.
- Nombres de rama con caracteres raros: el nombre lo fija la prueba.

## Desacuerdos previstos

- **Con dominio y arquitectura:** prometer «10 tareas reales desatendidas, aprobadas y revisadas» no es honesto en este entorno. Lo prometible es un lote determinista sobre tareas ya aprobadas, con las puertas que existen, que aparta las que no pasan y deja un informe veraz.
- **Con quien proponga usar ToolsaWeb u OpenDockTrading como banco:** no. El repo E2E es el único sin riesgo, pero entonces las tareas son sintéticas, y el informe tiene que decirlo.
- **Con testing:** la noche completa no es repetible ni barata. La evidencia de reanudar y apartar debe ser una prueba corta con fallos inyectados; la noche completa, una única ejecución de demostración.

## Suposiciones no verificadas

- Que `--reanudar` reconcilia en los dos sentidos: merge sin evento y evento sin merge.
- Que el repo E2E permite merge sin squash.
- Que el CLI conoce el consumo real de tokens del agente que llama.
- Que ningún otro E2E usa el espacio de ramas del lote ni corre por la noche.
- Que las tareas pueden quedar aprobadas antes de lanzar el lote sin romper el ciclo.
