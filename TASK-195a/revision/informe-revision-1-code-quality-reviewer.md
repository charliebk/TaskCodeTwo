# Informe de revision — TASK-195a (ronda 1)

- Commit revisado: 013bf6263707395e0ea7115809feae0539c2a454
- Revisor: code-quality-reviewer (agente independiente)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-3 | MENOR | corregido | crates/tc2/tests/referencia.rs (test nuevo) | implementacion |
| MEN-4 | MENOR | corregido | docs/guia.md y docs/guia.en.md (paso 5) | implementacion |
| MEN-5 | MENOR | corregido | docs/guia.md y docs/guia.en.md (tramo de finish) | implementacion |
| MEN-6 | MENOR | corregido | docs/guia.md y docs/guia.en.md (paso 1) | implementacion |
| MEN-7 | MENOR | corregido | docs/guia.md y docs/guia.en.md (compresion) | implementacion |

Comprobado contra el codigo, todo cierto:

- `identidad` en un terminal con `TC2_TOKEN_PERSONA` y en cache (`identidad.rs`, catalogo).
- `plan` sin cache da `identidad cache=falta` cuando lo lanza el agente (`identidad.rs:298`, `tests/identidad.rs:317`).
- `approve` firma con `gpg.format` y `user.signingkey` (`plan/mod.rs`, `catalogo/plan.rs:94`, `git.rs:66`, `git/estado.rs:483`).
- `finish` sin informe da `regla-4d-sin-informe` (`ciclo/operacion.rs:329-331`, `terminar/mod.rs:115`).
- `review` solo guarda un check terminado, asi que relanzarlo sin workflow no lo arregla.
- `guardar` admite varias rutas.
- El ancla existe (`docs/ci/revision-ia.md:103`).
- Las dos guias dicen lo mismo.

`cargo test -p tc2 --locked --test referencia`: 7 passed.

**MEN-3.** El test comprueba que `ci/revision-ia.md` existe, pero no que el ancla `#lo-que-hay-que-crear-la-persona` siga en el. Mutacion: el ancla rota en las dos guias deja el test en verde, 7 de 7.

**MEN-4 (no verificado).** El codigo no confirma «`review`, desde la carpeta de la tarea»: `review` rechaza con `sin-worktree` si no hay worktree, pero no exige estar dentro. Ademas «carpeta de la tarea» es ambiguo (`tareas/TASK-001/` frente al worktree).

**MEN-5.** El mismo `regla-4d-sin-informe` sale cuando el workflow existe y el check aun no ha terminado. En ese caso relanzar `review` si lo arregla, que es lo que dice el mensaje del producto (`catalogo/ciclo.rs:130`). La guia no lo distingue.

**MEN-6.** La cache de identidad caduca a los 7 dias (`identidad.rs:41`, `TTL_SEGUNDOS`), y despues sale `cache=caducada`. La guia no lo dice.

**MEN-7.** Al comprimir se perdio informacion:

- (a) «aqui, junto a el», que explicaba el `../resultado.md`;
- (b) «sin el plugin, las ordenes hacen lo mismo»;
- (c) el bloque `tc2 ayuda review`;
- (d) «es tu nombre en las tareas».

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-3

## Lecturas fuera del contexto permitido

- El codigo de `identidad`, `ciclo/operacion`, `terminar`, `plan`, `revision` y el catalogo, para contrastar cada afirmacion (lo pedia el encargo).
- `docs/ci/revision-ia.md`, `docs/referencia.md` y `tareas/04-terminadas/TASK-071b/tarea.md`.
