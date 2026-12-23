# Peticion de brainstorm — TASK-250, rol arquitectura (ronda 1)

- Tarea: TASK-250 — tc2 dependencias: cambiar las dependencias de una tarea sin empezar
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-250 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Hoy no hay orden para cambiar las dependencias de una tarea planificada; next avisa de depende-de-descartada (TASK-133 y TASK-134 dependen de las descartadas TASK-131 y TASK-132) y nadie puede repuntarlas sin editar la rama de estado a mano.
````

### Criterios de aceptacion

````
tc2 dependencias TASK-NNN --quitar TASK-AAA --poner TASK-BBB cambia las dependencias de una tarea planificada o en diseno con un commit en la rama de estado y sale con ok y la lista nueva
Rechaza con motivo una tarea en curso o terminada, una dependencia inexistente y una que cree un ciclo, sin escribir nada
Tras repuntar TASK-133 y TASK-134 a TASK-241 y TASK-243, tc2 next deja de listar depende-de-descartada para ellas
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
