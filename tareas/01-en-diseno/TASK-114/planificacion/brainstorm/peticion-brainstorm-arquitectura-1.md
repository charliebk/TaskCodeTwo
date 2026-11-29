# Peticion de brainstorm — TASK-114, rol arquitectura (ronda 1)

- Tarea: TASK-114 — F2-12b Lanzador del plugin que fija la version del CLI
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-11-29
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
Lanzador del plugin (tc2, tc2.cmd, tc2.ps1) que lee cli.lock, comprueba la version con tc2 version --json y tc2 compatible, y descarga o avisa con el comando que lo arregla. Sale del plan de TASK-027 (F2-12), que entrega version --json, compatible y cargo xtask cli-lock.
````

### Criterios de aceptacion

````
El lanzador arranca el tc2 de la version de cli.lock en Windows, macOS y Linux (test por sistema)
Con un tc2 de protocolo incompatible el lanzador avisa con el comando que lo arregla y sale distinto de 0 (test)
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
