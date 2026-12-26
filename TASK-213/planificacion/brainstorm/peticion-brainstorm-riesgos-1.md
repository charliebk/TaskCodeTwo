# Peticion de brainstorm — TASK-213, rol riesgos (ronda 1)

- Tarea: TASK-213 — Estudio y prototipo del dashboard del panel con datos reales
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-26
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcodetwo:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-213 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
Antes de construir el panel en Vue, estudiar como mostrar los datos del proyecto para un dashboard profesional (decision de Carlos 2026-12-17: estadistica, visualizacion y avance del proyecto son lo mas importante; prototipo visual antes de escribir Vue). Propuestas de indicadores y graficas: avance por hito, burn-up y burn-down, ritmo de 7 y 28 dias, flujo acumulado, lead time y cycle time, coste por fase y por modelo, prevision de fin con intervalo y carga por persona, sobre los datos reales de Topoplanet y de TaskCodeTwo. Carlos elige y su eleccion reescribe los criterios de las TASK-133 y TASK-134.
````

### Criterios de aceptacion

````
Documento en docs/ con cada vista propuesta: que pregunta responde, de que datos sale (contrato de la TASK-129) y por que esa grafica
Prototipo navegable con datos reales de Topoplanet y TaskCodeTwo, publicado como artifact privado para que Carlos lo revise
Eleccion de Carlos anotada y criterios de TASK-133 y TASK-134 reescritos con ella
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
