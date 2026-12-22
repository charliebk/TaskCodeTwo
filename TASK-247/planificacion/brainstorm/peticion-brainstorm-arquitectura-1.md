# Peticion de brainstorm — TASK-247, rol arquitectura (ronda 1)

- Tarea: TASK-247 — tc2 confiar exige a la persona o el hook muestra cambiado
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-22
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-247 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Cerrar el hueco de que un agente vuelva a confiar verificacion.comando por su cuenta (riesgo 1 del brainstorm de TASK-197): confianza::orden no pide identidad de persona y el hook traga cambiado con codigo 0
````

### Criterios de aceptacion

````
tc2 confiar sin la identidad de la persona (TC2_TOKEN_PERSONA o la que decida el ADR) sale en rojo y no escribe el almacen
tc2 verificar --hook con confianza=cambiado lo hace visible (aviso en stderr con el motivo) sin bloquear el commit
El ADR F1-8 recoge quien puede volver a confiar, con alternativas y motivo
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
