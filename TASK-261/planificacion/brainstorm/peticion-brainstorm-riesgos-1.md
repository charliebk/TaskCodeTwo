# Peticion de brainstorm — TASK-261, rol riesgos (ronda 1)

- Tarea: TASK-261 — Orden de tc2 para reescribir criterios de una tarea con permiso de la persona
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-26
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcodetwo:brainstorm-riesgos` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-261 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

## Tu pregunta

> ¿Por donde se rompe esto?

## Que miras

- Bordes y estados intermedios: que queda a medias si el proceso muere a mitad.
- Fallos parciales y concurrencia: dos ejecuciones, un recurso ocupado, un permiso denegado.
- Compatibilidad hacia atras con los datos y ficheros que YA existen.
- La vuelta atras: si esto sale mal, como se deshace y que queda inservible.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Que aserciones escribir (es del rol de testing).
- Las reglas de negocio (son del rol de dominio).

## Enunciado de la tarea

### Objetivo

````
Friccion de la TASK-213 (hallazgo 44): tc2 no tiene orden para cambiar los criterios de aceptacion de una tarea planificada y tareas/ no se edita a mano; la eleccion de vistas de Carlos solo se puede aplicar al planificar las TASK-133, 134 y 135. Tambien la ronda extra de la TASK-245 se escribio a mano (hallazgo 43).
````

### Criterios de aceptacion

````
Una orden de tc2 reescribe los criterios de una tarea no empezada, con commit firmado y rol persona o decision anotada (test)
Una orden de tc2 anota una ronda extra en ## Rondas extra con quien la autoriza (test)
````

## Como entregas

Escribe en `salida-brainstorm-riesgos-1.md`, con estas secciones y en este orden:

- Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno
- Estados intermedios y fallos parciales
- Compatibilidad hacia atras
- Vuelta atras
- El riesgo que mas te preocupa (UNO solo)

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
