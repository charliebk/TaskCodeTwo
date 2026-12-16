# Peticion de brainstorm — TASK-204, rol arquitectura (ronda 1)

- Tarea: TASK-204 — revision-ia con TaskCodeTwo privado: credencial de solo lectura para tc2-src
- Tipo: fix · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-15
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md`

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
Decision de Carlos (2026-12-15): TaskCodeTwo y el repo E2E pasan a privados, por ahora, para que solo el pueda descargar las skills revisoras con licencia propietaria. Un llamador privado puede usar el reutilizable si TaskCodeTwo lo permite en Settings > Actions > Access, pero el checkout de tc2-src en preparar necesita una credencial de solo lectura (hoy preparar no tiene secretos). Disenar la credencial minima (p. ej. token de instalacion de la App del revisor con contents:read sobre TaskCodeTwo), con su adenda a F1-8 y su lint, y probarlo en el E2E privado.
````

### Criterios de aceptacion

````
preparar saca tc2-src de TaskCodeTwo privado con una credencial de solo lectura que no llega a ningun otro paso; adenda F1-8 y lint actualizados (cargo test -p xtask)
Run real del E2E privado con preparar en verde y la asercion del artefacto de TASK-202b citada en el Resultado
````

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque
- Piezas y limites
- Orden de construccion
- Alternativa descartada
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
