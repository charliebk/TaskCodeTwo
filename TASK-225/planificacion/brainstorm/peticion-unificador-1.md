# Peticion al unificador — TASK-225 (ronda 1)

- Tarea: TASK-225 — Fricciones de tc2 encontradas en su uso real \(TASK-040b a 224\)
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-225 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-225/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-225/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - criterios_aceptacion: 6 criterios (umbral: 5) (+1)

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
Corregir los fallos y fricciones que salieron al desarrollar TaskCodeTwo con el propio tc2 (lista completa y numerada fuera del repo en pruebas-claude/taskcodetwo/hallazgos-210.md, 16 entradas): salidas que PowerShell pinta como error aunque vayan bien, finish que no ensena nada al acabar bien, auto que da fallo sobre una tarea terminada, autorrevision con formato rigido y error mudo, new sin tipo chore, no hay orden para devolver al plan una tarea en curso, rondas locales que no cuentan, falta de abiertos en modo local, tokens por fase sin registrar, y avisos falsos de review y doctor. Lo que no quepa se reparte en partes.
````

### Criterios de aceptacion

````
finish, desinstalar y el resto de ordenes que acaban bien no escriben en stderr; finish imprime su linea ok en la terminal de la persona (test)
tc2 auto sobre una tarea terminada responde terminada sin diagnostico de fallo (test)
tc2 autorrevision acepta una linea 4D con detalle y, si la rechaza, dice que formato espera (test)
En modo local, la segunda revision guarda ronda=2 y los abiertos de la ronda anterior se pasan al revisor sin CI (test)
finish registra los tokens por fase cuando los recibe y el resumen F8-7 los muestra (test)
Cada entrada de la lista queda corregida o con su motivo de no hacerlo en el Resultado
````
