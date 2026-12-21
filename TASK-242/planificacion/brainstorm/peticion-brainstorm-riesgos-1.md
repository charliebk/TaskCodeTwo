# Peticion de brainstorm — TASK-242, rol riesgos (ronda 1)

- Tarea: TASK-242 — F11-3a Coste por tarea en metricas: tarifas por modelo configurables y calculo exacto en enteros
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcode-plugin:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-242 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
Parte a de la TASK-131 (troceada por la regla de una hora; plan en tareas/TASK-131/planificacion/plan-final.md, seccion Troceo, Parte a): calculo del coste equivalente en precio de API por tarea y fase en metricas::coste, con tarifas por modelo configurables.
````

### Criterios de aceptacion

````
Tarifas por modelo en .taskcode/config.yml (clave opcional tarifas, esquema regenerado y adenda F1-11), con la tarifa publica de la API, fechada y con su fuente, como valor por defecto
Coste por tarea y por fase con desglose de entrada, salida, escritura y lectura de cache cuando existe, y estimacion marcada como tal cuando solo hay un total; modelo sin tarifa exacta da null con aviso (test)
El coste del proyecto es la suma exacta de las tareas, en enteros (test)
Todo importe se marca como equivalente en precio de API, nunca como gasto, y operaciones_git nunca se valora (test)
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
