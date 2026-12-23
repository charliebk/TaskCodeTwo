# Peticion al unificador — TASK-250 (ronda 1)

- Tarea: TASK-250 — tc2 dependencias: cambiar las dependencias de una tarea sin empezar
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-250 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-250/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-250/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles NO coinciden. Por complejidad se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

Numero final con el carril `funcionalidad`: 2 roles (el carril y `politica_carriles` solo suben el numero).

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
Hoy no hay orden para cambiar las dependencias de una tarea planificada; next avisa de depende-de-descartada (TASK-133 y TASK-134 dependen de las descartadas TASK-131 y TASK-132) y nadie puede repuntarlas sin editar la rama de estado a mano.
````

### Criterios de aceptacion

````
tc2 dependencias TASK-NNN --quitar TASK-AAA --poner TASK-BBB cambia las dependencias de una tarea planificada o en diseno con un commit en la rama de estado y sale con ok y la lista nueva
Rechaza con motivo una tarea en curso o terminada, una dependencia inexistente y una que cree un ciclo, sin escribir nada
Tras repuntar TASK-133 y TASK-134 a TASK-241 y TASK-243, tc2 next deja de listar depende-de-descartada para ellas
````
