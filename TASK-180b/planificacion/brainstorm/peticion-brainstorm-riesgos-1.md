# Peticion de brainstorm — TASK-180b, rol riesgos (ronda 1)

- Tarea: TASK-180b — el check carril impone las puertas del carril \(parte b de TASK-180\)
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcode-plugin:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-180b brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
Parte b del troceo de TASK-180 (publicar el check carril en CI), partes TASK-180a, TASK-180b en la rama fix/task-180-publicar-el-check-carril-en-ci.

El workflow de la parte a deja de publicar verde sin mas: con el carril
efectivo, exige la aprobacion del plan en funcionalidad y riesgo alto
(minimo 2 personas en riesgo alto, D4a/D6a), `revision-ia` en hotfix y sale
en rojo con el motivo si falta alguna.

Nota de TASK-180a (decision de Carlos, 2026-12-09): TaskCodeTwo no llama aun al reutilizable `carril.yml`; su llamador `pull_request_target` (el de `docs/ci/carril.md`) va con la migracion de su `.taskcode/config.yml` a la 2.0, que hoy tc2 rechaza.

Aparcada por decision de Carlos (2026-12-09): pasa de la hora y abre dos decisiones de seguridad. Al retomarla:
- D6a (riesgo alto con 2 o mas personas: firmante del plan distinto del aprobador del PR) exige leer las reviews del PR con `pull-requests: read`, que el lint de lista blanca no admite hoy.
- El hotfix exige `revision-ia` en verde, que llega despues de `carril`: hay que relanzar `carril` al terminar `revision-ia` (p. ej. `workflow_run`), otro evento que el lint no admite.
- La aprobacion del plan por un firmante de la lista solo lee la rama de estado: se puede hacer sola, como primera parte.
````

### Criterios de aceptacion

````
el check carril sale en rojo en funcionalidad o riesgo alto sin la aprobacion del plan
el check carril sale en rojo en un hotfix sin revision-ia verde
con las puertas cumplidas el check carril sale en verde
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
