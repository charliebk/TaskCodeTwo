# Peticion de brainstorm — TASK-212c, rol arquitectura (ronda 1)

- Tarea: TASK-212c — informe (120 min) (parte c de TASK-212)
- Tipo: feature · Complejidad declarada: alta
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
Parte c del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

Las capas `campos` y `ficheros`, y `Modo::Informe { desde }` en solo lectura, con parada con motivo. Tests: los de C2 y el tercero de C1 completo.
````

### Criterios de aceptacion

````
`tc2 actualizar --informe` solo lee y compara, por tarea, campo y fichero, el origen con lo escrito en la rama de estado (leido con git, no recalculado), y termina en `perdidos=0` mostrando los recuentos del origen, o sale distinto de 0 con cada `TASK-NNN#campo` perdido
Con el interruptor de prueba que suelta un campo, o uno que altera un valor, `--informe` da `perdidos=1` dentro de la suite; con una base sin tareas ni config plana se para con motivo, con test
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
- Trabajan en paralelo contigo, sin verte: **riesgos**, **testing**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
