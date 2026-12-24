# Peticion al unificador — TASK-236 (ronda 2)

- Tarea: TASK-236 — check carril parte b: paso calcular, concurrency y E2E antes de la 205 \(troceo de TASK-180b\)
- Tipo: fix · Complejidad declarada: media
- Carril: riesgo-alto
- Ronda: 2
- Fecha: 2026-12-24
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-236 plan-final.md <fichero>`

## Esto es una re-planificacion, no un primer pase

Puede existir un plan de una ronda anterior en `TASK-236/planificacion/plan-final.md` (si solo trae el esqueleto, nadie lo guardo todavia), y desde entonces ha cambiado el juego de roles (por ejemplo, subio el carril) o la persona pidio cambios sobre ese plan. **Leelo antes que nada.** Si existe `TASK-236/planificacion/brainstorm/cambios-pedidos-1.md`, son los cambios que pidio la persona en la ronda 1: **atiendelos todos** y di en el plan como queda cada uno. Si trae un plan, incorpora lo nuevo al que ya hay en vez de replantearlo desde el enunciado como si fuera la primera vez; en cualquier caso **devuelve el plan COMPLETO**: tu respuesta sustituye al fichero entero.

Si el enfoque entero esta mal, eso NO se arregla aqui: dilo en el plan y que alguien decida si se replantea.

## Salidas que tienes que consolidar

- `TASK-236/planificacion/brainstorm/salida-brainstorm-arquitectura-2.md` — arquitectura
- `TASK-236/planificacion/brainstorm/salida-brainstorm-riesgos-2.md` — riesgos
- `TASK-236/planificacion/brainstorm/salida-brainstorm-testing-2.md` — testing
- `TASK-236/planificacion/brainstorm/salida-brainstorm-dominio-2.md` — dominio

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-235) (+1)

Los dos niveles NO coinciden. Por complejidad se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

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
Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte b: paso nuevo en calcular con contents: read, concurrency por head-sha y limite del verde viejo en docs/ci/carril.md; E2E con la politica 33943 intacta.
````

### Criterios de aceptacion

````
carril.yml calcula la puerta con contents: read y concurrency por head-sha, documentado en docs/ci/carril.md
E2E: con la politica 33943 intacta, el check carril da rojo sin plan aprobado y verde con el
````
