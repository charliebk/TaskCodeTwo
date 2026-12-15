# Peticion de brainstorm — TASK-196b, rol testing (ronda 1)

- Tarea: TASK-196b — token, secreto y lote E2E real (parte b de TASK-196)
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-15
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
Parte b del troceo de TASK-196 (Revision IA sin API de pago (subagente o suscripcion)), partes TASK-196a, TASK-196b en la rama feature/task-196-revision-ia-sin-api-de-pago-subagente-o.

Persona: `claude setup-token` y secreto en el entorno `revisor` del repo E2E; subir el SHA del llamador; lote de 2 tareas hasta `lote/<nombre>` con la evidencia del criterio 3. Depende de la parte a.
````

### Criterios de aceptacion

````
La persona ejecuta claude setup-token y CLAUDE_CODE_OAUTH_TOKEN queda en el entorno revisor de charliebk/taskcodetwo-e2e-github, sin ANTHROPIC_API_KEY (gh api .../environments/revisor/secrets)
Un lote de 2 tareas en el repo E2E integra en lote/<nombre> con 2 check-runs revision-ia success de la App 5846307, sin gasto de API, con la evidencia en el Resultado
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
