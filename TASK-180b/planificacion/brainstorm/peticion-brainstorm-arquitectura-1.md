# Peticion de brainstorm — TASK-180b, rol arquitectura (ronda 1)

- Tarea: TASK-180b — el check carril impone las puertas del carril \(parte b de TASK-180\)
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-180b brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
