# Peticion de brainstorm — TASK-131, rol riesgos (ronda 1)

- Tarea: TASK-131 — F11-3 Coste por tarea: tarifas por modelo configurables y desglose de entrada, salida y cache
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcode-plugin:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-131 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
El panel de referencia de Topoplanet estima el coste con un precio por millon y modelo (precios.toml, equivalente en precio de API) porque la 0.16 guarda un solo total de tokens por fase. Con los tokens por tipo que mide F8-1, el coste pasa a ser exacto.

Tarea F11-3 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).
````

### Criterios de aceptacion

````
Tarifas por modelo en .taskcode/config.yml, con la tarifa publica de la API como valor por defecto
Coste por tarea y por fase con desglose de entrada, salida, escritura y lectura de cache cuando existe, y estimacion marcada como tal cuando solo hay un total (test)
El coste del proyecto es la suma exacta de las tareas (test)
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
