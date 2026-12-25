# Peticion al unificador — TASK-246 (ronda 1)

- Tarea: TASK-246 — F11-9c Lote de aprobar y cerrar por POST desde el panel
- Tipo: feature · Complejidad declarada: alta
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-25
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-246 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-246/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-246/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos
- `TASK-246/planificacion/brainstorm/salida-brainstorm-testing-1.md` — testing

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **alta**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-245) (+1)

Los dos niveles NO coinciden. Por complejidad se lanzan 3 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

Numero final con el carril `funcionalidad`: 3 roles (el carril y `politica_carriles` solo suben el numero).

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
Parte c de la TASK-223 (plan en tareas/TASK-223/planificacion/plan-final.md, Troceo, Parte c): POST con Origin obligatorio, lote con una confirmacion y trabajo asincrono, cerrojo de un escritor, revalidacion de la version del plan y adenda al ADR de la TASK-129.
````

### Criterios de aceptacion

````
POST sin Origin propio responde 403 y la rama de estado no cambia (test)
Un lote de N tareas pide una confirmacion y deja N commits; con fallo en una se para e informa por tarea (test)
Un plan cambiado entre la bandeja y la confirmacion se rechaza (test)
````
