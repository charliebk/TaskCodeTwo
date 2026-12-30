# Peticion de brainstorm — TASK-257, rol arquitectura (ronda 1)

- Tarea: TASK-257 — Windows Hello con la cara: presencia sin intencion en --confirmar so
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-257 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Seguimiento de la TASK-245: con Windows Hello Face el dialogo de --confirmar so se acepta solo si la persona esta delante de la camara. Documentarlo en la adenda TASK-245 del ADR F11-1 como riesgo aceptado por Carlos, que tc2 doctor avise si Hello tiene reconocimiento facial, y recoger los MENOR H3 (mutante tty en lib.rs), H4 (gh por PATH) y M-R3-1 (comentario sobre la tuberia openssh-ssh-agent) de la TASK-245.
````

### Criterios de aceptacion

````
La adenda del ADR F11-1 recoge que con la cara el gesto es presencia, no intencion, y la decision de Carlos
tc2 doctor avisa cuando Windows Hello tiene un sensor facial activo (test)
H3, H4 y M-R3-1 de la TASK-245 corregidos o descartados con motivo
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
