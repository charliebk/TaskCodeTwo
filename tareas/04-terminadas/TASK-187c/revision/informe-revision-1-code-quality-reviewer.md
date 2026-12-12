# Informe de revision — TASK-187c (ronda 1)

- Commit revisado: 248d71f1960479f889d8a13dcf3c37e7cfd1f139
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs:96 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs:105 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:109 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs:137 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:137 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Puerta: en un clon propio de la rama (HEAD 9a93791e, mismo codigo que 248d71f1), `cargo test -p tc2 --lib -- migrar desinstalar git i18n` = 98 ok, 0 fallos; `cargo test -p tc2 --test actualizar_proyecto` = 18 ok, 0 fallos.

### IMP-1 — `exclude_tareas` sin test que lo proteja (aplicar.rs:96)
`exclude_tareas = !esta_excluida(..)` decide si la vuelta atras borra la linea `/tareas/` de `info/exclude`. Mutacion en el clon: sustituirlo por `true` fijo (se lee la exclusion y se ignora). Resultado: las 18 pruebas de `actualizar_proyecto` y las 23 de `migrar` siguen en verde. `exclude_solo_si_la_anadio` prueba solo `vuelta_atras` con un marcador ya armado a mano, y `marcador_con_los_sha_y_paro` solo el caso "no estaba". Falta el caso "la persona ya tenia `/tareas/`": con la parte d la vuelta atras le borraria una linea que no puso (perdida de configuracion ajena). Pedir un test de CLI con `/tareas/` ya en `info/exclude` que compruebe `"exclude_tareas": false` en `previo.json` y que la linea sigue tras la vuelta atras.

### IMP-2 — vuelta atras parada tras un fallo: se pierde la causa y no se dice que hacer (aplicar.rs:101-110)
Caso `(Err(i), Err((paso, _)))`: el informe de la vuelta atras se descarta y solo sale el fallo original con `vuelta-atras=parada paso=<paso>`. Reproduccion (test temporal en el clon, borrado): `.git/refs/heads/taskcodetwo/tareas.lock` y `.git/packed-refs.lock` vacios, `actualizar --plan <h> --config <c>`. Salida real:
`actualizar error git=branch vuelta-atras=parada paso=ramas` + `git branch fallo: ... taskcodetwo/tareas.lock: File exists.`
Estado que queda: la rama `actualizar/formato-2` creada y el marcador. Nada nombra el motivo de la parada (`packed-refs.lock`), ni que hay una migracion a medias, ni el marcador, ni que hacer. Es la unica ruta con dos errores y no tiene test (el test del paro cubre solo `(Ok, Err)`). Lo minimo: llevar el diagnostico de la vuelta atras al informe (o a un segundo diagnostico) y decir que hay que resolverlo y volver a lanzar `--plan`/borrar a mano. Mismo problema, menor, en `(Ok, Err)` (salida real: `actualizar error vuelta-atras=parada paso=ramas` + el error crudo de git): no dice que la migracion queda a medias ni donde esta el marcador.

### MEN-1 — `parada` no informa del marcador (aplicar.rs:109)
Ver IMP-2: `parada` solo anade `vuelta-atras` y `paso`; convendria anadir `marcador=<ruta>` para que quien lo lea sepa que queda algo.

### MEN-2 — el mensaje de `migracion-a-medias` no es del todo cierto ni accionable (catalogo/actualizar.rs:137)
Dice «su vuelta atras se paro: borra a mano las ramas que nombra el marcador». (a) El marcador guarda SHA, no nombres de rama: hay que saber que son `actualizar/formato-2` y `taskcodetwo/tareas`. (b) Con un corte brusco (matar el proceso entre `fijar` y la vuelta atras) la vuelta atras no «se paro»: nunca se ejecuto. (c) No menciona la linea de `info/exclude`, la cache `subtree-cache` ni que se puede reintentar. Y `marcador-invalido` dice «no se ha tocado nada» sin decir que hacer con ese fichero. Se corrige con nombrar las dos ramas y los comandos (`git branch -D ...` con el SHA que pide el marcador, borrar la carpeta) o con la parte e.

### MEN-3 — borrar una carpeta tolerando que no exista, escrito dos veces (aplicar.rs:137 y marcador.rs `borrar_carpeta`)
`borrar_cache_subtree` y `marcador::borrar_carpeta` repiten `remove_dir_all` ignorando `NotFound` con su propio mapeo a `Informe`. Incoherencia concreta: si cambia el criterio (p. ej. reintentos en Windows ante antivirus, como hace `escritura::atomica`), hay que tocar los dos. Un helper comun en `escritura` o `git::rama` lo deja en uno. Ademas `marcador::error` y `git::rama::error_de_exclude` son el mismo cuerpo de dos lineas (`Informe::nuevo(op, Error).diagnostico(error_de_fichero(..))`); sin consecuencia demostrable. Los candidatos `Marcador` ~ `Ficha` y `orden_plan` ~ `orden_plan` son falsos positivos (tipos y dominios distintos).

### Comprobado sin hallazgo
- Cerrojo antes que marcador, marcador antes que `--plan`, segunda escritura antes de `fijar`, borrado de cache tras `construir` con exito, `rama-movida` sin borrar y `config-a-declarar`: cada uno tiene test; el orden marcador/`fijar` lo cubre `adelantar_falla_tras_formato_2`.
- La vuelta atras por CAS, la carpeta del marcador al final y la conservacion del marcador al parar funcionan en el clon (18 + 98 tests).
- Lo que queda si se corta a mitad: marcador (con SHA) y rama(s); el siguiente `--plan` se detiene con `migracion-a-medias` sin tocar nada (correcto para c; la reanudacion es la parte e). Los objetos sueltos del ensayo son un riesgo aceptado por el plan.

## Regla 4D

- Duplicacion: MEN-3 (menor)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (la mutacion de IMP-1 muestra una proteccion sin test, no un test que pase con el codigo roto)

## Lecturas fuera del contexto permitido

ninguna
