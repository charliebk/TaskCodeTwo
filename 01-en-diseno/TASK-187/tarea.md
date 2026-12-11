---
id: TASK-187
titulo: "transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1184592
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-11
actualizado: 2026-12-11
dependencias: [TASK-186]
---
## Objetivo

Parte c del troceo de TASK-064b (decision de Carlos, 2026-12-11). migrar/aplicar.rs aplica el plan en local con un diario de deshacer: marcador, historia (TASK-186), switch a actualizar/formato-2 y montaje de tareas/. Decisiones de Carlos en el plan-final de TASK-064b: hash de --plan sin estado_real; codigos del contrato (Rechazada con motivo); marcador rico con vuelta atras al entrar; worktree remove sin --force. Todavia sin push ni --deshacer.

## Criterios de aceptacion
- [ ] Sin escribir nada salen Rechazada (3) con motivo=plan-distinto si el --plan no es el recalculado (el hash no incluye el marcador ni la rama), motivo=hueco-bloqueante con un hueco que bloquea y motivo=precondicion con una tarea a medias, el arbol sucio, un ID repetido, ficheros ignorados o no versionados dentro de tareas/ (nombrandolos) o HEAD desacoplado (decision de Carlos, 2026-12-11).
- [ ] Con el cerrojo de aplicar tomado antes de leer el marcador, escribe en orden el marcador (version, rama y SHA previos, si anade /tareas/ a .git/info/exclude; escritura atomica), la historia de TASK-186, una segunda escritura del marcador con los SHA de las ramas creadas, el switch y el montaje de tareas/ con el cerrojo ya tomado (montar_bajo); un resultado que no es exito cuenta como fallo.
- [ ] Un fallo en cualquier paso lanza la vuelta atras: quita el worktree sin --force, vuelve a la rama previa sin moverla, borra las ramas creadas solo por CAS con los SHA del marcador (si una punta ya no coincide, rechaza sin borrar), quita la linea de exclude si la anadio y borra la cache de subtree y .git/taskcodetwo/actualizar/ al final. Si un paso de la vuelta atras falla, para ahi y conserva el marcador. Con exito quedan 0 refs nuevas, git status limpio y el mismo plan (decision de Carlos, 2026-12-11).
- [ ] Antes del switch, si HEAD ya no es el SHA del marcador, aborta con la vuelta atras sin tocar la rama de la persona.
- [ ] El marcador se lee y clasifica antes de validar --plan, recalculando sobre el SHA del marcador y no sobre HEAD: una migracion a medias reanudable (la raiz de taskcodetwo/tareas, el split, tiene el arbol de tareas/ en la base) se reanuda sin volver a llamar a construir y sin duplicarse; una migracion completa queda terminada y nunca se deshace; un marcador no reanudable lanza la vuelta atras al entrar (decision de Carlos, 2026-12-11).
- [ ] Desde un worktree enlazado sale rechazada motivo=worktree-enlazado antes de planificar (MEN-4 de F9-1).
- [ ] El `switch` no crea una rama local desde el remoto (MEN-2 de la ronda 1 de TASK-064b): o la forma del puerto lleva `--no-guess`, o se comprueba antes que la rama es local.
- [ ] Un test con un repo real borra `actualizar/formato-2` con `borrar_rama(RamaPropia::Formato2, ..)` y comprueba que `taskcodetwo/tareas` sigue (MEN-3 de la ronda 1 de TASK-064b).
- [ ] Una base con un submodulo (gitlink 160000) planifica y migra: `planificar` no lo lee como blob y la rama actualizar/formato-2 conserva el gitlink (IMP-3 de la ronda 1 de TASK-186).
- [ ] Tambien con exito se borra .git/subtree-cache tras el split, y un fallo de adelantar despues de crear actualizar/formato-2 la quita con la vuelta atras (MEN-2 y MEN-3 de la ronda 1 de TASK-186).
- [ ] Una ruta UTF-8 valida con un U+FFFD literal no sale rechazada motivo=ruta-no-utf8: entradas_de_arbol comprueba los bytes crudos de ls-tree -z y no el texto con perdida (R2-1 de la ronda 2 de TASK-186).
- [ ] El ADR F1-12 anota el marcador rico en el punto 4 y que el codigo 5 del punto 8 pasa a Rechazada con motivo=hueco-bloqueante.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-11T15:12:58Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-11T15:18:55Z | diseno | agente:aada86e502195c449,a6d644b6ed55943af,a33939edf46d4f17a | 54 | 174388 | 976571 | 33579 | 45 | 1184592 | - | - |
