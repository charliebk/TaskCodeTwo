# Informe de revision — TASK-177 (ronda 1)

- Commit revisado: 57021fdaf24ad7362655526b944d564df34d0b69
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/regla4d/auditoria.rs:122 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/regla4d/auditoria.rs:122 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/i18n/catalogo/hallazgos.rs:20 | implementacion |

Veredicto del revisor: aprobada-con-correcciones.

**IMP-1: una fila nueva que cita dos IDs anteriores solo empareja uno.** El bucle de citas paraba en el primer acierto. En el par real, `4D-80` («Casos A5-11 y A5-12, abiertos») dejaba A5-12 como cerrado; `4D-31` cita A7-04 y A8-18. Reproduccion minima: anterior con A5-11 y A5-12, nueva con una sola fila que cita los dos: `cerrados=1 abiertos=1`.

**MEN-1: las cifras por D mezclan la D anterior y la nueva.** `cerrados` va por la D de la anterior y `abiertos` y `nuevos` por la de la nueva; si un hallazgo cambia de D, `cerrados + abiertos` por D no cuadra con la anterior. Conviene dejarlo escrito.

**MEN-2: `AUDITORIA_SIN_TABLA` mezcla tildes** («línea» con tilde, «auditoria» sin ella). No es regresion: el catalogo mezcla los dos estilos.

Comprobaciones del revisor:
- La referencia regenerada coincide con la commiteada (6/6, y tambien sin la variable).
- El texto de uso y `AUDITORIA_SIN_TABLA` son correctos en es y en.
- `uso motivo=sin-auditorias`.
- Con las auditorias reales: 116 y 114 filas, contadas aparte con un script; los totales cuadran.
- Comparar una auditoria consigo misma da 0/0/116, y `docs/BOARD.md` da `sin-tabla`.

## Regla 4D

- Duplicacion: cumple (el candidato entre dos tests de solo asertos es un falso positivo)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/regla4d/auditoria.rs`, las dos auditorias de `docs/` y `crates/tc2/tests/hallazgos.rs`: para entender y reproducir IMP-1.

## Estado de los hallazgos

- IMP-1, corregido en 3927b9b3: una fila nueva deja abiertos todos los anteriores que cita. `abiertos` cuenta los anteriores que siguen, asi que `cerrados + abiertos` es el total de la anterior. Lo prueba `una_fila_que_cita_dos_ids_los_deja_abiertos`, con el caso de `4D-80`. Mueren los mutantes de una sola cita por fila y de abiertos en la D anterior. Con las auditorias reales pasa de 65 cerrados y 51 abiertos a 63 y 53: A5-12 y A8-18 siguen.
- MEN-1, corregido en 3927b9b3: el doc de `comparar` lo deja escrito. `abiertos` va en la D de la fila nueva, que recoge el hallazgo, y por D solo cuadra si ninguno cambia de D.
- MEN-2, aceptado: «línea» es literal, porque es la cabecera de columna `fichero:línea` que se busca en la tabla; el resto del texto sigue el estilo sin tildes del catalogo.
