## Enfoque propuesto
Duracion estimada: 75 min (parte a del troceo; la tarea entera estimaba 115 min)
Senales: unos 6 ficheros de codigo (git/guardar.rs, ciclo/operacion.rs, ciclo/mod.rs, orden_pausa, i18n, tests), 3 capas (git, ciclo, CLI), 4 criterios mas un escritor de `## Coste` que no existe. Pasa de 60: se trocea (abajo).
Se extiende `tc2 pausa` (TASK-034), sin orden nueva (arquitectura): `guardar_todo` en git/guardar.rs → `push` → `Pausar` con nota y SHA → progreso sin cambios.
Despues, `reanudar`: transaccion, `git::reanudar` si falta worktree o rama, reintento del push, y muestra nota, fase y coste (arquitectura). El coste va a la parte b.
Dos roles por la regla del mayor: complejidad declarada media frente a heuristica trivial. Nada de esto se implementa antes de `taskctl approve`.

## Reutilizacion (Regla 4D)
- `guardar_paso` + `entradas_status` — git/guardar.rs:27, git/mod.rs:267 — commit con lista explicita (RF-23); ya rechaza marcas de conflicto (riesgos)
- `push` + `rama_de_tarea`/`es_protegida` — git/remoto.rs:384/407, git/mod.rs:185 — publica solo la rama de la tarea, sin force, nunca develop (arquitectura)
- `pausa_en`, `Pausar`, `motivo_valido`, `git::reanudar` — ciclo/mod.rs:309, ciclo/operacion.rs:40, git/rama.rs:391 — pausa de TASK-034 y validacion de la nota
- Nuevo: filtro de secretos y tamano en la lista de `guardar_todo` — buscado (grep secret/sensible/tamano_max), en tc2/src no hay nada; escritor de `## Coste` — real.rs solo lo lee (grep)

## Desacuerdos entre roles, y como se resuelven
- Untracked frente a RF-23 — arquitectura: `status --untracked-files=all` sin ignorados, por `guardar`, y las rutas sensibles se excluyen filtrando la lista / riesgos: nunca ignorados y fallar cerrado si una ruta casa con un patron de secreto o pasa de un tamano — gana riesgos — si se excluye en silencio, el worktree queda sucio (choca con el criterio 1) y lo excluido no se guarda; el push no tiene vuelta atras. Los patrones los fija una persona
- Orden de escrituras — arquitectura: commit local → push → fila, que se escribe aunque falle el push / riesgos: commit → push → fila con el SHA, porque «una fila sin push verificado engana al siguiente» — gana arquitectura en el orden — el criterio 3 obliga a guardar la pausa sin red. Se adopta lo que pide riesgos y arquitectura no discute: SHA en la fila y `reanudar` falla cerrado si origin no lo tiene
- Reintento del push — arquitectura: solo `pausa` repetida y `reanudar`, porque revisar todas las ramas cuesta O(ramas) / riesgos: las pendientes de estado no cubren el push de la rama, hace falta un mecanismo propio y comprobado; el criterio dice «la siguiente orden con red» — sin decidir — cambia el criterio 3: pasa a una persona
- Coste dentro de TASK-172 — arquitectura: fuera (tc2 no tiene ni escritor ni fuente; ADR F1-17 p.9) / riesgos: no se opone, pide registro idempotente — gana arquitectura, se confirma por grep — el criterio 2 queda partido entre a y b
- Status line sin red — arquitectura: «sin cambios» (calculo.rs:91, linea.rs:104) / riesgos: sospecha que `pausada` sale del estado publicado y sin red no se veria — sin decidir — lo zanja un test del plan, no el unificador

## Riesgos aceptados y que los contiene
- Secretos o basura en origin, sin borrado posible por la prohibicion de force — riesgos — se falla cerrado con patron, tamano e ignorados antes del commit
- Fila «pausada» sin el trabajo en origin; otra persona reanuda sin el commit — riesgos — SHA en la fila; `reanudar` falla cerrado si origin no lo contiene
- Estado roto (merge, rebase o cherry-pick a medias, HEAD suelto) — riesgos — se falla cerrado, nunca stash ni abort; `guardar` y `rama_de_tarea` ya lo frenan
- Ramas divergidas: el push de A queda rechazado y sin force — riesgos — si reanuda otra persona, se exige que no queden pausas pendientes; el rechazo se informa como dato que se puede perder
- Anotacion rota (nota con `|` o salto, binario viejo) — riesgos — `motivo_valido`, formato versionado, una pendiente ilegible falla ruidosa. El SHA agranda la anotacion: mismo control
- Coste contado dos veces — riesgos — parte b: registro idempotente por sesion
- Commits WIP en develop (GitLab con `squash: false`) y revision sobre otro SHA — riesgos — mensaje reconocible; pausar en revision: a decidir
- Sin cubrir: «el progreso en vivo y lo que estaba haciendo el agente» y «el paso» — ningun rol guarda el paso; arquitectura solo da la fase — se queda en la nota libre; si no basta, lo dice la persona
- Suposicion no verificada: `Cuerpo` reescribe `## Retomada` en `cambio_de_fase`; `resto` conserva los `|` de la nota; `push` devuelve Sinred en todos los caminos — arquitectura — mirar tarea/cuerpo.rs y remoto.rs:340-380
- Suposicion no verificada: los hooks de Git-Flow 0.16 pueden rechazar el commit; `reanudar` sin red da sin-cambios; `registrar-coste` es idempotente — riesgos — probarlo en repo temporal

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; el criterio 1 usa 3 por el filtro de secretos):
- C1: modificados + untracked → commit en rama, push a origin bare, worktree limpio; otra copia reanuda y los recupera — repo temporal (tests/ciclo.rs) — quitar los untracked de la lista o el push — arquitectura
- C1: ruta `.env`/ignorada/grande → falla cerrado, ni commit ni push ni fila — repo temporal — quitar el filtro — riesgos
- C1: origin sin el SHA de la fila → `reanudar` en otra copia falla cerrado — repo temporal — no comparar el SHA — riesgos
- C2: `pausa --nota` → `reanudar` muestra nota y fase, `estado` sin cambiar; una nota con `|` se rechaza — repo temporal — no escribir la nota o no validar — arquitectura y riesgos
- C2: anotacion antigua y nueva (nota y SHA) se leen con `desde_anotacion` — unitario en operacion.rs — romper la compatibilidad — riesgos
- C3: origin inaccesible → commit local, fila con SHA, linea `sinred`; `reanudar` con red publica — origin bare renombrado — quitar el reintento — arquitectura
- C4: status line «pausada» tras pausar sin red — progreso/linea — cambiar `en_pausa` por el estado publicado — riesgos (suposicion)

## Troceo
### Parte a: pausa con worktree, push, nota y reanudar
Objetivo: parar guarda el trabajo en la rama y lo publica, con nota y SHA, fallando cerrado ante secretos y estado roto; reanudar lo restaura.
Duracion estimada: 75 min
- [ ] Con cambios sin commitear, parar deja un commit de trabajo publicado en origin y el worktree limpio; reanudar en otra copia los recupera (test)
- [ ] Ignorados, patrones de secreto, tamano excesivo o estado roto hacen fallar cerrado sin commit, push ni fila (test)
- [ ] La fila lleva nota validada y SHA; `reanudar` muestra nota y fase, y falla cerrado si origin no tiene el SHA (test)
- [ ] Sin red guarda en local y avisa de que queda sin publicar; repetir `tc2 pausa` o `tc2 reanudar` con red publica el push pendiente (test)
- [ ] Reutiliza `Cuerpo::en_pausa` y `Pausar` sin duplicarlos; la status line muestra «pausada» (test)
### Parte b: coste al parar
Objetivo: operacion `RegistrarCoste` en la transaccion, con su fuente, y `pausa` la compone.
Duracion estimada: 40 min
- [ ] Parar registra el coste acumulado en `## Coste` y `reanudar` lo muestra (test)
- [ ] Repetir la pausa o volver a ejecutar la pendiente no duplica el coste (test)

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas por Carlos (2026-12-01): trocear en parte a (pausa con worktree, push, nota y reanudar) y parte b (coste); el push pendiente lo reintentan solo `tc2 pausa` y `tc2 reanudar` (se reescribe el criterio 3).
Decididas con la opcion recomendada (consigna de la cadena):
- Untracked: incluir los no ignorados y fallar cerrado ante patron de secreto o tamano excesivo, con la lista de patrones y el tope fijados en la parte a.
- Pausar en revision: avisar del SHA revisado (no invalidar la revision).

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-01: TASK-172a, TASK-172b, todas en la misma rama. Este plan es el de TASK-172a; las demas partes se planifican al empezarlas.
