# Peticion al unificador — TASK-172 (ronda 1)

- Tarea: TASK-172 — F3-14 Parar una tarea guardando todos sus datos
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-01
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles NO coinciden. Se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Desacuerdos entre roles, y como se resuelven: quien propone que, cual gana y por que.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
Peticion de Carlos (2026-12-01): un comando de TaskCodeTwo para parar una tarea en cualquier fase sin perder nada, para retomarla despues (otro dia, otra maquina u otra persona). Hoy tc2 pausa (TASK-034, F3-7) solo anota una fila de pausa en ## Transiciones: el trabajo sin commitear del worktree, el coste de la sesion, el progreso en vivo y lo que estaba haciendo el agente se pierden o quedan solo en local. El comando (extender tc2 pausa o uno nuevo, a decidir en el diseno, sin duplicar lo de TASK-034) guarda en un solo paso: los cambios del worktree en un commit de trabajo en la rama de la tarea y su push; el coste registrado hasta ese momento (registrar-coste); la fase y el paso en que estaba, con una nota de retomada; la fila de pausa; y deja el progreso en vivo como pausado. Reanudar restaura todo y dice por donde seguir. No pierde datos aunque falle la red (lo pendiente se publica al volver) y nunca toca develop.
````

### Criterios de aceptacion

````
Con cambios sin commitear en el worktree, parar deja un commit de trabajo en la rama de la tarea publicado en origin y el worktree limpio; reanudar en otra copia recupera esos cambios (test)
Parar guarda el coste acumulado, la fase y una nota de retomada en la tarea, y reanudar los muestra y continua en la misma fase (test)
Sin red, parar guarda todo en local y lo publica en la siguiente orden con red, sin perder nada (test)
Reutiliza la pausa de TASK-034 (Cuerpo::en_pausa, operacion Pausar) sin duplicarla, y la status line muestra la tarea como pausada
````
