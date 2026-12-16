# Informe de revision — TASK-187c (ronda 2)

- Commit revisado: ef36b839 (HEAD de la rama; incluye bc610900, posterior a la peticion)
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs:96 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs:105 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:113 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs:137 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:180 | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/src/migrar/aplicar.rs:168 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### Verificacion de la ronda 1

Tests ejecutados sobre ef36b839 en un clon propio:

- `cargo test -p tc2 --lib -- migrar progreso escritura i18n`: 66 ok, 0 fallos.
- `cargo test -p tc2 --test actualizar_proyecto`: 20 ok, 0 fallos (incluye `exclude_previo_no_se_toca` y `fallo_y_vuelta_atras_parada`, nuevos en esta ronda).

Mutaciones (cada una sobre el clon, restaurada con `git checkout`):

- IMP-1 (`exclude_tareas` fijo a `true`): `exclude_previo_no_se_toca` pasa a rojo. Corregido, con red.
- IMP-2, causa de la parada (`causa` quitada): `parada_con_su_causa` y `fallo_y_vuelta_atras_parada` en rojo. Corregido, con red.
- IMP-2, frase de deshacer a mano quitada de `parada`: `parada_con_su_causa` y `fallo_y_vuelta_atras_parada` en rojo. Corregido, con red.
- MEN-1 (`marcador=` quitado del informe de parada): `parada_con_su_causa` y `fallo_y_vuelta_atras_parada` en rojo. Corregido, con red.
- MEN-2 (texto de `migracion-a-medias`): cambio de texto, sin test que lo fije. Leido: nombra las dos ramas, el SHA del marcador, `info/exclude`, `subtree-cache`, la carpeta y `--simular`; es cierto y accionable. Corregido por lectura.
- MEN-3 (helper compartido `escritura::borrar_carpeta` y `si_existia`): quitar la tolerancia a `NotFound` deja en rojo 4 tests de lib (`ida_y_vuelta`, `anterior_y_fichero_a_medias`, `t6_leer_valida_y_tramo_sanea`, `exclude_solo_si_la_anadio`) y 4 de integracion. Corregido, con red. `progreso/fichero.rs` y `migrar/marcador.rs` ya usan el helper.

### Busqueda del fallo que abre la correccion

Se reviso el diff completo de `9a93791e..HEAD -- crates`, incluido bc610900.

#### MEN-4 — precedencia de errores en `hasta_fijar` sin test (aplicar.rs:168)

El cambio pasa de `borrar_cache_subtree(comun)?` seguido de `h?` a `let cache = borrar_cache_subtree(comun); let h = h?; cache?;`. Si fallan a la vez `construir` y el borrado de `subtree-cache`, el informe devuelto es el de `construir` y el error del borrado se descarta sin decir nada. La version anterior hacia lo contrario (gana el de la cache). No es perdida de datos ni corrupcion: `subtree-cache` es una cache. Pero es una decision nueva sin test: la mutacion que revierte el orden deja la suite en verde (`cargo test -p tc2 --lib migrar`: 24 ok; `--test actualizar_proyecto`: 20 ok).

Reproduccion: solo por lectura del codigo. No se ha forzado el doble fallo en ejecucion (habria que bloquear el borrado de la cache en Windows). Caso exacto a ejecutar si se quiere cerrar: un test en el que `construir` falle y `subtree-cache` no se pueda borrar, comprobando que el informe dice el fallo de cada uno, o una decision explicita de que solo sale el primero.

### Notas (fuera de la tabla)

- `crates/tc2/src/migrar/aplicar.rs` (`a_mano` usado desde `marcador::leer`): el texto de `MARCADOR_INVALIDO` pide tomar los SHA del marcador, que es justo el fichero que no se entiende. Sigue siendo accionable (el fichero se puede leer a mano y los nombres de rama son constantes), por eso no es hallazgo.
- `crates/tc2/src/desinstalar/mod.rs:425` (`no_existe` dentro de `aplicar`) repite la regla "borrar tolerando `NotFound`" de `escritura::si_existia`. Es codigo previo a esta rama y no esta en el diff de las correcciones, por lo que no se abre hallazgo. Mapea a `externo` en lugar de a `Informe`, asi que la unificacion no es trivial; queda como candidato para una tarea aparte.

## Regla 4D

- Duplicacion: cumple en el diff de las correcciones (MEN-3 resuelto; `escritura::si_existia` es el unico sitio de la regla en el diff). Nota: queda la copia previa de `desinstalar/mod.rs:425` (ver Notas).
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (las mutaciones de IMP-1, IMP-2, MEN-1 y MEN-3 pasan a rojo; no hay asercion vacia nueva)

## Lecturas fuera del contexto permitido

ninguna
