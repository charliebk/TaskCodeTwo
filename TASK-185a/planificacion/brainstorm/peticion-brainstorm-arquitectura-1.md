# Peticion de brainstorm — TASK-185, rol arquitectura (ronda 1)

- Tarea: TASK-185 — Columna modelo en ## Coste para medir el modelo usado
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-10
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
Que ## Coste registre el modelo realmente usado por cada agente (columna modelo) y que tc2 metricas --acierto mida con ese modelo en lugar del anotado en el plan, como se decidio en TASK-089a (seguimiento).
````

### Criterios de aceptacion

````
Una fila nueva de ## Coste lleva la columna modelo con el modelo del agente; las tablas antiguas sin la columna se siguen leyendo (modelo sin dato, nunca inventado)
tc2 metricas --acierto usa el modelo de ## Coste cuando lo hay y el anotado solo cuando falta, y la salida dice de donde sale
Tests de lectura con y sin la columna y del acierto con modelo usado distinto del anotado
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
