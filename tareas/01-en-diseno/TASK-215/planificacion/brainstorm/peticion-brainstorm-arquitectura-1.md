# Peticion de brainstorm — TASK-215, rol arquitectura (ronda 1)

- Tarea: TASK-215 — Ensayo de recuperacion del legado en una copia de Topoplanet
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-18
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
Sacado de TASK-212d por decision de Carlos (2026-12-18): ensayar tc2 actualizar --desde <sha> --simular y --plan sobre una copia de Topoplanet desde 80a9f67^1, con origin apuntando a un bare local copiado (nunca al remoto real), y dejar las cifras en el Resultado.
````

### Criterios de aceptacion

````
En una copia de Topoplanet en C:\Users\nullcad2025\AppData\Local\pruebas-claude\taskcodetwo\<carpeta de la tarea>, con origin a un bare local copiado (git remote -v anotado en el Resultado) y tras confirmar que 80a9f67^1 es la base de la migracion, tc2 actualizar --desde 80a9f67^1 da 1200 tareas y 2400 claves anadidas, y repetirlo da 0, anotado en el Resultado
El diff de git por tarea entre la punta anterior y el commit de recuperacion solo cambia lineas bajo legado: en las 1200 tareas, con el comando y su salida en el Resultado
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
