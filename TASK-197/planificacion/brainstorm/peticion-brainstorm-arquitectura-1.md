# Peticion de brainstorm — TASK-197, rol arquitectura (ronda 1)

- Tarea: TASK-197 — Valor por defecto de confianza\_incluye \(IMP-2 de TASK-190\)
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-22
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-197 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Cerrar el limite aceptado en TASK-190: una orden que nombra un fichero ejecutable que no es el que corre (python -m x tools/otro.bat) se confia sin el codigo de x. Decidir y aplicar un valor por defecto de confianza_incluye (p. ej. todo el arbol versionado o los directorios de la orden) que cubra lo que se ejecuta sin romper la verificacion de PR.
````

### Criterios de aceptacion

````
Con el valor por defecto, python -m chequeo tools/otro.bat con chequeo.py cambiado da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
Un PR que solo cambia codigo bajo prueba (no lo que ejecuta la orden) sigue verificandose sin volver a confiar, o el ADR F1-8 documenta por que no (decision con alternativas)
docs/ci/verificacion-reutilizable.md y la adenda TASK-190 de F1-8 describen el valor por defecto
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
