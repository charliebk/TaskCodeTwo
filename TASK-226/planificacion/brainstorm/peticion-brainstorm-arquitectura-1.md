# Peticion de brainstorm — TASK-226, rol arquitectura (ronda 1)

- Tarea: TASK-226 — F9-3 parte a: registro de pasos, FORMATO\_ACTUAL y planificacion de la cadena 2.x \(troceo de TASK-065\)
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-20
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-226 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Primera parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Registro ordenado de pasos N a N+1 sobre el formato de la config, constante config::FORMATO_ACTUAL y planificacion de la cadena con --simular, sin escribir. Plan de referencia: el plan-final de TASK-065, seccion Parte a.
````

### Criterios de aceptacion

````
Un proyecto en formato N planifica todos los pasos intermedios en orden hasta FORMATO_ACTUAL y un hueco en la tabla es error (test)
--simular informa de los pasos sin escribir nada y da el mismo hash en dos llamadas (test)
En la version actual dice nada que hacer y no escribe (test)
Un formato mayor que FORMATO_ACTUAL sigue rechazandose sin tocar nada y un proyecto 0.16 sigue la ruta 0.16 a 2.0 (test de regresion)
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
