# Peticion de brainstorm — TASK-295, rol riesgos (ronda 1)

- Tarea: TASK-295 — ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcodetwo:brainstorm-riesgos` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-295 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

## Tu pregunta

> ¿Por donde se rompe esto?

## Que miras

- Bordes y estados intermedios: que queda a medias si el proceso muere a mitad.
- Fallos parciales y concurrencia: dos ejecuciones, un recurso ocupado, un permiso denegado.
- Compatibilidad hacia atras con los datos y ficheros que YA existen.
- La vuelta atras: si esto sale mal, como se deshace y que queda inservible.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Que aserciones escribir (es del rol de testing).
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

Escribe en `salida-brainstorm-riesgos-1.md`, con estas secciones y en este orden:

- Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno
- Estados intermedios y fallos parciales
- Compatibilidad hacia atras
- Vuelta atras
- El riesgo que mas te preocupa (UNO solo)

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
