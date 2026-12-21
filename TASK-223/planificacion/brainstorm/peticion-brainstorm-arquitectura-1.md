# Peticion de brainstorm — TASK-223, rol arquitectura (ronda 1)

- Tarea: TASK-223 — Panel de trabajo: aprobar y cerrar desde el panel, una a una o por lotes
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-223 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Que la persona apruebe planes y cierre tareas (merge del PR y finish) con un boton en su panel local, sin escribir en la terminal y sin perder RR-04: el panel lo arranca la persona en su maquina, en un puerto libre, con su identidad, y cada accion exige una confirmacion personal que el agente no puede imitar (p. ej. Windows Hello). Incluye una bandeja Pendiente de ti con seleccion multiple para aprobar o cerrar un lote de tareas con una sola confirmacion, de modo que las secuencias automaticas solo paren en las dos puertas humanas, agrupadas. Decision de Carlos 2026-12-19; el ADR de la TASK-129 debe recogerla.
````

### Criterios de aceptacion

````
El panel muestra la bandeja Pendiente de ti con las tareas en approve y en merge-pr leidas de la rama de estado
Aprobar y Cerrar ejecutan approve y finish con la identidad de la persona; con la identidad de agente o sin confirmacion personal se rechazan (test)
Una peticion HTTP local hecha sin la confirmacion personal (como la haria un agente con curl) no aprueba ni cierra nada (test)
Aprobar o cerrar un lote de N tareas pide una sola confirmacion y deja N commits de approve o finish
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
