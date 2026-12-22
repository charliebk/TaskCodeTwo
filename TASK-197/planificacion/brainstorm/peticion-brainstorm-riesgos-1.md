# Peticion de brainstorm — TASK-197, rol riesgos (ronda 1)

- Tarea: TASK-197 — Valor por defecto de confianza\_incluye \(IMP-2 de TASK-190\)
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-22
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcode-plugin:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-197 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
Cerrar el limite aceptado en TASK-190: una orden que nombra un fichero ejecutable que no es el que corre (python -m x tools/otro.bat) se confia sin el codigo de x. Decidir y aplicar un valor por defecto de confianza_incluye (p. ej. todo el arbol versionado o los directorios de la orden) que cubra lo que se ejecuta sin romper la verificacion de PR.
````

### Criterios de aceptacion

````
Con el valor por defecto, python -m chequeo tools/otro.bat con chequeo.py cambiado da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
Un PR que solo cambia codigo bajo prueba (no lo que ejecuta la orden) sigue verificandose sin volver a confiar, o el ADR F1-8 documenta por que no (decision con alternativas)
docs/ci/verificacion-reutilizable.md y la adenda TASK-190 de F1-8 describen el valor por defecto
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
