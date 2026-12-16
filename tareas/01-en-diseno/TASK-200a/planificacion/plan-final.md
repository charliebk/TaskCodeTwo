# Plan — TASK-200: tc2 actualizar --deshacer: revert por PR y congelacion (parte c de TASK-064c)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 55 min (parte a del troceo; la tarea entera estimaba 150 min)

Senales: 4 criterios; 1 fichero nuevo (`crates/tc2/src/migrar/deshacer.rs`); 5 existentes: `migrar.rs` (`Modo`, `leer_opciones`, `orden`, extraccion de `preparar_aplicacion`), `migrar/aplicar.rs` (`desmontar`, `publicar_ramas`, `esperando_pr`), `huella.rs`, `i18n/catalogo/actualizar.rs` (textos nuevos y `USO_ACTUALIZAR`, que obliga a regenerar `docs/referencia*.md`), y `tests/actualizar_proyecto.rs` con un merge simulado en un segundo clon. Precedentes: TASK-064c estimo 95 y llevo 126; TASK-199 estimo 85 y llevo 183 (tres rondas); TASK-064b 50 frente a 176; TASK-187e 70 frente a 124. Pasa de 60: troceo en la decision 1.

Como encaja (verificado en develop):
- `--deshacer` no pasa por `preparar_aplicacion` (`migrar.rs:844`): con `Terminada` reintenta el push y con `NoReanudable` deshace la migracion, y las dos cosas incumplen «no toca nada». Su primera mitad (principal, rechazo `worktree-enlazado`, `dir_comun`, cerrojo sin espera; lineas 845-864) sale a `abrir_clon(g, dir) -> Result<(PathBuf, PathBuf, Cerrojo), Informe>`, que usan `preparar_aplicacion` y `deshacer`.
- `orden` (`migrar.rs:730`) decide por `Modo::Deshacer` antes de `planificar`. `leer_opciones` anade `"--deshacer" if o.modo.is_none()`; la exclusion con `--simular` y `--plan` sale sola (`_ => uso()`); con `--inventario` o `--config`, `uso`.
- `deshacer.rs` en dos fases; ninguna ref se escribe antes de acabar la primera:
  1. Lectura y objetos: `marcador::leer` con `completa: true` (si no, `rechazada`). `localizar_merge`: `git log --first-parent --merges --format=%H %P <punta> ^<m.sha>` sobre `refs/remotes/origin/<m.rama>` y despues `refs/heads/<m.rama>`; el merge cuyo segundo padre es `m.formato2` (`^<m.sha>` acota el recorrido). Squash o rebase sin segundo padre: `rechazada motivo=sin-merge`. `revertir`: `merge-tree --write-tree --merge-base=<M> <punta> <M^1>` con `correr` y el codigo de salida como `hallazgos/orden.rs:669-689` (1 = `conflicto` sin escribir nada); `commit-tree <arbol> -p <punta>` con el trailer `Deshace: <M>` (semantica de `git revert -m 1`). Congelacion: `commit-tree <arbol de la punta de taskcodetwo/tareas> -p <esa punta>` con `Congelada-por:` (`construir_commit` no sirve: con el mismo arbol devuelve `None`, `git/estado.rs:552`).
  2. Refs: `git branch actualizar/deshacer <revert>` sin `-f`; `estado::adelantar(congelada)` solo fast-forward; `publicar_ramas(g, principal, &[(estado, congelada), (actualizar/deshacer, revert)])`; `desmontar(g, principal, m)`; salida `esperando motivo=pr rama=actualizar/deshacer base=<m.rama>` (7) con las ordenes de `gh` y `glab`.
- Repetir `--deshacer` se deduce de las refs: si `actualizar/deshacer` ya lleva `Deshace: <M>` y la punta de estado `Congelada-por:`, solo se republica.

Orden de construccion:
1. `desmontar` sale de `vuelta_atras` (`aplicar.rs:506-522`), misma firma de error; extraccion pura.
2. `abrir_clon` sale de `preparar_aplicacion`; extraccion pura.
3. `Modo::Deshacer`, `deshacer.rs` fase 1 y rechazos (`sin-migracion`, `sin-merge`), test de C1.
4. Revert, `actualizar/deshacer`, publicacion y salida de PR (C2); antes, `publicar_ramas` recibe la orden a repetir.
5. Congelacion con `adelantar` y su push, `desmontar` al final (C3, C4); `USO_ACTUALIZAR` y `docs/referencia*.md`.

## Reutilizacion (Regla 4D)

Se reutiliza:
- `aplicar::publicar_ramas` (`aplicar.rs:282`), con un parametro `orden: &str` y `{orden}` en `REF_OCUPADA`, `RAMA_REMOTA_DIVERGE` y `PUBLICACION_A_MEDIAS` (hoy dicen «repite --plan» y «la migracion queda puesta», falso para `--deshacer`), en vez de copiar el helper.
- `aplicar::esperando_pr` (`aplicar.rs:329`) generalizado a `pr_pendiente(rama, base, texto)`: `ESPERANDO_PR` para el verde y `DESHACER_PR` nuevo; las ordenes de `gh`/`glab` en un unico sitio.
- `estado::adelantar` (`estado/transaccion.rs:602`); precedente en `historia::fijar` (`historia.rs:335`).
- `git::{commit_de, rama_actual, exigir, correr, worktrees, quitar_en, objeto_de}`, `Subcomando::{Log, MergeTree, CommitTree, Branch}`; `merge-tree` con codigo 1 en `hallazgos/orden.rs:669`; `--write-tree` en `lote/primer_padre.rs:85`. El puerto deja pasar `--merge-base=` (`puerto.rs:863`).
- `marcador::{leer, ruta}`, `Marcador.{rama, sha, formato2, estado, completa}`, `con_remoto` (`migrar.rs:937`), `cambiar`, `a_mano`, `parada`.
- Tests: `repo_aplicable`, `bare`, `publicada`, `correr`, `Fixture::crudo`; `historia::tests::{repo_016, preparar}`, `aplicar::tests::fijado`.

Se crea nuevo:
- `migrar/deshacer.rs`: el puerto no tiene `Revert`; `aplicar.rs` pasa de 800 lineas con otro ciclo de vida; nada localiza un merge por su segundo padre (`primer_padre.rs` usa otra regla).
- `desmontar` y `abrir_clon` (extracciones).
- `RAMA_DESHACER` en `huella.rs` junto a `RAMA_FORMATO_2`, no en `RamaPropia` (lista de ramas que `borrar_rama` puede borrar, `puerto.rs:140`; `actualizar/deshacer` no se borra nunca, F1-5).
- Textos `SIN_MIGRACION`, `SIN_MERGE`, `CONFLICTO_DESHACER`, `DESHACER_PR` (es/en).

Alternativas descartadas:
- Revert con base `m.formato2` y otro lado `m.sha` (plan de TASK-064c): si el merge resolvio algo o `develop` avanzo antes del merge, no deshace lo que el merge metio. Con `M` y `M^1` es `git revert -m 1`.
- Pasar por `preparar_aplicacion` con un indicador: mezcla ciclos de vida y `Terminada` reintentaria el push antes de deshacer.

## Lo que el rol no cubrio

- Dominio: que significa «congelada» para el resto de `tc2` (este plan solo escribe el commit); valor del trailer; si el revert devuelve las carpetas de `tareas/` de la base y no las que la 2.0 movio despues (C3 de TASK-064c).
- Riesgos: corte entre los dos push; `desmontar` con el worktree de `tareas/` sucio (`quitar_en` sin forzar); punta de estado remota por delante de la local.
- C3, «for-each-ref solo anade refs»: `origin/taskcodetwo/tareas` cambia de valor y `adelantar` crea y borra una ref temporal; se lee como «ninguna ref desaparece».
- Pruebas sin revision independiente de cobertura.

## Riesgos aceptados y que los contiene

- Squash o rebase no se reconoce: `rechazada motivo=sin-merge` sin escribir nada (decision 3).
- `merge-tree` con conflicto: `rechazada motivo=conflicto` sin escribir ninguna ref (la fase 1 acaba antes de la 2).
- Punta de estado remota por delante: `publicar_ramas` sale `no-fast-forward` sin forzar; `git fetch` y repetir `--deshacer` (idempotente por refs).
- Corte entre los dos push: refs locales ya escritas; repetir republica lo que falta.
- `origin/<m.rama>` desactualizado: `sin-merge` con un diagnostico que pide `git fetch`; `tc2` no hace `fetch` (decision 2).

## Plan de pruebas

- C1: `migrar::tests::deshacer_excluyente` (unidad; `--deshacer` con `--plan`, `--simular` y `--config` sale `uso`; mutacion: quitar la guarda `o.modo.is_none()`). `deshacer::tests::sin_marcador_completo_no_toca_nada` (sin marcador y con `completa: false`: `rechazada motivo=sin-migracion`, refs, `status` y marcador iguales; mutaciones: no comprobar `completa`; pasar por `preparar_aplicacion`). `actualizar_proyecto::deshacer_sin_merge_no_toca_nada` (squash en un segundo clon: `sin-merge`, `for-each-ref` igual en clon y bare; mutacion: aceptar el primer merge sin mirar el segundo padre).
- C2: `actualizar_proyecto::deshacer_revierte_y_congela_sin_borrar`: verde con `publicada`; un segundo clon del bare hace `merge --no-ff origin/actualizar/formato-2` en `develop` y lo empuja; el clon hace `fetch` y lanza `--deshacer`: 7 con `rama=actualizar/deshacer base=develop` y las ordenes de `gh` y `glab`; el arbol de `actualizar/deshacer` en el bare es igual al de `git revert -m 1 --no-commit M` + `write-tree` en el segundo clon y tiene `tareas/` y la config 0.16; HEAD, indice y arbol de trabajo del segundo clon sin cambios. Mutaciones: base `m.formato2` con `m.sha` (rojo con un commit en `develop` antes del merge); `-p` con `M`; `develop` local en vez de `origin/develop`.
- C3 (mismo test): la punta de `taskcodetwo/tareas` en el bare tiene de padre la anterior, el mismo arbol y `Congelada-por:`; los nombres de `for-each-ref` de antes contenidos en los de despues; `actualizar/formato-2` sigue en su SHA. Mutaciones: `branch -f` o `+`; no publicar la rama de estado; borrar `actualizar/formato-2`. `deshacer::tests::repetir_solo_republica` (mutacion: no detectar `Congelada-por:`).
- C4 (mismo test): `tareas/.git` no existe y HEAD en `develop`. Mutacion: no llamar a `desmontar`. Los tests de vuelta atras existentes cubren la extraccion (mutacion: quitar `desmontar` de `vuelta_atras`).

5 tests nuevos; un mismo test de integracion sirve a C2, C3 y C4 porque montar el verde publicado es lo caro.

## Troceo

### Parte a: opcion --deshacer, rechazos y extracciones

Duracion estimada: 55 min

`desmontar` sale de `vuelta_atras` y `abrir_clon` de `preparar_aplicacion` (extracciones puras); `leer_opciones` acepta `--deshacer`, excluyente con `--simular` y `--plan`; sin marcador con `completa: true` (`sin-migracion`) o sin el merge en `develop` (`sin-merge`) sale `rechazada` sin tocar nada; con todo valido, `rechazada motivo=sin-implementar` (transitorio, lo quita la parte b).

- [ ] `leer_opciones` (migrar.rs) acepta `--deshacer`, excluyente con `--simular`, `--plan` y `--config` (test `migrar::tests::deshacer_excluyente`)
- [ ] Sin marcador o con `completa: false` sale `rechazada motivo=sin-migracion` y refs, `status` y marcador quedan igual (test `deshacer::tests::sin_marcador_completo_no_toca_nada`)
- [ ] Con el verde publicado y un squash en `develop` (sin segundo padre `m.formato2`) sale `rechazada motivo=sin-merge` y `for-each-ref` queda igual en el clon y en el bare (test `actualizar_proyecto::deshacer_sin_merge_no_toca_nada`)
- [ ] Quitar el worktree y volver a la rama previa sale de `vuelta_atras` a `desmontar(g, principal, m)` y la apertura del clon a `abrir_clon`, sin cambio de comportamiento (tests de vuelta atras existentes en verde)

### Parte b: revert, congelacion y publicacion

Duracion estimada: 95 min

Con el merge localizado, el revert (`merge-tree --write-tree --merge-base=<M> <punta> <M^1>` y `commit-tree`) en `actualizar/deshacer`, la congelacion por fast-forward de la rama de estado con `Congelada-por:`, la publicacion de las dos con `publicar_ramas` (con la orden a repetir) y `desmontar`; sale `esperando motivo=pr rama=actualizar/deshacer`; desaparece `sin-implementar`.

- [ ] `crates/tc2/src/migrar/deshacer.rs` construye el revert sin tocar arbol de trabajo ni indice; el arbol de `actualizar/deshacer` en el bare es el de `git revert -m 1 M` sobre `origin/develop`, con `tareas/` y la config 0.16 (test `actualizar_proyecto::deshacer_revierte_y_congela_sin_borrar`)
- [ ] La rama de estado avanza por fast-forward (`estado::adelantar`) un commit con el mismo arbol y el trailer `Congelada-por:`; el remoto la tiene sin force y ninguna ref de `for-each-ref` desaparece; `actualizar/formato-2` sigue en su SHA
- [ ] Repetir `--deshacer` solo republica, sin un segundo commit de congelacion (test `deshacer::tests::repetir_solo_republica`); tras `--deshacer`, `tareas/.git` no existe y HEAD esta en `develop`
- [ ] `publicar_ramas` recibe la orden a repetir (`REF_OCUPADA`, `RAMA_REMOTA_DIVERGE`, `PUBLICACION_A_MEDIAS` con `{orden}`) y `esperando_pr` se generaliza a `pr_pendiente`; desaparece `sin-implementar`

## Lo que necesita decision de una persona

1. Troceo (150 min > 60). Recomendado: 200a (55 min, C1 y C4: extracciones, opcion y rechazos; con todo valido sale `rechazada motivo=sin-implementar`, transitorio) y 200b (95 min, C2 y C3), como tareas nuevas. Alternativa: entera.
2. `develop` usado: primero `origin/<m.rama>`, despues la local, sin `fetch`.
3. Squash o rebase: `rechazada motivo=sin-merge` con diagnostico que propone `git revert` a mano; `patch-id` como tarea aparte.
4. Motivos: `sin-migracion`, `sin-merge`, `conflicto` (3); `esperando motivo=pr rama=actualizar/deshacer base=<rama>` (7), sin `plan`.
5. Trailers `Deshace: <merge>` y `Congelada-por: <sha del revert>`; primero se publica el estado congelado y despues `actualizar/deshacer`.
6. `publicar_ramas` recibe la orden a repetir y cambian tres textos de TASK-199 (frente a copiar el helper).

Suposiciones no verificadas: que `Fixture` permite un segundo clon del bare con la misma identidad; que `quitar_en` falla limpio con el worktree sucio; que nada mas en `tc2` lee `Congelada-por:`.

## Decidido por la persona (2026-12-16)

1. Troceo: Carlos elige trocear en parte a (55 min) y parte b (95 min).
2-6. Opciones recomendadas (modo automatico): `origin/<m.rama>` y despues la local, sin `fetch`; squash o rebase -> `sin-merge`; motivos `sin-migracion`, `sin-merge`, `conflicto` (3) y `esperando motivo=pr rama=actualizar/deshacer base=<rama>` (7); trailers `Deshace: <merge>` y `Congelada-por: <sha del revert>`, primero el estado congelado; `publicar_ramas` con la orden a repetir.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-16: TASK-200a, TASK-200b, todas en la misma rama. Este plan es el de TASK-200a; las demas partes se planifican al empezarlas.
