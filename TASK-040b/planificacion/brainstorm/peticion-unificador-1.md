# Peticion al unificador — TASK-040b (ronda 1)

- Tarea: TASK-040b — corte y limpieza con tc2 \(parte b de TASK-040\)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-040b plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-040b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-040b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - palabra_alto_riesgo: migracion (+2)
  - dependencias: 1 dependencias (TASK-040a) (+1)
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

Los dos niveles coinciden. Por complejidad se lanzan 2 roles.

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
Parte b del troceo de TASK-040 (F4-5 Punto de relevo), partes TASK-040a, TASK-040b en la rama feature/task-040-f4-5-punto-de-relevo.

Objetivo: TaskCodeTwo migrado sin perdida y sin rastro operativo de la 0.23, con esta parte trabajada ya con tc2.
````

### Criterios de aceptacion

````
Migracion real hecha y su PR mergeado; `tc2 actualizar --informe --desde <sha>` con `perdidos=0` anotado
`tc2 desinstalar --taskcode --proyecto --desde <sha>` aplicado y sus ordenes `git rm` (`docs/BOARD.md`, `docs/INDEX.md`, ...) en un unico commit que llega a `develop`
`CLAUDE.md` (`:3`, `:11`, `:14-33`), `README.md` (`:9-10`) y `.gitignore:5` reescritos o retirados para el flujo de tc2
`tc2 doctor` sin el aviso de la 0.23 activa (TASK-217a) y la busqueda final con su lista blanca sin resultados
TASK-040b recorre plan → aprobar → empezar → revision → terminar con `tc2`
````
