# Peticion al unificador — TASK-224 (ronda 1)

- Tarea: TASK-224 — Agentes de rol y revisoras propios de tc2, sin depender del plugin legado
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-224 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-224/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-224/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles coinciden. Por complejidad se lanzan ningun rol.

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
Que tc2 plan y tc2 auto nombren agentes y skills que instala el propio plugin de tc2, no los de taskcode-plugin (TaskCode 0.23): hoy tc2 avisa no-instalado:taskcode-plugin:brainstorm-* y no-instalado:taskcodetwo:code-quality-reviewer, y con el plugin legado apagado (como en este repo) una sesion nueva no tiene con que planificar ni revisar. Hallazgo 11 del uso real (TASK-221).
````

### Criterios de aceptacion

````
tc2 plan en este repo no da avisos no-instalado con solo el plugin de tc2 instalado
tc2 auto da revisoras no vacia para un cambio de .taskcode/config.yml en carril riesgo-alto
Una sesion nueva con el plugin legado apagado puede lanzar todos los roles y revisoras que nombran las peticiones
````
