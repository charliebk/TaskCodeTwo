# Peticion al unificador — TASK-237 (ronda 1)

- Tarea: TASK-237 — check carril parte c: hotfix con revision-ia y D6a, tras TASK-205 \(troceo de TASK-180b\)
- Tipo: fix · Complejidad declarada: alta
- Carril: riesgo-alto
- Ronda: 1
- Fecha: 2026-12-24
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-237 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-237/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-237/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos
- `TASK-237/planificacion/brainstorm/salida-brainstorm-testing-1.md` — testing
- `TASK-237/planificacion/brainstorm/salida-brainstorm-dominio-1.md` — dominio

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **alta**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - dependencias: 2 dependencias (TASK-236, TASK-255) (+2)

Los dos niveles NO coinciden. Por complejidad se lanzan 3 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

Numero final con el carril `riesgo-alto`: 4 roles (el carril y `politica_carriles` solo suben el numero).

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
Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte c: carril por workflow_run de revision-ia, filtro app.id, relectura antes de publicar, D6a con pull-requests: read; el lint de lista blanca F1-8 se abre solo en el perfil carril (decision de Carlos); via de escape para un hotfix bloqueado sin tocar ajustes de GitHub.
````

### Criterios de aceptacion

````
el check carril sale en rojo en un hotfix sin revision-ia verde (test y E2E)
el lint F1-8 acepta pull-requests: read y workflow_run solo en el perfil carril (test)
docs/ci/carril.md describe la via de escape de un hotfix bloqueado
````
