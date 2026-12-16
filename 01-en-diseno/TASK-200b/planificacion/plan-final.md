# Plan — TASK-200b: revert, congelacion y publicacion (parte b de TASK-200)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 130 min

Senales: 4 criterios; ningun fichero nuevo de produccion; 8 existentes: `migrar/deshacer.rs` (+~150 lineas: fase de refs e idempotencia), `migrar/aplicar.rs` (`publicar_ramas` con la orden a repetir, `pr_pendiente`), `migrar/historia.rs` (dos extracciones), `hallazgos/orden.rs` y `git/mod.rs` (extraccion del `merge-tree` con codigo de salida), `huella.rs`, `i18n/catalogo/actualizar.rs` (3 textos que cambian, 3 nuevos, `USO_ACTUALIZAR` y `docs/referencia*.md`), `tests/actualizar_proyecto.rs` (2 tests que cambian de salida por `sin-implementar`). Precedentes: TASK-199 estimo 85 y llevo 183; TASK-200a estimo 55 y llevo 113 (desvio ~x2 en esta zona): los 95 de la tarea madre se quedan cortos. Sin subtroceo propuesto (decision 1).

Como encaja (verificado en develop):
- **Cerrojo**: hoy `deshacer::leer` abre el clon y suelta el cerrojo al volver (`deshacer.rs:47`); la fase de refs debe escribir con el cerrojo puesto. `orden` pasa a `ejecutar(g, dir).unwrap_or_else(|i| i)`: `ejecutar` llama a `abrir_clon` y guarda el cerrojo hasta el final; `leer(g, &principal, &comun)` ya no abre nada.
- **`localizar_merge` devuelve `Merge { sha, punta }`** (hoy descarta la punta, `deshacer.rs:80`): `merge-tree` y `commit-tree` usan el mismo commit, y el caso solo-local usa el `develop` local.
- **Fase 1 (sin escribir refs)**: `revertir`: `merge-tree --write-tree --merge-base=<M> <punta> <M^1>` (codigo 1 -> `rechazada motivo=conflicto`) y `commit-tree <arbol> -p <punta>` con `Deshace: <M>`. Congelacion: `commit-tree <punta_estado^{tree}> -p <punta_estado>` con `Congelada-por: <revert>`. Idempotencia por refs locales: `refs/heads/actualizar/deshacer` con `Deshace: <M>` se reutiliza; sin esa linea, `rechazada` (decision 3); punta local de `taskcodetwo/tareas` con `Congelada-por: <revert>` se reutiliza.
- **Fase 2, todo lo local y despues la red** (decision 2): `git branch actualizar/deshacer <revert>` sin `-f` (solo si no existia; el puerto prohibe `-f`, `puerto.rs:875`); `historia::adelantar_estado(congelada)`; `aplicar::desmontar`; `publicar_ramas(g, principal, &[(RAMA_ESTADO, congelada), (RAMA_DESHACER, revert)], "--deshacer")` (primero el estado); `pr_pendiente(None, RAMA_DESHACER, &m.rama, &txt::DESHACER_PR)` -> `esperando motivo=pr rama=actualizar/deshacer base=<rama>` (7).
- **Al repetir**: refs ya existentes, nada se escribe, `adelantar` y `desmontar` no hacen nada, publicacion `SinCambios`; misma linea, sin `reintento`.
- **Generalizaciones** (la linea de TASK-199 se queda en `motivo=pr plan=<h> rama=... base=...`, como aserta `publicada`, `actualizar_proyecto.rs:1123`): `publicar_ramas(..., orden: &str)`; `esperando_pr(m)` -> `pr_pendiente(Some(&m.plan), RamaPropia::Formato2.nombre(), &m.rama, &txt::ESPERANDO_PR)`; las ordenes de `gh`/`glab` salen al fragmento `ABRIR_PR {rama} {base}`, que `ESPERANDO_PR` y `DESHACER_PR` incluyen con `con_mensaje` (`aplicar.rs:367`).

Orden de construccion:
1. Extracciones puras con los tests existentes en verde: `historia::lleva_trailer` (del cierre de `historia::raiz`, `historia.rs:278`); `historia::adelantar_estado` (de `fijar`, `historia.rs:335-343`); `git::arbol_de_fusion(g, dir, op, args) -> Paso<Option<String>>` (de `hallazgos/orden.rs:669-689`; `None` = conflicto).
2. `publicar_ramas` con `orden` y `{orden}` en tres textos; `pr_pendiente` y `ABRIR_PR`; tests de TASK-199 en verde.
3. `RAMA_DESHACER` en `huella.rs`; cerrojo sostenido en `ejecutar`; `Merge { sha, punta }`; `revertir` y congelacion.
4. Fase 2 e idempotencia; fuera `DESHACER_SIN_IMPLEMENTAR` y el brazo transitorio; `USO_ACTUALIZAR` y `docs/referencia*.md`.
5. Tests de integracion adaptados y nuevos.

## Reutilizacion (Regla 4D)

Se reutiliza: `super::abrir_clon` (`migrar.rs:905`, solo cambia quien guarda el cerrojo); `aplicar::desmontar` (`aplicar.rs:498`); `aplicar::publicar_ramas` (`aplicar.rs:282`) con un parametro mas (su otro llamador, `publicar_marcador`, pasa `"--plan"`); `aplicar::esperando_pr` (`aplicar.rs:329`) generalizado a `pr_pendiente` (llamadores `aplicar.rs:185` y `:242`); `estado::adelantar` (`transaccion.rs:602`) via el `match` de `historia::fijar`, extraido; `git::estado::mensaje_de` (`git/estado.rs:241`) y el patron «linea == trailer» de `historia::raiz`, extraido a `lleva_trailer` (lo usan `raiz` con `Migrado-desde:` y `deshacer` con `Deshace:` y `Congelada-por:`); `git::{commit_de, objeto_de, exigir, correr}`, `Subcomando::{MergeTree, CommitTree, Branch}`; `RamaPropia::Estado.nombre()`, `marcador::Marcador`. `construir_commit` no sirve para la congelacion (con el mismo arbol devuelve `None`, `git/estado.rs:552`): `commit-tree` directo con `exigir`, como `construir_commit_de_entradas` (`git/estado.rs:471`). Tests: `deshacer_montado`, `merge_no_ff`, `deshacer_sin_tocar` (`actualizar_proyecto.rs:1845-1900`), `publicada`, `bare`, `Fixture::otro_clon`, `historia::tests::repo_016`, `git::prueba::sh`.

Se crea nuevo: `git::arbol_de_fusion` (la lectura del codigo de salida de `merge-tree` esta en linea en `hallazgos/orden.rs:669`; `deshacer` seria el segundo sitio; `lote/primer_padre.rs:85` usa `exigir` con otro contrato y no se toca); `historia::lleva_trailer` y `historia::adelantar_estado` (extracciones); `RAMA_DESHACER = "actualizar/deshacer"` en `huella.rs`, fuera de `RamaPropia` (lista de lo que `borrar_rama` puede borrar, `puerto.rs:142`; F1-5); textos `ABRIR_PR`, `DESHACER_PR`, `CONFLICTO_DESHACER`, `DESHACER_EXISTENTE` y `{orden}` en `REF_OCUPADA`, `RAMA_REMOTA_DIVERGE`, `PUBLICACION_A_MEDIAS` (es/en); se borra `DESHACER_SIN_IMPLEMENTAR`; `struct Merge { sha, punta }` privada.

## Lo que el rol no cubrio

- C1: semantica de dominio del revert `-m 1` sobre `origin/develop` frente al `develop` local cuando el merge solo esta en local (se usa la punta donde se encontro el merge).
- C2: que significa «congelada» para el resto de `tc2` (nada lee hoy `Congelada-por:`); asunto y trailers de los commits.
- C3: el marcador tras `--deshacer` no se toca: un `--plan` posterior entra por `reintentar` y sale `terminada`; sin decidir si es lo deseado.
- C4: redaccion exacta de los textos con `{orden}`.
- Riesgos solo nombrados: `desmontar` con `tareas/` sucia; remoto de estado por delante; `actualizar/deshacer` con otro contenido; corte entre los dos push; revert de un merge cuyo PR de revert ya se mergeo.
- Cobertura sin rol de testing.

## Riesgos aceptados y que los contiene

- Conflicto en `merge-tree`: rechazo en la fase 1, antes de escribir ninguna ref.
- Remoto de estado por delante: `no-fast-forward` sin forzar, con «repite --deshacer»; repetir es idempotente por refs.
- Corte entre los dos push: refs locales escritas y clon desmontado; repetir solo republica.
- `desmontar` falla (worktree sucio): refs locales escritas, nada publicado; se limpia y se repite.
- Extraer `arbol_de_fusion` toca `hallazgos`: lo contienen los tests existentes de `desde_incremental` (decision 4).

## Plan de pruebas

- C1: `actualizar_proyecto::deshacer_revierte_y_congela_sin_borrar` (absorbe y renombra `deshacer_localiza_el_merge_en_origin`). Montaje `deshacer_montado`; en el otro clon `merge_no_ff(tema)` y despues el merge de `origin/actualizar/formato-2` con un fichero anadido en el propio merge (merge «malvado»); push y `fetch`. Asertos: 7 con `esperando motivo=pr rama=actualizar/deshacer base=develop` y las ordenes de `gh` y `glab`; en el bare, el arbol de `actualizar/deshacer` igual al de `switch -c x origin/develop` + `revert -m 1 --no-commit M` + `write-tree` en el otro clon, con padre `origin/develop`, `tareas/` y la config 0.16; el otro clon sin cambios en `status`. Mutaciones: base `m.formato2` con `m.sha` (sobrevive el fichero del merge malvado); `-p M`; punta del `develop` local en vez de `origin`.
- C2 (mismo test): en el bare, la punta de `taskcodetwo/tareas` con padre `m.estado`, mismo arbol y `Congelada-por: <revert>`; nombres de `for-each-ref` de antes contenidos en los de despues (clon y bare); `actualizar/formato-2` sigue en `m.formato2`. Mutaciones: no publicar el estado; congelar con otro arbol; borrar `actualizar/formato-2`.
- C3: `deshacer::tests::repetir_solo_republica` (unidad: `repo_016`, bare como `origin`, merge `--no-ff` a mano con segundo padre `formato2`, marcador `completa` a mano; dos llamadas a `orden` dan `esperando`, refs locales y del bare con el mismo SHA, un solo commit `Congelada-por:` sobre `m.estado`). Mutaciones: no detectar `Congelada-por:`; no detectar `Deshace:`. El test de C1 comprueba ademas que `tareas/.git` no existe y HEAD esta en `develop` (mutacion: no llamar a `desmontar`).
- C4: `actualizar_proyecto::deshacer_remoto_por_delante_pide_repetir_deshacer` (el otro clon empuja un commit a `taskcodetwo/tareas`: `rechazada motivo=no-fast-forward rama=taskcodetwo/tareas` con `--deshacer` en el diagnostico, no `--plan`; mutacion: texto fijo «--plan»). H-3: `deshacer_sin_merge_no_toca_nada` se queda con el squash; el escenario de merge solo local pasa a `deshacer_revierte_sobre_el_develop_local` (7 y padre de `actualizar/deshacer` el `develop` local; mutacion: buscar solo en `origin`). Los tests de TASK-199 que asertan `repite --plan` y la linea de `publicada` siguen en verde (mutacion: quitar `plan` de la linea).

5 tests (2 nuevos, 1 renombrado y ampliado, 1 que sale de partir otro, 1 de unidad).

## Lo que necesita decision de una persona

1. Duracion 130 min frente a 95. Sin subtroceo recomendado (partir en «generalizaciones» ~40 y «revert y congelacion» ~90 deja una parte sin criterio funcional y anade un ciclo). Alternativa: ese subtroceo.
2. Fase 2: todo lo local y despues la red (branch, adelantar, desmontar, publicar). Recomendado.
3. `actualizar/deshacer` local sin `Deshace: <M>`: `rechazada motivo=deshacer-existente rama=actualizar/deshacer` sin tocar nada. Recomendado.
4. Extraer `git::arbol_de_fusion` (toca `hallazgos/orden.rs`). Recomendado por la Regla 4D.
5. Textos de TASK-199 generalizados a «lo local ya esta hecho: repite {orden} para reintentar el push». Recomendado.

Suposiciones no verificadas: que `Mensaje` tolera claves que el texto no usa; que el puerto deja pasar `--merge-base=` en `merge-tree` (`comprobar_argumentos` sin leer); que `adelantar` con la punta ya igual devuelve `AlDia`/`SinMontar` y no error.

## Decidido por la persona (2026-12-16)

1. Duracion: Carlos decide aprobarla **entera, con 130 min, sin subtroceo** (la parte de generalizaciones no tendria criterio funcional propio y anadiria un ciclo).
2-5. Opciones recomendadas (modo automatico): fase 2 local y despues la red; `deshacer-existente` para una `actualizar/deshacer` local sin `Deshace: <M>`; extraer `git::arbol_de_fusion`; textos de TASK-199 generalizados con `{orden}`.
