# Peticion de brainstorm — TASK-263, rol arquitectura (ronda 1)

- Tarea: TASK-263 — ADR: el panel como puesto de trabajo unico de la persona
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-26
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-263 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

## Tu pregunta

> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?

## Que miras

- Los modulos y ficheros que ya resuelven algo parecido, para extenderlos en vez de duplicarlos.
- Que se crea nuevo, que se extiende y en que orden se construye.
- Los limites que el cambio cruza: contratos publicos, formatos de fichero, esquemas.
- El precedente interno mas cercano: como se resolvio la ultima vez un problema de esta forma.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Como se prueba (es del rol de testing).
- Por donde se rompe (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

## Enunciado de la tarea

### Objetivo

````
Decision de Carlos 2026-12-26: todo se hace desde el dashboard, nada en el terminal. La persona decide y supervisa; el agente ejecuta los pasos deterministas. Fijar en un ADR: bandeja de decisiones (aprobar o pedir cambios en planes, elecciones, troceo, ronda extra, cerrar) con Windows Hello; editor del plan; consola del agente embebida en el panel (como se lanza el agente, coste sin gasto extra, seguridad del POST de la TASK-246); alta de tareas por intencion; asignacion de personas en la vista de planificacion; y las tres entradas de proyecto desde el panel: proyecto nuevo (git init, remoto, tc2 init, identidad), proyecto existente sin tc2 (tc2 init e importar backlog) y proyecto en TaskCode legacy (tc2 actualizar --simular y --plan). Sale la lista de tareas que lo construyen y como cambian las TASK-133, 134, 136, 223 y la 2.0.0.
````

### Criterios de aceptacion

````
ADR en docs/adr/ con alternativas, decision y motivo para cada pieza (bandeja, editor de plan, consola embebida, asignacion, tres entradas de proyecto)
Recorrido de la persona de punta a punta para cada una de las tres entradas, sin abrir un terminal
Lista de tareas nuevas dadas de alta y criterios de las TASK-133, 134, 136 y 223 a reescribir, con el orden respecto a la 2.0.0
````

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque propuesto, con rutas y nombres concretos
- Que se extiende y que se crea
- Limites que cruza
- La decision de diseño que mas te preocupa (UNA sola)

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
