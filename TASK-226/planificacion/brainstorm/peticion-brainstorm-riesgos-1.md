# Peticion de brainstorm — TASK-226, rol riesgos (ronda 1)

- Tarea: TASK-226 — F9-3 parte a: registro de pasos, FORMATO\_ACTUAL y planificacion de la cadena 2.x \(troceo de TASK-065\)
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-20
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcode-plugin:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-226 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
