# Peticion de brainstorm — TASK-246, rol testing (ronda 1)

- Tarea: TASK-246 — F11-9c Lote de aprobar y cerrar por POST desde el panel
- Tipo: feature · Complejidad declarada: alta
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-25
- Rol: `brainstorm-testing` — lanzalo con el agente `taskcodetwo:brainstorm-testing` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-testing-1.md` (se publica con `tc2 plan guardar TASK-246 brainstorm/salida-brainstorm-testing-1.md <fichero>`)

## Tu pregunta

> ¿Como se demuestra que esto funciona, y como envejece?

## Que miras

- Que es observable desde fuera, y contra que recurso real se comprueba.
- Para cada prueba propuesta, LA MUTACION DEL CODIGO FUENTE QUE LA PONDRIA ROJA. Si no sabes decirla, esa prueba no vale.
- Que pruebas ya existentes cambian de expectativa y cuales siguen valiendo de red de regresion.
- Como envejece: que se rompe dentro de seis meses cuando alguien extienda esto.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Por donde se rompe en produccion (es del rol de riesgos).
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

Escribe en `salida-brainstorm-testing-1.md`, con estas secciones y en este orden:

- Que es observable sin llamar a ningun agente
- Plan de pruebas, cada una con su mutacion
- Aserciones trampa que hay que evitar en esta tarea concreta
- Que pruebas existentes cambian de expectativa
- Como envejece

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**, **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
