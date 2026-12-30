# Plan final: TASK-289. finish confirmado: test del confirmador real por el binario y rechazos en la referencia

Ronda 1, en una sola pasada (arquitectura, riesgos y unificacion). Base: develop b0d0100a, con TASK-258, TASK-265, TASK-285, TASK-291 y TASK-292.

## Enfoque

Base comprobada:

- `terminar::terminar_confirmado_con_tokens` (`crates/tc2/src/terminar/mod.rs:151-209`) llama a `presencia::previo_confirmado` con un `leer(tras)` propio; con `tras` y punta `-` devuelve `sin-punta` sin gesto. Despues llama a `paso(.., Some(&version))`.
- `paso` (`terminar/mod.rs:355-473`): `exigir_persona`, `traer`, `modo-revision`, `en_seco`, `rama_y_base`, y despues el rechazo del hotfix confirmado (`:397-403`, `carril-no-soportado` con `HOTFIX_CONFIRMADO`). Ese rechazo llega tras el gesto: el criterio 3 no se cumple hoy.
- `version_de_la_rama` (`presencia.rs:648`) lee `refs/remotes/origin/<rama>` o `refs/heads/<rama>`.
- El test del binario `confirmar_so_por_el_binario_va_al_camino_confirmado` (`tests/aprobar.rs:856`) usa `planificada()`: TASK-001 tiene `rama:` sin refs, asi que `finish` sale `sin-punta` y nunca llega al confirmador real (H1 de la revision de la TASK-258).
- Despacho `lib.rs:421-444`: `sacar_confirmar` y `con_confirmacion(e, |c| terminar::orden_confirmada(&resto, r, c))`.
- La ayuda sale de `QUE_FINISH`/`USO_FINISH` (`i18n/catalogo/terminar.rs`); `docs/referencia*.md` se regeneran con `TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia`.

Cambios:

1. **Criterio 1, solo tests.** Test nuevo por el binario en `tests/aprobar.rs`: `planificada(&f)`, la rama de TASK-001 leida del `tarea.md` publicado y creada local en el clon `a` (`git branch <rama>`), de modo que `version_de_la_rama` da punta igual antes y despues del `fetch` y el confirmador real (`FirmaSsh` con la clave desechable de `firmado_aislado`) rechaza con `motivo_del_canario()`. `tc2 finish TASK-001 --confirmar so`: codigo 3, `finish rechazada id=TASK-001 motivo=<canario>`, huella intacta (medida tras un `fetch` previo). `lib.rs` no cambia: solo se muta para comprobar el test.
2. **Criterio 3, codigo.** En `terminar_confirmado_con_tokens`, el `leer(tras)` comprueba tambien el carril tras el `fetch`, despues de `sin-punta`: `revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)`; `Err` sale tal cual; base `main` (hotfix) sale `rechazo_de_rama(("carril-no-soportado", &txt_presencia::HOTFIX_CONFIRMADO), id, (&rama, &base))`. Se devuelve como `Ok(vec![Err(i)])`, igual que `sin-punta`: sin cerrojo de escritura, sin desafio, sin gesto y sin token. La linea no cambia. La comparacion con `main` se extrae a un helper privado `carril_confirmado(id, (rama, base)) -> Result<(), Informe>`, que usan el `leer` previo y `paso` (que lo sigue comprobando tras el gesto, D4).
3. **Criterio 2, textos.** `QUE_FINISH` (es y en) nombra los rechazos del camino confirmado: `sin-punta` y `carril-no-soportado` antes del gesto; `version-cambiada` antes del gesto y tras el gesto con `rama=<r>`. Se regeneran `docs/referencia.md` y `docs/referencia.en.md`.
4. **Documentacion.** Doc de `terminar_confirmado` y de `paso`; comentario del test viejo del binario (`sin-punta` fija el despacho, el canario lo fija el test nuevo); nota TASK-289 de 2-3 lineas en `docs/adr/F11-1-panel-web.md` tras la nota TASK-265: la D3 pasa a antes del gesto, tras el `fetch`, y se mantiene en `paso`.

Orden: helper y `leer(tras)`; tests T3a y T3b; T1 y mutantes en `lib.rs`; `QUE_FINISH`, T2 y referencia; doc y ADR; verificacion.

## Decisiones

- **D1.** El criterio 1 va en un test nuevo `t289_finish_confirmar_so_por_el_binario_llega_al_confirmador_real` en `tests/aprobar.rs`. El caso `("finish", "sin-punta")` del test viejo se queda (fija el despacho); solo se corrige su comentario.
- **D2.** Fixture: rama local en `a`, sin push ni cambio de estado; el nombre de la rama se lee del `tarea.md` publicado.
- **D3.** El rechazo del carril se decide solo con `tras` (tras el `fetch`), como `sin-punta` (leccion de la M2 de la TASK-265 y la TASK-291). Salen tambien antes del gesto los demas `carril-no-soportado` de `rama_y_base` (`lote/*`, `main` sin `hotfix/*`).
- **D4.** `paso` conserva la comprobacion del hotfix confirmado con el mismo helper (defensa si la rama cambia a `hotfix/*` durante el gesto). La cubre T3b.
- **D5.** Solo cambia `QUE_FINISH` (es y en). `USO_FINISH` y `HOTFIX_CONFIRMADO` no cambian. Si hiciera falta un texto nuevo, va al catalogo es/en.
- **D6.** Frase para `QUE_FINISH`, tras la parte de `version-cambiada`:
  - es: «sin punta de la rama tras traer, rechazada motivo=sin-punta, y un hotfix (o una rama que finish no integra), rechazada motivo=carril-no-soportado, los dos sin pedir el gesto; si tras el gesto la rama mergeada no es la punta confirmada, rechazada motivo=version-cambiada rama=<r> sin escribir»
  - en: «without a branch tip after fetching, rechazada motivo=sin-punta, and a hotfix (or a branch finish does not merge), rechazada motivo=carril-no-soportado, both without asking for the gesture; if after the gesture the merged branch is not the confirmed tip, rechazada motivo=version-cambiada rama=<r> without writing»
- **D7.** `t258_finish_confirmado_de_un_hotfix_no_integra` conserva el nombre (lo cita F11-1) y se amplia con las aserciones del criterio 3.
- **D8.** No se trocea.

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel |
|---|---|---|
| `presencia::previo_confirmado` y su `leer(tras)` | `presencia.rs:471` | entrada del rechazo sin gesto, sin tocar el nucleo |
| `revision::rama_y_base` | `revision/mod.rs:284` | rama, base y `carril-no-soportado` existentes |
| `rechazo_de_rama`, `HOTFIX_CONFIRMADO`, `MAIN` | `terminar/mod.rs`, catalogo `presencia` | misma linea y diagnostico |
| `estado::tarea_de`, `Fallo::de_tarea` | estado | lectura de la tarea, como `sin-punta` |
| `motivo_del_canario`, `firmado_aislado`, `tc2_con`, `planificada`, `Fixture::huella`, `publicado`, `git_ssh`, `crudo` | `tests/aprobar.rs`, `tests/comun` | T1, calcado de `t291_confirmar_so_por_el_binario_en_las_cuatro` |
| `Fijo`, `Fijo.durante`, `Registro`, `Tokens`, `concedida`, `resolver`, `en_revision_local`, `repo_local`, `HOTFIX`, `otro_clon`, `cambiar_estado`, `finish_confirmado` | `tests/terminar.rs`, `tests/comun` | T3a y T3b, calcados de `t258_*` y `t265_*` |
| `referencia::de_orden` | `referencia.rs:97` | T2 |
| `TC2_ESCRIBIR_REFERENCIA=1` | `tests/referencia.rs` | regenerar la referencia |

Nuevo: solo el helper privado `carril_confirmado`, con dos llamadas.

## Zonas

- `crates/tc2/src/terminar/mod.rs`
- `crates/tc2/src/i18n/catalogo/terminar.rs`
- `docs/referencia.md`, `docs/referencia.en.md`
- `docs/adr/F11-1-panel-web.md`
- Tests: `crates/tc2/tests/aprobar.rs`, `crates/tc2/tests/terminar.rs`, `crates/tc2/tests/referencia.rs`
- `crates/tc2/src/lib.rs`: sin cambios; solo se muta temporalmente.

## Plan de pruebas

**Criterio 1** (1 test):
- T1 `tests/aprobar.rs::t289_finish_confirmar_so_por_el_binario_llega_al_confirmador_real`: `planificada`, `clave_ssh()`, rama local, `fetch`, huella; `tc2_con(&a, firmado_aislado(&f, &clave), &["finish", "TASK-001", "--confirmar", "so"])`: `Some(3)`, linea exacta con `motivo_del_canario()`, huella intacta; la linea no es `sin-punta`.
- Mutantes en `lib.rs`: (a) `if confirmar` a `if false`; (b) confirmador local que siempre concede en vez de `con_confirmacion` (con `GH_CONFIG_DIR` a una carpeta vacia); (c) `orden_confirmada` cambiado por `terminar::orden`. Los tres ponen T1 en rojo.

**Criterio 2** (1 test + referencia):
- T2 `tests/referencia.rs::t289_ayuda_de_finish_nombra_los_rechazos_confirmados`: para es y en, `referencia::de_orden("finish", idioma)` contiene `motivo=sin-punta`, `motivo=version-cambiada` y `motivo=carril-no-soportado`.
- `referencia_publicada_es_la_generada` en verde tras regenerar.
- Mutantes: quitar un motivo de `QUE_FINISH`; no regenerar.

**Criterio 3** (1 ampliado + 1 nuevo):
- T3a `t258_finish_confirmado_de_un_hotfix_no_integra` ampliado: linea exacta, refs sin cambios, tarea en `en-revision`, `r.lineas().is_empty()` (ni gesto ni token), huella intacta. Mutantes: quitar la comprobacion del carril en `leer(tras)`; `if tras` a `if !tras`.
- T3b `t289_finish_confirmado_con_la_rama_cambiada_a_hotfix_durante_el_gesto_no_integra`: `en_revision_local`; `Fijo { durante, ..concedida }` cambia en `otro_clon` `rama: "feature/task-001-uno"` por `rama: "hotfix/task-001-uno"`; se espera `carril-no-soportado rama=hotfix/task-001-uno`, `r.lineas()` = `[confirmar finish TASK-001 <p>, token, resolver]`, tarea en `en-revision`. Mutante: quitar `carril_confirmado` de `paso`.

Regresiones en verde: `confirmar_so_por_el_binario_va_al_camino_confirmado`, `t1_finish_confirmado_solo_cierra_con_la_confirmacion`, `t2_1_*`, `t258_*`, `t265_*`, `t291_*`, `n19_*`, `ciclo_release_hotfix_release_reproducible`, `hotfix_sin_release_previa_rechaza_sin_conectar`, `rama_y_base_de_la_tarea`, `referencia_publicada_es_la_generada`.

Verificacion: `tc2 verificar --perfil rapida`, clippy, fmt y los mutantes.

## Riesgos

| # | Riesgo | Contencion |
|---|---|---|
| R1 (alta) | El test del binario vuelve a no llegar al confirmador. | Linea exacta con el canario; mutantes (a), (b), (c). |
| R2 | El mutante (b) con un `gh` autenticado llama a la API. | `GH_CONFIG_DIR` vacia; aun asi no se escribe nada. |
| R3 | Rechazar con la vista de antes del `fetch`. | D3, solo con `tras`; T3a. |
| R4 | La rama cambia a hotfix durante el gesto. | D4; T3b. |
| R5 | Cambia el orden de `sin-punta` y `version-cambiada`. | `sin-punta` primero; `t258_*`, `t265_*`, `t291_rama_solo_en_origin_*`. |
| R6 | `motivo_del_canario` depende de la plataforma. | Ya lo resuelve el helper. |
| R7 | Referencia desfasada o con CRLF. | Regenerar; el test normaliza. |
| R8 | T3b depende de que `en_seco` acepte la tarea con la rama cambiada. | Ajustar el fixture; si no se puede, documentar el mutante de `paso` en el Resultado. |

Vuelta atras: revertir el commit. Sin formatos nuevos ni cambios en el texto firmado.

Duracion estimada: 100 min

(implementacion ~30, verificacion completa ~45-50, revision y cierre ~20.)

## Troceo

### Parte a: criterios 1 y 2

Test del binario, `QUE_FINISH` y referencia.

### Parte b: criterio 3

Rechazo del hotfix antes del gesto y sus tests.

Recomendacion: no trocear. Pasa de 60 min solo por la verificacion y el cierre, fijos por entrega; el codigo son unas 20 lineas. Partir duplicaria la verificacion (~+50 min) y dejaria `QUE_FINISH` describiendo un rechazo sin gesto que aun saldria tras el gesto. Se aplica lo recomendado.
