# Informe de revision — TASK-200b (ronda 1)

- Commit revisado: ccb9bb0265e5846ea8b2f6ea46977d39832ffa91
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | plan |
| MEN-1 | MENOR | aceptado | crates/tc2/src/migrar/deshacer.rs | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/migrar/deshacer.rs | plan |
| MEN-3 | MENOR | aceptado | crates/tc2/src/i18n/catalogo/actualizar.rs | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| MEN-5 | MENOR | aceptado | crates/tc2/tests/actualizar_proyecto.rs | implementacion |

- IMP-1: `RAMA_REMOTA_DIVERGE` aconseja «borra esa rama remota a mano» y con `--deshacer` se aplica a `taskcodetwo/tareas`, donde la divergencia es normal (otro clon empujo estado): borrarla destruye el estado de los companeros; ademas repetir no lo arregla.
- IMP-2: `--plan` despues de `--deshacer` sale `rechazada motivo=no-fast-forward rama=taskcodetwo/tareas` con el mismo consejo: el marcador conserva el `estado` viejo y `reintentar` publica una punta que ya es ancestro de origin. Reproducido.
- MEN-1: `tareas/` sin versionar: error crudo de git con «--force». Aceptado.
- MEN-2: repetir con el PR del revert ya mergeado vuelve a decir «falta abrir el PR». Aceptado: inocuo.
- MEN-3: `CONFLICTO_DESHACER` no dice que el estado queda sin congelar; `DESHACER_EXISTENTE` no menciona `origin/actualizar/deshacer`. Aceptado.
- MEN-4: rama `sin-rama-de-estado` inalcanzable en `congelar`, error sin diagnostico. Trivial: se corrige.
- MEN-5: el test principal arma mucho pero sus asertos discriminan; no comprueba que `develop` local no cambie. Aceptado.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (sin test de `--plan` tras `--deshacer`: IMP-2)

## Reproduccion

Clon propio en 1b61b0ee: `--test actualizar_proyecto` 33 ok. Mutacion propia: sin reutilizar la congelada -> rojo en `repetir_solo_republica`. Reproducidos IMP-2, MEN-1 y MEN-2 con tests temporales.

## Lecturas fuera del contexto permitido

- Codigo de `migrar/`, `git/`, `huella.rs`, `hallazgos/orden.rs`, catalogo y tests (la peticion solo listaba docs).
