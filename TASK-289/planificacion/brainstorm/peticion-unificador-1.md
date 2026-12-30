# Peticion al unificador — TASK-289 (ronda 1)

- Tarea: TASK-289 — finish confirmado: test del confirmador real por el binario y rechazos en la referencia
- Tipo: fix · Complejidad declarada: simple
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-289 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-289/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-289/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-258) (+1)

Los dos niveles coinciden. Por complejidad se lanzan 1 rol.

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
Seguimiento de la TASK-258 (H1 y observaciones de su revision): volver a fijar que finish --confirmar so lanzado por el binario usa el confirmador real (tarea con rama en el fixture, motivo del canario), documentar en la ayuda de finish los rechazos sin-punta, version-cambiada y carril-no-soportado, y rechazar el hotfix confirmado antes de pedir el gesto.
````

### Criterios de aceptacion

````
Un test por el binario con tarea con rama da el motivo del canario en finish --confirmar so (test, comprobado por mutacion en lib.rs)
La ayuda de finish y docs/referencia nombran los rechazos del camino confirmado
Un hotfix con --confirmar so se rechaza sin pedir el gesto (test)
````
