# Peticion de brainstorm — TASK-256, rol arquitectura (ronda 1)

- Tarea: TASK-256 — Fricciones del ciclo halladas en las TASK-236 a 238
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-24
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-256 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Corregir las fricciones 37 a 41 de la lista de hallazgos para la 210, encontradas al cerrar las TASK-236, 237 y 238, antes del piloto final (TASK-092).
````

### Criterios de aceptacion

````
tc2 start rechaza una tarea sin plan aprobado (en-diseno o replanificada) con un motivo claro y sin cambiarla de estado (test)
plan o start avisan cuando la tarea toca .github/workflows de que la rama la sube la persona porque la App del agente no tiene permiso workflows (test)
el rechazo con motivo=identidad dice como lanzar tc2 identidad con TC2_TOKEN_PERSONA en el terminal de la persona (test)
plan guardar de plan-final.md avisa si falta la seccion Reutilizacion (Regla 4D) rellena, antes de que la persona lance approve (test)
en la ronda 2 de una revision local, el diagnostico de review y la guia dan los pasos completos para pasar los abiertos (revisoras --detalle, hallazgos abiertos, validar --abiertos, veredicto --ronda) (test)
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
