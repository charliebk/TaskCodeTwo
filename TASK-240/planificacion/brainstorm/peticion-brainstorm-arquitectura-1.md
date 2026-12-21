# Peticion de brainstorm — TASK-240, rol arquitectura (ronda 1)

- Tarea: TASK-240 — F11-4a Servidor local de tc2 panel: puerto libre, seguridad y pagina estatica
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-240 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Parte a de la TASK-132 (troceada por la regla de una hora; plan en tareas/TASK-132/planificacion/plan-final.md, seccion Troceo, Parte a): tc2 panel sin --json arranca un servidor local std::net que sirve una pagina estatica embebida con las pestanas Dashboard y Planificacion.
````

### Criterios de aceptacion

````
tc2 panel abre el navegador en http://127.0.0.1:<puerto> con las pestanas Dashboard y Planificacion (test con el navegador sustituido); si el navegador falla, avisa con la URL y sigue
Dos paneles de dos proyectos arrancan a la vez sin choque de puerto, cada uno en un puerto libre que se muestra al arrancar (test); con --puerto N ocupado falla con motivo
Solo escucha en 127.0.0.1, solo GET/HEAD (405), valida Host/Origin y token con cookie nombrada por puerto, y una conexion ociosa no bloquea a las demas (test)
La pagina va embebida en el ejecutable, funciona sin Node y sin red en tiempo de ejecucion, con tema claro y oscuro y CSP default-src self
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
