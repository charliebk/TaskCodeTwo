# Informe de revision — TASK-200b (ronda 2)

- Commit revisado: 4181107af720c77424a5b63ed63b0d32e93c3b85
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | plan |
| MEN-4 | MENOR | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| IMP-4 | IMPORTANTE | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs | implementacion |
| MEN-6 | MENOR | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |

- IMP-1, IMP-2 y MEN-4 verificados (quitar la regla de «contenido» -> el `--plan` final no sale 0).
- IMP-4 (abierto por la correccion; el revisor lo llamo IMP-3): `ESTADO_REMOTO_DIVERGE` tambien sale en `--plan` y dice «integra origin/{rama} en la local y repite --plan», pero `--plan` publica el SHA del marcador: integrar no cambia nada y la persona entra en un bucle (reproducido: misma salida tras fetch e integracion).
- MEN-6: la asercion `!diag.contains("borra esa rama")` es vacua (ningun texto contiene esa frase).
- Nota: `MARCADOR_INVALIDO` y `DESHACER_A_MANO` (previos, no de esta ronda) proponen borrar la rama de estado en algun caso; `MARCADOR_INVALIDO` tambien sale desde `--deshacer`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-6

## Reproduccion

Clon propio en 839bc861: `--test actualizar_proyecto` 34 ok; mutacion de IMP-2 en rojo; IMP-4 reproducido.

## Lecturas fuera del contexto permitido

- `migrar/marcador.rs`, `migrar/aplicar.rs` (`a_mano`), greps en `git/rama.rs` y `catalogo/git.rs`, informe de la ronda 1.
