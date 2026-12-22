# Peticion de brainstorm — TASK-198, rol arquitectura (ronda 1)

- Tarea: TASK-198 — Mensajes de tc2 para la persona: finish sin workflow, ayuda de identidad y plan, URL del PR
- Tipo: fix · Complejidad declarada: simple
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-22
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-198 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Arreglar en el codigo los tropiezos G3 y G6 del ensayo de TASK-071b que TASK-195a dejo fuera: finish sin workflow de revision IA no debe mandar relanzar review, tc2 ayuda identidad y plan deben explicar TC2_TOKEN_PERSONA y el terminal, y review debe dar la URL del PR

Nota (parada del 2026-12-16): el punto de finish sin workflow de revision IA pasa a TASK-209.
````

### Criterios de aceptacion

````
tc2 ayuda identidad y tc2 ayuda plan citan TC2_TOKEN_PERSONA y el terminal, con test
tc2 review da la URL del PR ademas de pr=N, con test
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
