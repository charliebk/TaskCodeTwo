---
formato: 2
id: "TASK-199"
titulo: "tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-199-tc2-actualizar-push-en-verde-y-esperando"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1761553
tokens_implementacion: 12239222
tokens_revision: 11093452
creado: "2026-12-15"
actualizado: "2026-12-16"
dependencias: ["TASK-064c"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Con el criterio en verde, push de la rama de estado y de actualizar/formato-2 con git::remoto::publicar, marcador completa: true antes del primer push y salida esperando motivo=pr (7) con la orden para abrir el PR; desaparece sin-aplicar. rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion
- [x] En verde, el remoto (bare local en el test) tiene taskcodetwo/tareas y actualizar/formato-2 en los SHA del marcador, la linea final es esperando motivo=pr (codigo 7) con la orden para abrir el PR, y el clon queda en actualizar/formato-2 con tareas/ montada (test en crates/tc2/tests/actualizar_proyecto.rs)
- [x] El marcador queda con completa: true antes del primer push; un segundo --plan con las dos ramas publicadas sale sin-cambios motivo=terminada, y si falta el push de una la publica sin borrar ni rehacer (test aplicar::tests::terminada_reintenta_el_push_que_falta)
- [x] Desaparecen sin-aplicar y txt::SIN_APLICAR (i18n/catalogo/actualizar.rs), con sus usos en tests y en el doc de migrar/aplicar.rs

## Resultado

Implementado por un subagente en la rama de la tarea (c22c522b, 19fc9891, 17ed2260, f9eaa59f), revisado por quien orquesta. Plan aprobado entero con 85 min por decision de Carlos.

- **C1, verde publicado** (`migrar/aplicar.rs`): `ensayo` pasa a `cierre`. Rojo o fallo antes de escribir `completa`: la `vuelta_atras` de siempre. Verde: marcador con `completa: true` antes del primer push; `publicar_ramas(g, principal, &[(rama, sha)])` publica la rama de estado y despues `actualizar/formato-2` con el SHA del marcador (`{sha}:refs/heads/{rama}`, sin force, `ESPERAS_PUSH`) y para en la primera que falla; el clon queda en `actualizar/formato-2` con `tareas/` montada. Salida `esperando_pr`: `actualizar esperando motivo=pr plan=<h> rama=actualizar/formato-2 base=<m.rama>` (7) con `gh pr create` y `glab mr create` en el diagnostico. Sin `origin`: `rechazada motivo=sin-remoto` antes de escribir nada (`con_remoto` en `orden_plan`, tras `validar`).
- **C2, completa y reintento**: `Previo::Terminada(Marcador)` y `reintentar`: nada nuevo o sin SHA -> `sin-cambios motivo=terminada`; algo publicado -> `esperando motivo=pr ... reintento=si`; fallo -> informe de la publicacion con `marcador=`. Nunca deshace ni toca refs locales ni el marcador.
- **C3**: fuera `SIN_APLICAR`, la rama `sin-aplicar` de `orden_plan` y los docs del ensayo; `USO_ACTUALIZAR` y `QUE_ACTUALIZAR` actualizados y `docs/referencia*.md` regenerados (lo exige `referencia_publicada_es_la_generada`). `parada` recibe `Informe` en vez de `Option<Informe>` (el `None` solo lo usaba el verde del ensayo).
- Tests nuevos: `verde_publica_las_dos_ramas_y_pide_pr` (con el caso `sin-remoto`), `completa_antes_del_primer_push` (hook `pre-receive` que rechaza `actualizar/*`: `denegada` con `marcador=` sin vuelta atras, luego `reintento=si`, luego `terminada`), `aplicar::tests::terminada_reintenta_el_push_que_falta` (mueve la punta local para comprobar que se publica el SHA del marcador). Adaptados: `criterio_rojo_vuelve_atras` (bare sin refs), `fallo_tras_el_montaje_vuelve_atras`, `marcador_con_los_sha_y_paro`, `exclude_previo_no_se_toca`, `submodulo_por_la_orden` (gitlink en el bare), `reanuda_con_head_en_formato_2` y los de unidad `reanuda_sin_construir_ni_duplicar`, `terminada_no_se_deshace`, `parada_con_su_causa`.

**Mutaciones** (15, todas en rojo): vuelta atras en verde; solo la rama de estado; `Ok` en vez de `Esperando`; sin `reanudada=si`; sin comprobar `origin`; publicar antes del criterio; publicar la base en vez de formato 2; `Terminada` siempre `sin-cambios` (unidad e integracion); push de la punta local; `reintentar` con vuelta atras; `completa` despues de los push; vuelta atras tras push fallido; `parada` sin causa y sin diagnostico.

**Evidencia**: clippy `-D warnings` rc=0; `cargo xtask verificar --perfil rapida` en verde (lib 758 ok; `actualizar_proyecto` 27 ok; `--lib migrar` 41 ok).

**Revision ronda 1** (rust-wasm-reviewer y code-quality-reviewer, los dos `cambios-solicitados`):
- IMP-1 / H-1 (los dos revisores): un non-fast-forward (rama remota en otro commit: otro clon o una migracion anterior) llegaba a `informe_publicacion`: sin `motivo`, `push: ` vacio, «reintenta con red» y el mismo fallo en cada `--plan`. Corregido en 24ecf5f9 y ee316510: `publicar_ramas` trata `Rechazada` aparte -> `actualizar rechazada motivo=no-fast-forward rama=<rama> marcador=<ruta>` (3) con el texto `RAMA_REMOTA_DIVERGE` (es/en): no se fuerza, repetir no lo arregla, comparar `origin/<rama>` con el SHA del marcador y borrar la rama remota a mano si sobra. Test `rama_remota_divergente_no_fast_forward` (dos `--plan` iguales, marcador intacto, sin vuelta atras). Mutacion: quitar el caso `Rechazada` -> rojo.
- H-2 (trivial, corregido en ee316510): `publicada` exige tambien la orden de `glab`; invertir sus flags -> rojo.
- Aceptados: MEN-1 (comentario de `parada`), H-3 (migracion terminada sin `origin` sale `denegada motivo=remoto-no-existe`, sin peligro), H-4 (`gh`/`glab` sin `--fill`), H-5 (comentarios sin reflujar; `sin-aplicar` en el texto historico del ADR, que no se toca).
- Previo, fuera de alcance: `git/tag.rs:93-100` manda el non-fast-forward a `informe_publicacion` con el mismo consejo falso; candidato a tarea pequena (tratar `Rechazada` en `informe_publicacion` para todos los llamadores).

**Revision ronda 2** (code-quality `aprobada-con-correcciones`; rust `cambios-solicitados`):
- IMP-2 (abierto por la correccion de IMP-1): `Rechazada` tambien sale de una contencion de ref en el remoto (`[remote rejected]` con `.lock`, «cannot lock ref»...), transitoria; salia `motivo=no-fast-forward` con «borra esa rama remota a mano». Corregido en 0b5fad0c y bd04d520: `git/remoto.rs` expone la clasificacion que ya hacia (`Intento::NoFastForward { contencion }` y `Publicacion::contencion`, sin cambiar `resultado`/`motivo`/`ultimo` para los demas llamadores); `publicar_ramas` saca `actualizar rechazada motivo=ref-ocupada rama=<rama> marcador=<ruta>` (3) con `REF_OCUPADA` (es/en: otro push en curso, no es divergencia, repite `--plan`). Test `ref_remota_ocupada_no_es_divergencia` (`.lock` en el bare; sin «borra» ni «ya apunta»; quitado el `.lock`, el siguiente `--plan` publica con `reintento=si`). `rama_remota_divergente_no_fast_forward` cubre ya las dos ramas. Mutaciones: sin el caso de contencion; `contencion: false` en `[remote rejected]`; `contencion: true` en `[rejected]`: las tres en rojo. `--lib git` 63 ok, `--lib migrar` 41 ok, `--test actualizar_proyecto` 29 ok, clippy rc=0.
- Para la tarea aparte de `tag.rs`/`informe_publicacion`: puede usar `Publicacion::contencion`.

**Revision ronda 3** (extra, decidida por Carlos; las dos `aprobada`): IMP-2 verificado con mutaciones. MEN-1 aceptado: «reference already exists» tambien cuenta como contencion y `REF_OCUPADA` dice «bloqueada»; repetir lleva al `no-fast-forward`, sin dano (no reproducido).

**Desviaciones**:
- El corte de los tests que paraban la vuelta atras del ensayo con `packed-refs.lock` ahora es un fallo de montaje mas `packed-refs.lock` (helper `cortar_tras_fijar`), porque el verde ya no hace vuelta atras.
- `reintentar` recibe tambien `comun` (ruta del marcador en el diagnostico).
- Con una migracion terminada y sin `origin`, `reintentar` intenta el push y sale el informe de la publicacion (no `sin-remoto`).
- `publicar_ramas` no se unifica con el bucle de `init/aplicar.rs:150-172` (publica puntas locales, sin reintentos, con su envoltorio): posible 4D aparte con un `git::remoto::publicar_varias`.
- Observado, no corregido: ante un non-fast-forward (`Resultado::Rechazada`) `informe_publicacion` no pone `motivo` y su «que hacer» dice «reintenta con red» (comportamiento previo del helper; caso de otro clon con `taskcodetwo/tareas` distinta en el remoto).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T05:40:20Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T06:27:17Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T06:27:18Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T07:36:59Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T07:51:51Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T08:57:26Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T09:30:15Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T05:45:26Z | diseno | agente:af2c02c1a0e810354 | 56 | 101066 | 1636784 | 23647 | 37 | 1761553 | - | - |
| 2026-12-16T07:36:59Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 16 | 11243 | 987225 | 4829 | 1 | 1003313 | - | - |
| 2026-12-16T07:36:59Z | implementacion | agente:a5ed5a9eb48fc8eaa | 140 | 429544 | 10749958 | 56267 | 10 | 11235909 | - | - |
| 2026-12-16T07:47:10Z | revision | agente:a75804f397e2671cc | 36 | 115248 | 1709500 | 11110 | 5 | 1835894 | 1 | rust-wasm-reviewer |
| 2026-12-16T07:47:10Z | revision | agente:ad97f48852f896ae7 | 34 | 127861 | 1648369 | 12617 | 4 | 1788881 | 1 | code-quality-reviewer |
| 2026-12-16T07:59:00Z | revision | agente:afe40a722de84966a | 64 | 129913 | 3198343 | 22686 | 6 | 3351006 | 2 | rust-wasm-reviewer |
| 2026-12-16T07:59:00Z | revision | agente:a81d39441e0547b58 | 30 | 111805 | 1306942 | 18108 | 3 | 1436885 | 2 | code-quality-reviewer |
| 2026-12-16T09:03:54Z | revision | agente:ac8e2fe0c986ff51d | 32 | 101766 | 1323668 | 9890 | 3 | 1435356 | 3 | rust-wasm-reviewer |
| 2026-12-16T09:03:54Z | revision | agente:a984004fbad0668e9 | 26 | 114461 | 1113354 | 17589 | 3 | 1245430 | 3 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — f9eaa59f
- code-quality-reviewer — f9eaa59f
- 4D — f9eaa59f: helper buscado (`git::remoto::{publicar, informe_publicacion}`, `ESPERAS_PUSH`, `git::estado::hay_remoto`, `Marcador::escribir`, `vuelta_atras`, `criterio`, `Resultado::Esperando`, fixtures `repo_aplicable`/`fijado`/`plan_sin_escribir`), usos buscados (`sin-aplicar`/`SIN_APLICAR` en `crates/` y docs de ayuda; bucle de push de `init/aplicar.rs` comparado y no unificado), criterios citados (C1-C3), 15 mutaciones
- rust-wasm-reviewer — ee316510
- code-quality-reviewer — ee316510
- 4D ronda 1 — ee316510: helper buscado (`Rechazada` en `git/remoto.rs:414,543`; `LANZA_ACTUALIZAR_RAMA` y `PUBLICARON_ENTRE_MEDIAS` no valen: hablan de la rama de la tarea), usos buscados (`informe_publicacion` en `tag.rs`, previo, anotado), 2 tests mutados
- rust-wasm-reviewer — bd04d520
- code-quality-reviewer — bd04d520
- 4D ronda 2 — bd04d520: helper buscado (`es_contencion` de `git/remoto.rs` expuesto, no duplicado), usos buscados (llamadores de `publicar`: `tag.rs`, `lote`, `init`, `push`, `actualizar-rama` sin cambio visible), 2 tests mutados (3 mutaciones)

## Rondas extra

- Ronda 3: Carlos (2026-12-16), para verificar la correccion de IMP-2 (contencion frente a divergencia) antes de integrar.

## Duracion

- Estimada: 85 min
- Real (de la rama abierta al cierre con merge, sin pausas): 183 min
- Paso de la hora: 183 min reales frente a 85 estimados
- Cierre (finish): 1576 s, de 2026-12-16T09:03:59Z a 2026-12-16T09:30:15Z
