# Peticion de brainstorm — TASK-252, rol riesgos (ronda 1)

- Tarea: TASK-252 — operacion CambiarDependencias en la rama de estado \(parte b de TASK-250\)
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcode-plugin:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-252 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
Operacion de estado que cambia las dependencias de una tarea planificada o en diseno, con todas las validaciones sobre el estado fresco dentro de aplicar, para la orden tc2 dependencias (TASK-252).
````

### Criterios de aceptacion

````
CambiarDependencias quita y pone dependencias de una tarea planificada o en diseno con plan sin aprobar en un solo commit de la rama de estado que reescribe solo dependencias y actualizado del tarea.md y actualiza el ROADMAP; si no cambia nada da sin-cambios sin commit
Rechaza con motivo y sin escribir: tarea en curso, terminada o descartada, plan ya aprobado, dependencia inexistente o con forma invalida y cambio que crea un ciclo que pasa por la tarea (autodependencia incluida); un ciclo ajeno no la bloquea y poner una descartada solo avisa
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
