# Brainstorm — TASK-212c, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a93a765c110c30e1b

## Comprobabilidad del enfoque
Sin enfoque previo (la salida de arquitectura en `salida-brainstorm-arquitectura-1.md` sigue vacía). Lo que piden los criterios sí se puede demostrar desde fuera: código de salida, la línea `perdidos=N` con sus recuentos y `TASK-NNN#campo` por stdout/stderr, y que no se escribe nada (refs y bytes del clon). Todo eso se comprueba contra git real con `Fixture`, `repo_aplicable` y `publicada` (`tests/actualizar_proyecto.rs:1037`, `:1224`).

## Pruebas que hacen falta
- Tercer test de C1 completo: tras el verde de `legado_en_el_mismo_commit_byte_a_byte`, `--informe` sale con 0, da `perdidos=0` y muestra recuentos del origen contados a mano (2 tareas, N campos, 14 ficheros). Recurso: git real y la rama `taskcodetwo/tareas` publicada. Se pone rojo si los recuentos salen del destino o del catálogo `legado::FILAS` en vez de los bytes del origen, o si se quita una ruta de la copia.
- Solo lee: `instantanea(repo)` y `for-each-ref` dan lo mismo antes y después, y no aparece `.git/taskcodetwo/actualizar/` (el patrón de `plan_sin_escribir`, `:803`). Recurso: el clon real. Se pone rojo si `--informe` toma el cerrojo, monta el worktree o escribe el marcador.
- C2 con el interruptor que suelta un campo: `--plan` con la variable de entorno y `--informe` sin ella. Resultado: código distinto de 0, `perdidos=1` y `TASK-002#<campo>` exacto. Recurso: el mismo fixture. Se pone rojo si `--informe` imprime siempre 0 o si sale con 0 aunque haya pérdidas.
- C2 con el interruptor que altera un valor sin quitar la clave: `perdidos=1` con el mismo formato. Se pone rojo si el comparador solo mira si la clave está, o si normaliza de más (trim, comillas, `null`/`~`).
- La pérdida se mete a mano en la rama ya escrita (amend en un worktree, como hace `criterio_rojo_vuelve_atras`, `:1748`), quitando una clave de `legado:` y un fichero de `legado/`. Resultado: `perdidos=2`, con los dos nombrados. Es la ÚNICA prueba que se pone roja si el informe recalcula el destino con el convertidor en vez de leerlo con git: el interruptor no lo distingue, porque recalcular también suelta el campo.
- Parada con motivo: con una base sin `tareas/` de la 0.16 ni `.taskcode/config.yml`, `--informe` sale distinto de 0 con un motivo fijo y sin la línea `perdidos=0`. Recurso: git real. Se pone rojo si se acepta una base vacía como verde.

## Lo que se rompe de lo existente
- `migrar.rs::tests::deshacer_excluyente` (`:1197`): se amplía con las combinaciones `--informe` + `--plan/--simular/--deshacer`, que dan `uso`. Es legítimo porque nace un cuarto modo excluyente y no se relaja ninguna expectativa.
- `legado_en_el_mismo_commit_byte_a_byte` (`:1305`): gana la cola de `--informe`, que es justo lo que TASK-212b dejó fuera a propósito.
- `CLAVES_VERDE` (`:1217`) y las líneas `uso motivo=sin-simular` (`actualizar_cli.rs:241`, `actualizar_proyecto.rs:254`) no deberían cambiar. Si cambian, es una regresión de `--plan`, no un ajuste.

## No cubierto a propósito
- La copia de Topoplanet (1200 tareas): es evidencia fuera de la suite y le toca a TASK-212d; dentro de la suite cuesta demasiado.
- Nombres no UTF-8 en `.git/taskcode/` y `cadena.lock`: son pendientes declarados de TASK-212b; no se tapan aquí.
- La lentitud de `--informe` con muchas tareas: no es de este rol.

## Coste de mantenimiento
El interruptor es una variable de entorno leída en producción (riesgo de disfraz 4D): tiene que vivir en un solo sitio y del lado de la escritura, nunca en el camino del informe. Cada test de git real vuelve a publicar con `repo_aplicable` y un bare, varios segundos por test; con seis tests así la suite rápida se nota.

## Desacuerdos previstos
- Con arquitectura, sobre dónde va el interruptor: tiene que estar en la conversión de `--plan`, no en la lectura del informe. Si está en el informe, la prueba se comprueba a sí misma y no vale. Y tiene que tocar un campo que NO esté en `Foto` (`criterio.rs:87-93`: titulo, estado, dependencias, sprint, etiquetas). Si no, el criterio de `--plan` lo rechaza con `motivo=criterio` y hace vuelta atrás, y `--informe` nunca llega a ejecutarse.
- Con arquitectura y riesgos, sobre si basta el interruptor: no basta. Sin la prueba del amend a mano, «leído con git, no recalculado» queda sin demostrar. Mantengo las dos pruebas aunque pase del presupuesto de 3 por criterio.
- Con riesgos: cada normalización que se acepte (CRLF, `null`/`~`) tiene que llevar su caso en la prueba de valor alterado. Una normalización sin test es un agujero.

## Suposiciones no verificadas
- Cómo encuentra `Modo::Informe { desde }` la base y la rama de estado (marcador `previo.json`, `--desde <sha>` o refs): hay que mirarlo en el enfoque de arquitectura.
- El formato de la línea de un fichero perdido (`TASK-NNN#campo` solo nombra campos): hay que fijarlo en el plan antes de escribir los asertos.
- El código de salida de `perdidos>0` y el de la parada (¿3, `rechazada`?): hay que verlo en `contrato::Resultado`.
- Que `correr(..., f.entorno(), ...)` deja añadir la variable del interruptor al proceso hijo: hay que mirar `tests/comun/mod.rs`.

Ficheros consultados: `crates/tc2/src/migrar/criterio.rs`, `crates/tc2/src/migrar.rs`, `crates/tc2/tests/actualizar_proyecto.rs`, `tareas/04-terminadas/TASK-212a/planificacion/plan-final.md`.
