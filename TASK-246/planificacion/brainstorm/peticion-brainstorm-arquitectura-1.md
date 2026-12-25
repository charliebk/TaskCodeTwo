# Peticion de brainstorm — TASK-246, rol arquitectura (ronda 1)

- Tarea: TASK-246 — F11-9c Lote de aprobar y cerrar por POST desde el panel
- Tipo: feature · Complejidad declarada: alta
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-25
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-246 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Parte c de la TASK-223 (plan en tareas/TASK-223/planificacion/plan-final.md, Troceo, Parte c): POST con Origin obligatorio, lote con una confirmacion y trabajo asincrono, cerrojo de un escritor, revalidacion de la version del plan y adenda al ADR de la TASK-129.
````

### Criterios de aceptacion

````
POST sin Origin propio responde 403 y la rama de estado no cambia (test)
Un lote de N tareas pide una confirmacion y deja N commits; con fallo en una se para e informa por tarea (test)
Un plan cambiado entre la bandeja y la confirmacion se rechaza (test)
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
- Trabajan en paralelo contigo, sin verte: **riesgos**, **testing**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
