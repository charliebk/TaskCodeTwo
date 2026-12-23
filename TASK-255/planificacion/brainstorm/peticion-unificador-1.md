# Peticion al unificador — TASK-255 (ronda 1)

- Tarea: TASK-255 — carril con workflow\_run sin pull\_request\_target y E2E sin la politica 33943 \(parte b de TASK-205\)
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-255 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-255/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-255/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-254) (+1)

Los dos niveles NO coinciden. Por complejidad se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

Numero final con el carril `fix`: 2 roles (el carril y `politica_carriles` solo suben el numero).

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- `## Reutilizacion (Regla 4D)`: lo que ya existe y se reutiliza (fichero:linea y sus usos) y, si algo se crea nuevo, por que no sirve lo que hay. Busca todos los usos antes de proponer algo nuevo y no copies con pequenas diferencias. Sin esta seccion rellena, `tc2 approve` rechaza el plan.
- Los desacuerdos entre roles y como se resuelve cada uno.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `tc2 approve`.

## Enunciado de la tarea

### Objetivo

````
Parte b del troceo de TASK-205. GitHub bloquea por defecto pull_request_target en repos publicos (startup_failure del run 49640734884, TASK-195b): el check carril no se publica y init --aplicar-puertas sale puertas-sin-origen. El llamador de carril pasa a workflow_run de verificacion (como revision-ia), con perfil propio en el lint, adenda a F1-8 D2 y E2E real. Carlos autorizo borrar la politica de Actions 33943 (2026-12-23); orden: llamador nuevo en la rama por defecto, run verde, borrar la politica, run sin ella.
````

### Criterios de aceptacion

````
carril se publica en un repo publico sin politica de Actions especial (workflow_run de verificacion), con evidencia de un run real en el repo E2E tras borrar la politica 33943
docs/ci/carril.md y la guia de init dicen el llamador nuevo (forks sin carril como limite; varias bases para un SHA falla cerrado) y tc2 init --aplicar-puertas sale ok en el E2E sobre develop integrado con merge commit, sin fast-forward
perfil LLAMADOR_CARRIL en xtask/src/workflows.rs: solo checks write, sin secrets, sin checkout del head ni head_branch en run, con tests negativos y test del bloque de docs/ci/carril.md; adenda a F1-8 D2
````
