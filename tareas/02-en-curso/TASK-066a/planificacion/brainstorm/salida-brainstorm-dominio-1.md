# Brainstorm — TASK-066, rol dominio (ronda 1)

- Rol: `brainstorm-dominio`
- Agente: ae1fd07872df98fc7

## Reglas e invariantes que el enfoque debe respetar
- Las tres «personas» son tres usuarios distintos de la plataforma (login e id), no tres textos ni tres carpetas, y el agente nunca cuenta como una de ellas («el agente figura como agente»). Fuente: RR-12 y F2-13 en `docs/plan/AMPLIACION-2026-11-14.md` §5 ter.
- Una tarea la lleva una sola persona. La lleva su dueño o la lleva su agente. A otra persona solo se le quita con `liberar` o `reasignar`, y eso exige al menos `dias_sin_actividad` días sin actividad (7 por defecto) y que lo lance una persona desde un terminal, nunca un agente (`requiere-persona`). Fuente: cabecera de `crates/tc2/src/ciclo/liberar.rs` (D3 de TASK-081).
- Una tarea abandonada vuelve a «lista para empezar» y conserva su trabajo y su rama. `liberar` deja `en-curso` como `planificada`, mantiene `rama` y `plan_aprobado` y rechaza `en-revision`, que se reasigna. Fuente: F3-10 y `liberar.rs` (D6a).
- El solape y el título duplicado son avisos y nunca bloquean. Dos altas con el mismo título crean las dos tareas, con IDs y ramas distintos. `start` nunca cambia su resultado por un solape. Fuente: F2-4b, F3-11 y `crates/tc2/src/solape.rs` (F1-17 D4a).
- «Todos ven lo mismo» quiere decir lo mismo después de sincronizar, y cada uno ve la hora de su última sincronización. Un estado antiguo es válido si lo dice. Fuente: F3-5b.
- «Merge solo con puertas» es el carril con checks en verde más la aprobación de una persona. La persona que aprueba no puede ser el agente de esa misma tarea. Fuente: F7-1 en `docs/plan/PLAN-TASKCODE-2.md` y RR-15. Lo de «no el agente de la misma tarea» es lectura del rol, sin fuente explícita.

## Vocabulario
- persona — usuario autenticado de GitHub o GitLab que figura en `.taskcode/personas.yml`. En los tests se llaman `ana` y `beto`; hace falta una tercera.
- tomar una tarea — `start` atómico. «Tomar» es el término del plan; no «claim» ni «lock».
- tarea abandonada — tomada y sin actividad durante N días. Actividad es la última transición o el último commit en `origin/<rama>`, y la pausa no exime (`actividad_conocida`).
- liberar / reasignar — dos órdenes distintas: liberar la deja sin dueño; reasignar cambia solo `asignado_a`.
- tablero — `board`, `status` y `roadmap`. El criterio dice «tablero» y RR-12 dice «roadmap y status»: tienen que ser las tres vistas, no una.

## Casos reales que un enfoque tecnico trataria mal
- Dos personas hacen `start` sobre la misma tarea. Hoy gana una, y la otra recibe un rechazo que dice el login de quien la lleva. Si la prueba solo comprueba que «una falla», da por buena una falla por red o por bloqueo.
- Una tarea se abandona y se reasigna. Hoy hace falta que pasen los días configurados. Si la prueba lo fuerza con una puerta trasera (editar el frontmatter o lanzarlo como agente), no prueba lo que vive una persona real. Hay que bajar `dias_sin_actividad` o fechar la actividad en el pasado.
- La persona que tenía la tarea vuelve con commits locales sin subir. La rama se conserva, pero ya no puede hacer `review` (le sale `ajena`). La prueba debe mostrar qué le pasa a esa persona, no solo al nuevo dueño.
- Dos tareas tocan ficheros distintos del mismo módulo (misma carpeta padre). Hoy eso es solape y da aviso con nombres y tareas. Si la prueba solo comprueba el mismo fichero, deja sin cubrir el caso que pide F3-11.

## Lo ya existente
Las tareas de la 0.16 llevan un `asignado_a` de texto libre; la propia TASK-066 tiene un email y no un login. `liberar.rs` ya trata ese caso aparte («heredado», sin esperar los días y siempre decidido por una persona); la prueba debería incluir al menos una tarea de este tipo.

## Desacuerdos previstos
- Con los criterios y con testing: hoy solo hay una persona real (Carlos) y dos identidades de agente (App 5832411 y la cuenta de servicio de GitLab), y no se paga nada extra. Tres personas en una plataforma real no existen. Si se simulan con un remoto bare y `personas.yml`, la prueba no ejercita la identidad real (F2-13) ni las puertas reales (F7-1). Posición: decirlo en el `## Resultado` como límite, no hacerlo pasar por cumplido. Carlos decide si crea dos cuentas de prueba.
- Con el título: título y rama dicen «dos», objetivo y plan dicen «tres». Posición: el objetivo manda; anotar la divergencia y no reducir la prueba a dos.
- Con los criterios: el objetivo no menciona «estado siempre fresco con hora de sincronización» (F3-5b), aunque el contexto de Carlos sí. Posición: entra en «todos ven lo mismo» y se prueba.

## Suposiciones no verificadas
- Que «a la vez» signifique carrera real (órdenes concurrentes) y no tres personas en secuencia. Preguntar a Carlos.
- Que quien aprueba el merge tenga que ser distinto del dueño de la tarea. Mirar el ADR F1-5 en `docs/adr/`.
- Que el agente de cada persona deba aparecer como cuarto actor. Mirar el ADR F1-6 (identidades).
- Que el aviso a quien tenía la tarea (F3-10) sea visible para esa persona y no solo una fila en `## Transiciones`. Mirar el plan de TASK-081.
