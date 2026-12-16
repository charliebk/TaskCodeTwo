# Peticion de brainstorm — TASK-209, rol testing (ronda 1)

- Tarea: TASK-209 — Revision local y cierre sin puertas
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-16
- Rol: `brainstorm-testing` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-testing-1.md`

## Tu pregunta

> ¿Como se demuestra que esto funciona, y como envejece?

## Que miras

- Que es observable desde fuera, y contra que recurso real se comprueba.
- Para cada prueba propuesta, LA MUTACION DEL CODIGO FUENTE QUE LA PONDRIA ROJA. Si no sabes decirla, esa prueba no vale.
- Que pruebas ya existentes cambian de expectativa y cuales siguen valiendo de red de regresion.
- Como envejece: que se rompe dentro de seis meses cuando alguien extienda esto.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Por donde se rompe en produccion (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

## Enunciado de la tarea

### Objetivo

````
Parada tras la TASK-069a (decision de Carlos, 2026-12-16): con el codigo de hoy `tc2` no puede cerrar ninguna tarea en un repo privado de cuenta gratuita, el caso de Topoplanet (D2a de F1-5: sin rulesets ni entorno `revisor`, sin revision IA en CI). `finish` rechaza con `regla-4d-sin-informe` sin un `revision-ia-<sha12>.json` en la rama de estado (`ciclo/operacion.rs:328-343`), que solo guarda `review` al leer el check del PR (`revision/mod.rs:395-404`); sin `plataforma.revisor_id`, `review` da `sin-revisor`, `auto` se para (`auto/mod.rs:402`) y `finish` sale `puertas-sin-origen` antes de mirar si la persona ya mergeo (`terminar/mod.rs:274-288`, `plataforma/puertas.rs:301-323`). Hace falta el modo sin puertas que promete F1-10 (paradas locales): `review` guarda un informe local validado (`tc2 hallazgos validar/veredicto`) por el mismo `GuardarRevision`, y `finish` cierra cuando la persona ya mergeo el PR. Absorbe TASK-206 (finish sin salida tras mergear el PR a mano en el E2E) y el criterio de TASK-198 «finish sin workflow de revision IA no debe mandar relanzar review». Desbloquea el piloto de Topoplanet (TASK-069b).
````

### Criterios de aceptacion

````
En un repo sin `plataforma.revisor_id` ni workflow de revision IA, `tc2 review` guarda un informe de revision local validado en la rama de estado y `tc2 auto` no se para con `sin-revisor`; test con el doble de la plataforma
`tc2 finish` cierra la tarea cuando su PR ya esta mergeado por la persona (con informe local o con el check `revision-ia` leido del PR mergeado, caso de TASK-206), sin `puertas-sin-origen` en un repo sin puertas, y el mensaje dice lo que paso en vez de mandar a un bucle; test
`regla-4d-sin-informe` distingue repo sin workflow de revision IA (manda a la revision local y a docs/ci/revision-ia.md) de check sin terminar (relanzar review), con test
docs/guia.md y docs/guia.en.md explican el modo sin puertas y dejan de decir que un merge a mano deja la tarea sin cerrar, con el test de referencia.rs ajustado
````

## Como entregas

Escribe en `salida-brainstorm-testing-1.md`, con estas secciones y en este orden:

- Comprobabilidad del enfoque
- Pruebas que hacen falta
- Lo que se rompe de lo existente
- No cubierto a proposito
- Coste de mantenimiento
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**, **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
