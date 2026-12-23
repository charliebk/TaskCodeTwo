# Peticion al unificador — TASK-194 (ronda 2)

- Tarea: TASK-194 — primera-tarea.sh: MENORES de la revision de TASK-071a
- Tipo: fix · Complejidad declarada: simple
- Carril: riesgo-alto
- Ronda: 2
- Fecha: 2026-12-23
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-194 plan-final.md <fichero>`

## Esto es una re-planificacion, no un primer pase

Puede existir un plan de una ronda anterior en `TASK-194/planificacion/plan-final.md` (si solo trae el esqueleto, nadie lo guardo todavia), y desde entonces ha cambiado el juego de roles (por ejemplo, subio el carril) o la persona pidio cambios sobre ese plan. **Leelo antes que nada.** Si existe `TASK-194/planificacion/brainstorm/cambios-pedidos-1.md`, son los cambios que pidio la persona en la ronda 1: **atiendelos todos** y di en el plan como queda cada uno. Si trae un plan, incorpora lo nuevo al que ya hay en vez de replantearlo desde el enunciado como si fuera la primera vez; en cualquier caso **devuelve el plan COMPLETO**: tu respuesta sustituye al fichero entero.

Si el enfoque entero esta mal, eso NO se arregla aqui: dilo en el plan y que alguien decida si se replantea.

## Salidas que tienes que consolidar

- `TASK-194/planificacion/brainstorm/salida-brainstorm-arquitectura-2.md` — arquitectura
- `TASK-194/planificacion/brainstorm/salida-brainstorm-riesgos-2.md` — riesgos
- `TASK-194/planificacion/brainstorm/salida-brainstorm-testing-2.md` — testing
- `TASK-194/planificacion/brainstorm/salida-brainstorm-dominio-2.md` — dominio

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)

Los dos niveles coinciden. Por complejidad se lanzan 1 rol.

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
Cerrar MEN-1, MEN-2, MEN-4 y MEN-5 de la revision de TASK-071a sobre .github/scripts/primera-tarea.sh y el job primera-tarea de release.yml
````

### Criterios de aceptacion

````
Con tope=plan, primera-tarea.sh exige motivo=origin; un plan que falla por otra causa sale en rojo (MEN-1)
El binario se elige por el sufijo del sistema en SHA256SUMS, con trap de limpieza y aviso del LOCALAPPDATA real en la cabecera (MEN-4)
La prueba negativa del canal ejecutable falla si la descarga falla, e instalar.md dice que comprueba el script (MEN-2)
instalar.md anota los sistemas fuera de la matriz: win-arm64, darwin-x64, linux-arm64 (MEN-5)
````
