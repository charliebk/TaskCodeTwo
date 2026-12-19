# Peticion al unificador — TASK-180b (ronda 1)

- Tarea: TASK-180b — el check carril impone las puertas del carril \(parte b de TASK-180\)
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-180b plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-180b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-180b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (5 puntos): **media**
- Senales encontradas:
  - palabra_alto_riesgo: migracion (+2)
  - palabra_alto_riesgo: seguridad (+2)
  - dependencias: 1 dependencias (TASK-180a) (+1)

Los dos niveles coinciden. Por complejidad se lanzan 2 roles.

Numero final con el carril `fix`: 2 roles (el carril y `politica_carriles` solo suben el numero).

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- `## Reutilizacion (Regla 4D)`: lo que ya existe y se reutiliza (fichero:linea y sus usos) y, si algo se crea nuevo, por que no sirve lo que hay. Busca todos los usos antes de proponer algo nuevo y no copies con pequenas diferencias. Sin esta seccion rellena, `tc2 approve` rechaza el plan.
- Los desacuerdos entre roles y como se resuelve cada uno.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `tc2 approve`.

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
