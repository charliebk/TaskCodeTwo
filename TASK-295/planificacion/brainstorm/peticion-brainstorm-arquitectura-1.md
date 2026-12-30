# Peticion de brainstorm — TASK-295, rol arquitectura (ronda 1)

- Tarea: TASK-295 — ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-295 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Peticion de Carlos (2026-12-30): cuando trabaja con Claude Code en remote control desde el movil no esta delante del PC y no puede hacer el gesto de Windows Hello de --confirmar so. Decidir como confirmar approve y finish desde el movil sin rebajar RR-04 (el agente no aprueba ni cierra): comparar al menos la llave de acceso del movil como autenticador FIDO2 por QR/Bluetooth (hybrid de Windows Hello), una confirmacion firmada en el movil (app o pagina con WebAuthn) y una aprobacion por GitHub movil, con su amenaza (quien puede forzar el gesto), coste cero y lo que exige en la maquina.
````

### Criterios de aceptacion

````
ADR en docs/adr/ con las alternativas, su modelo de amenaza frente a RR-04 y la decision
PoC minima de la alternativa elegida medida en esta maquina con el movil de Carlos, o motivo para no hacerla
Tareas de implementacion dadas de alta con su orden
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
