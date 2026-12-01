# Peticion de brainstorm — TASK-172, rol arquitectura (ronda 1)

- Tarea: TASK-172 — F3-14 Parar una tarea guardando todos sus datos
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-01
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
Peticion de Carlos (2026-12-01): un comando de TaskCodeTwo para parar una tarea en cualquier fase sin perder nada, para retomarla despues (otro dia, otra maquina u otra persona). Hoy tc2 pausa (TASK-034, F3-7) solo anota una fila de pausa en ## Transiciones: el trabajo sin commitear del worktree, el coste de la sesion, el progreso en vivo y lo que estaba haciendo el agente se pierden o quedan solo en local. El comando (extender tc2 pausa o uno nuevo, a decidir en el diseno, sin duplicar lo de TASK-034) guarda en un solo paso: los cambios del worktree en un commit de trabajo en la rama de la tarea y su push; el coste registrado hasta ese momento (registrar-coste); la fase y el paso en que estaba, con una nota de retomada; la fila de pausa; y deja el progreso en vivo como pausado. Reanudar restaura todo y dice por donde seguir. No pierde datos aunque falle la red (lo pendiente se publica al volver) y nunca toca develop.
````

### Criterios de aceptacion

````
Con cambios sin commitear en el worktree, parar deja un commit de trabajo en la rama de la tarea publicado en origin y el worktree limpio; reanudar en otra copia recupera esos cambios (test)
Parar guarda el coste acumulado, la fase y una nota de retomada en la tarea, y reanudar los muestra y continua en la misma fase (test)
Sin red, parar guarda todo en local y lo publica en la siguiente orden con red, sin perder nada (test)
Reutiliza la pausa de TASK-034 (Cuerpo::en_pausa, operacion Pausar) sin duplicarla, y la status line muestra la tarea como pausada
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
