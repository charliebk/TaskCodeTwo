# Peticion al unificador — TASK-129 (ronda 1)

- Tarea: TASK-129 — F11-1 ADR panel web de tc2: servidor local de solo lectura, Vue y origen de los datos
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-129 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-129/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-129/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - palabra_alto_riesgo: seguridad (+2)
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
Decidir como sirve tc2 un panel web para cada programador (tc2 panel: el ejecutable sirve una pagina Vue en un puerto local) y de donde salen sus datos: tareas (carpetas de la 0.16 o rama de estado de la 2.0), historial de git y metricas de F8-1. La referencia funcional es el panel de Topoplanet (herramientas/panel de C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet, TASK-024a de Topoplanet; decision de Carlos 2026-12-01: mismos bloques y estadisticas). Ese panel lee en vivo tareas, git y el roadmap, se sirve como HTML hecho en el servidor sin JavaScript ni recursos externos, se refresca cada 60 s, escucha solo en 127.0.0.1, tiene tema claro y oscuro y saca los precios por modelo de precios.toml; el ADR compara esa forma con la pagina Vue. Toma lo aprovechable del servidor local del visor descartado (F10-15) sin la parte 3D.

Tarea F11-1 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

Reformulacion de Carlos (2026-12-17): el panel va en Vue y entra antes de la 2.0.0. No hay puerto fijo: varios proyectos pueden tener su panel a la vez en la misma maquina, asi que cada arranque busca un puerto libre.
````

### Criterios de aceptacion

````
Un ADR en docs/adr/ con alternativas (servidor embebido en tc2, pagina estatica generada, vista en la plataforma), decision y motivo
Fija el contrato JSON v1 que el servidor entrega a la pagina
Lista los bloques y estadisticas del panel de Topoplanet que se reproducen (tarjetas, tareas por estado, por hito, por dia, coste por tarea, horas, bloqueadas, avisos) y justifica cualquier diferencia
Seguridad: escucha solo en 127.0.0.1 con token, no escribe nada en el repo ni en la rama de estado y no expone secretos
Puerto: sin puerto fijo; cada arranque toma uno libre (127.0.0.1:0 o rango con reintento), deja URL, puerto y pid en el estado propio del proyecto (.git/taskcodetwo/), un segundo arranque en el mismo proyecto reutiliza o avisa del panel vivo y dos proyectos nunca chocan; `--puerto N` solo como opcion
````
