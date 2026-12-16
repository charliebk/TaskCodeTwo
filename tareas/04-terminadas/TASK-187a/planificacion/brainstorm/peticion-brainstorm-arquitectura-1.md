# Peticion de brainstorm — TASK-187, rol arquitectura (ronda 1)

- Tarea: TASK-187 — transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-11
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md`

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

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque
- Piezas y limites
- Orden de construccion
- Alternativa descartada
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
