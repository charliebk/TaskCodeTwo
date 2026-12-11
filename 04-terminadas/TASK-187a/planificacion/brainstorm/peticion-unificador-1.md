# Peticion al unificador — TASK-187 (ronda 1)

- Tarea: TASK-187 — transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-11
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - palabra_alto_riesgo: migracion (+2)
  - dependencias: 1 dependencias (TASK-186) (+1)
  - criterios_aceptacion: 12 criterios (umbral: 5) (+1)

Los dos niveles coinciden. Se lanzan 2 roles.

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Desacuerdos entre roles, y como se resuelven: quien propone que, cual gana y por que.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
Parte c del troceo de TASK-064b (decision de Carlos, 2026-12-11). migrar/aplicar.rs aplica el plan en local con un diario de deshacer: marcador, historia (TASK-186), switch a actualizar/formato-2 y montaje de tareas/. Decisiones de Carlos en el plan-final de TASK-064b: hash de --plan sin estado_real; codigos del contrato (Rechazada con motivo); marcador rico con vuelta atras al entrar; worktree remove sin --force. Todavia sin push ni --deshacer.
````

### Criterios de aceptacion

````
Sin escribir nada salen Rechazada (3) con motivo=plan-distinto si el --plan no es el recalculado (el hash no incluye el marcador ni la rama), motivo=hueco-bloqueante con un hueco que bloquea y motivo=precondicion con una tarea a medias, el arbol sucio o un ID repetido.
Escribe en orden el marcador (rama y SHA previos, SHA previo de taskcodetwo/tareas o ausente, si anade /tareas/ a .git/info/exclude), la historia de TASK-186, la rama actualizar/formato-2 y el switch; despues monta tareas/ con estado::montaje::montar con el cerrojo de aplicar, y un resultado que no es exito cuenta como fallo.
Un fallo en cualquier paso lanza la vuelta atras: quita el worktree sin --force, vuelve a la rama previa sin moverla, borra solo las ramas que no existian, devuelve taskcodetwo/tareas a su SHA previo si existia, quita la linea de exclude si la anadio y borra la cache de subtree y .git/taskcodetwo/actualizar/ al final. Quedan 0 refs nuevas, git status limpio y el mismo plan.
Antes del switch, si HEAD ya no es el SHA del marcador, aborta con la vuelta atras sin tocar la rama de la persona.
Una migracion a medias reanudable (marcador mas rama de estado cuyo arbol es el de tareas/ en la base) se reanuda sin duplicarse; un marcador no reanudable lanza la vuelta atras al entrar.
Desde un worktree enlazado sale rechazada motivo=worktree-enlazado antes de planificar (MEN-4 de F9-1).
El `switch` no crea una rama local desde el remoto (MEN-2 de la ronda 1 de TASK-064b): o la forma del puerto lleva `--no-guess`, o se comprueba antes que la rama es local.
Un test con un repo real borra `actualizar/formato-2` con `borrar_rama(RamaPropia::Formato2, ..)` y comprueba que `taskcodetwo/tareas` sigue (MEN-3 de la ronda 1 de TASK-064b).
Una base con un submodulo (gitlink 160000) planifica y migra: `planificar` no lo lee como blob y la rama actualizar/formato-2 conserva el gitlink (IMP-3 de la ronda 1 de TASK-186).
Tambien con exito se borra .git/subtree-cache tras el split, y un fallo de adelantar despues de crear actualizar/formato-2 la quita con la vuelta atras (MEN-2 y MEN-3 de la ronda 1 de TASK-186).
Una ruta UTF-8 valida con un U+FFFD literal no sale rechazada motivo=ruta-no-utf8: entradas_de_arbol comprueba los bytes crudos de ls-tree -z y no el texto con perdida (R2-1 de la ronda 2 de TASK-186).
El ADR F1-12 anota el marcador rico en el punto 4 y que el codigo 5 del punto 8 pasa a Rechazada con motivo=hueco-bloqueante.
````
