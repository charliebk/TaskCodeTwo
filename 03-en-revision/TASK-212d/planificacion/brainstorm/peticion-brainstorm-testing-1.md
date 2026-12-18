# Peticion de brainstorm — TASK-212d, rol testing (ronda 1)

- Tarea: TASK-212d — recuperación (120 min) (parte d de TASK-212)
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-18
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
Parte d del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

`RecuperarLegado` por `transaccion`, con fusión, relectura, cerrojo y aborto si la ref cambió, más el ensayo en la copia de Topoplanet. Tests: los de C3.
````

### Criterios de aceptacion

````
En un proyecto ya migrado, `tc2 actualizar --desde <sha> --plan <hash>` anade bajo `legado:` solo las claves que faltan (fusion sobre el bloque leido, relectura antes del commit, un commit en `taskcodetwo/tareas` sin `--force`, aborto si la ref cambio) sin tocar el cuerpo posterior; repetirlo da 0 claves nuevas, con test de git real
Con una base equivocada (sin tareas 0.16) se para con motivo y no escribe, con test; en una copia de Topoplanet en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-212d` desde `80a9f67^1` da 1200 tareas y 2400 claves anadidas, anotado en el Resultado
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
