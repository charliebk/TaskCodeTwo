# Peticion al unificador — TASK-205 (ronda 1)

- Tarea: TASK-205 — carril sin pull\_request\_target \(bloqueado por defecto en repos publicos\)
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-205 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-205/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-205/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)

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
GitHub bloquea por defecto pull_request_target en repos publicos (startup_failure del run 49640734884 del E2E, TASK-195b): el check carril que exige puertas.rs no se publica y tc2 init --aplicar-puertas se rechaza con puertas-sin-origen en cualquier repo publico. Hoy el E2E funciona con una politica de Actions creada a mano (id 33943).

Segundo fallo del mismo camino (TASK-195b): `preparar_puertas` (`plataforma/github.rs`) lee los check-runs de la cabeza de `develop`; tras mergear un PR con merge commit esa cabeza no tiene checks (no corre CI en el merge), asi que `init --aplicar-puertas` sigue en `puertas-sin-origen`. En el E2E se esquivo con un fast-forward de develop al head del PR #37.
````

### Criterios de aceptacion

````
carril se publica en un repo publico sin politica de Actions especial (por ejemplo con pull_request y workflow_run, como revision-ia), con evidencia de un run real en el repo E2E tras borrar la politica 33943
docs/ci/carril.md y la guia de init dicen el llamador nuevo y tc2 init --aplicar-puertas sale ok en el E2E
tc2 init --aplicar-puertas reconoce los checks de un develop integrado con merge commit (por ejemplo, leyendo el segundo padre o el PR mergeado), con test
````
