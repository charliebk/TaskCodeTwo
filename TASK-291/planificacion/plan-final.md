# Plan final: TASK-291 (N2 del ADR F11-2, parte b). --confirmar so en approve --pedir-cambios, reasignar, liberar y dependencias

Ronda 1. Arquitectura, riesgos y unificacion escritos por el mismo agente en una sola pasada: los desacuerdos son reales entre los dos enfoques, pero no salen de lecturas independientes.

## 0. Base verificada (develop e5ab5233, con TASK-265 parte a)

- `presencia::Verbo` (`presencia.rs:101-165`) ya trae `PedirCambios`, `Reasignar`, `Liberar`, `Dependencias`.
- `presencia::previo_confirmado(c, (op, verbo, ids), sin_persona, leer, traer, vistas)` (`presencia.rs:453-505`) devuelve `Previo { cerrojo, quien, versiones, nonce }`; `leer(tras: bool)` admite comprobaciones solo tras el fetch.
- `ciclo::con_persona` (`ciclo/mod.rs:464-493`): sin `c`, traer + `exigir_persona`; con `c`, `previo_confirmado` con `operacion::version_de_tarea(md, nuevo)`, `git::traer` tras el gesto y `paso(quien, Some(version))`.
- `operacion::version_de_tarea` / `exigir_version` (`ciclo/operacion.rs:105/113`, `pub(super)`), usadas por `CambiarCriterios` y `AnotarRondaExtra`.
- Hoy con `--confirmar so`: liberar y reasignar `argumentos-de-mas`; dependencias `argumentos-de-mas`; `approve TASK-NNN --pedir-cambios f --confirmar so` -> `confirmar-solo-tarea` (`plan/mod.rs:476`).
- `PedirCambios` (`plan/aprobar.rs:599-692`) sin version, exige red, lo admite el agente. `Liberar`, `Reasignar`, `CambiarDependencias` exigen red y no se reconstruyen pendientes: la version no va en la anotacion.
- `ciclo::dejar_en(e, id, destino)` es `pub` con 9 llamadas en tests; `orden_dependencias` se llama desde `tests/dependencias.rs:51`.
- `identidad::exigir_persona(op, mensaje, ..)` usa `mensaje` sin parametros: `REASIGNAR_SIN_PERSONA` (con `{id}`) no vale como `sin_persona`.
- `docs/referencia*.md` se generan de `QUE_*`/`USO_*`; `referencia_publicada_es_la_generada` exige coincidencia; regenerar con `TC2_ESCRIBIR_REFERENCIA=1`.
- Remanentes de la 265: M1 (`F11-2:206-207` y nota de `F11-1:601`); M2 (`plan/mod.rs:537` `if lote && tras`, `terminar/mod.rs:163` `if tras && version == "-"`); detalle del azar (`Desafio::nuevo` usa `verbo.nombre()` como orden); observacion (`QUE_APPROVE`/`QUE_FINISH` no cuentan el fetch antes del gesto).

## 1. Enfoque

### 1.1 Nucleo comun en `ciclo/mod.rs`
1. Extraer de `con_persona` `pub(crate) fn previo_de_tarea(e, (op, verbo, id), sin_persona, c, nuevo: &dyn Fn(&dyn Estado, bool) -> Result<String, Informe>) -> Result<presencia::Previo, Informe>`: su `leer(tras)` lee vista y `tarea.md`, llama a `nuevo(&vista, tras)` (puede rechazar con `tras`) y devuelve `version_de_tarea(md, &nuevo)`; `traer` es `git::traer`. `con_persona` la llama con `|_, _| Ok(nuevo.to_owned())`, sin cambio de comportamiento.
2. `version_de_tarea` y `exigir_version` a `pub(crate)`.

### 1.2 Las cuatro ordenes

| Orden | Texto atado (D1) | Solo tras el fetch | Tras el gesto |
|---|---|---|---|
| liberar | `liberar` | - | `Liberar::con_version` (`exigir_version` en `aplicar`) |
| reasignar | `reasignar=<login en minusculas>` | `destino_de` (`fuera-de-lista` sin gesto) | `Reasignar::con_version` con el login de `self.a.login()` en minusculas |
| dependencias | `dependencias::pedido(quitar, poner)` = `quitar=a,b;poner=c` | - | `CambiarDependencias::con_version` con el mismo `pedido` |
| approve --pedir-cambios | `aprobar::pedido_cambios(plan, contenido)` = `plan=<version_de(plan-final)>\n<contenido CRLF->LF>` sobre `version_de_tarea(md, ..)` | - | `PedirCambios::con_version` con `exigir_version(estado, (id, "approve"), ..)` |

- liberar/reasignar: `orden_liberar(args, e, c)` y `orden_reasignar(args, e, c)` con `c: Option<&Confirmacion>`; nueva `pub fn dejar_en_con(e, id, destino, c)`, y `dejar_en` delega con `None` (D8). Sin `c`, `paso_dejar` como hoy. Con `c`: `previo_de_tarea`, `Entorno` con `quien` confirmado (como `plan/mod.rs:563-567`), `paso_dejar(e, id, destino, Some(version))`, que conserva su `git::traer` (segundo fetch, D4). El `previo` vive hasta el final.
- dependencias: `orden_dependencias(args, e, avisos, c)`; con `c`, `previo_de_tarea` con `Verbo::Dependencias`, `git::traer` y `CambiarDependencias::nueva(..).con_version(Some(v))`.
- pedir-cambios: en `orden_approve_confirmado`, `[id, "--pedir-cambios", f]` va a `pedir_cambios_confirmado(e, id, f, c)` (una linea); con `--vistas` u `--origen`, `uso motivo=argumentos-de-mas` (D3); `--hito` sigue `confirmar-solo-tarea`. Se extrae `leer_cambios(e, f)` de `orden_approve` (`plan/mod.rs:206-209`). Tras el gesto `git::traer` y `paso_pedir_cambios` con `quien` confirmado. La linea es `approve ... id=TASK-NNN` (la orden es approve; el verbo, pedir-cambios).
- Despacho en `lib.rs`: liberar, reasignar y dependencias por `presencia::sacar_confirmar` como criterios/ronda-extra (`lib.rs:350-363`); `dependencias` conserva `avisos`.
- `exigir_version` en cada `aplicar` (D6) tras los rechazos por estado y antes de cualquier sin-cambios: Liberar tras `LIBERABLES`; Reasignar tras `ABIERTOS`; CambiarDependencias tras `plan-aprobado`; PedirCambios tras `tarea_propia`, `EN_DISENO`, `plan-aprobado`, antes de `sin-ronda`.

### 1.3 `presencia.rs`
`Desafio::nuevo(op: &str, verbo, tareas)` sobre una funcion pura `con_nonce(op, verbo, tareas, nonce: Option<String>)`: sin azar, `rechazo_de(op, ..)` lleva la orden. Actualizar las 4 llamadas (`previo_confirmado`, dos en `presencia.rs`, `tests/presencia.rs:24`) (D9). Cabecera del modulo al dia.

### 1.4 Textos (es/en, D7)
- `USO_LIBERAR`, `USO_REASIGNAR`, `USO_DEPENDENCIAS` con `[--confirmar so]`; `USO_APPROVE` con `TASK-NNN [--pedir-cambios <fichero>] [--confirmar so]`.
- `QUE_LIBERAR`, `QUE_REASIGNAR`, `QUE_DEPENDENCIAS` citan `--confirmar so`; `QUE_APPROVE`, `QUE_FINISH` (y `QUE_CRITERIOS`, `QUE_RONDA_EXTRA`) cuentan que antes del gesto se trae origin y, si cambio, `version-cambiada` sin gesto, con o sin `--vistas`.
- `CONFIRMAR_SOLO_TAREA`: vale con TASK-NNN, un lote o TASK-NNN --pedir-cambios (no con --hito).
- Nuevos sin parametros: `LIBERAR_SIN_PERSONA`, `REASIGNAR_CONFIRMADO_SIN_PERSONA` (ciclo), `PEDIR_CAMBIOS_SIN_PERSONA` (plan); `DEPENDENCIAS_SIN_PERSONA` reutilizado, mencionando `--confirmar so`.
- Regenerar `docs/referencia.md` y `docs/referencia.en.md`.

### 1.5 Documentacion
- M1: F11-2:206-207 y F11-1:601 pasan a decir que si la rama solo esta en origin y el clon no la tenia, la primera vez sale `version-cambiada` (vista `-` frente a la punta) y al relanzar se pide el gesto.
- Adenda TASK-291 en F11-2 (5-8 lineas): las cuatro ordenes, tabla de versiones, segundo fetch tras el gesto y `fuera-de-lista` antes del gesto.

Orden: `con_nonce`; visibilidad y `previo_de_tarea` (verde en criterios y ronda_extra); `con_version` en las tres de ciclo; `dejar_en_con`, ordenes y despacho; pedir-cambios; textos y referencia; tests de integracion y binario; tests M2; ADR.

## 3. Desacuerdos

| # | Arquitectura | Riesgos | Gana |
|---|---|---|---|
| 1 | cambiar la firma de `dejar_en` | firma estable (9 usos en tests ajenos) | riesgos: `dejar_en_con` |
| 2 | partir `paso_dejar` | conservar su `git::traer` tras el gesto | riesgos |
| 3 | version de pedir-cambios = plan + contenido | atar tambien el `tarea.md` (una ronda nueva o cambio de estado) | riesgos |
| 4 | login tal cual | `por_login` no distingue mayusculas: falso version-cambiada | riesgos: minusculas en los dos lados |
| 5 | `fuera-de-lista` tras el gesto | antes del gesto | riesgos (`leer(tras)`) |
| 6 | `.renombrado(op)` | el diagnostico lleva `{op}` y el azar no se inyecta | riesgos: `con_nonce` puro y probado |
| 7 | M2 del lote como mutante equivalente | `aprobar_lote_confirmado` es pub y admite vistas None | riesgos: test por la biblioteca |

## 4. Decisiones por defecto (lo mas seguro)

- D1. Cada version ata el `tarea.md` de ahora mas los argumentos; pedir-cambios ademas el blob del plan y el contenido normalizado a LF.
- D2. Camino de terminal sin cambios (el agente sigue liberando la suya y pidiendo cambios; reasignar y dependencias siguen exigiendo persona por terminal); panel sin cambios.
- D3. N=1; pedir-cambios sin `--vistas` ni `--origen`; `--hito` sigue `confirmar-solo-tarea`.
- D4. Fetch antes del gesto (lo da `previo_confirmado`) y otro tras el gesto; comprobacion final `exigir_version` en `aplicar` en cada reintento del CAS.
- D5. Antes del gesto: `version-cambiada`, cerrojo ocupado y `fuera-de-lista`. `sin-publicar`, `activa` y `requiere-persona` salen tras el gesto, sin escribir (necesitan saber quien es).
- D6. `exigir_version` tras los rechazos por estado y antes de cualquier sin-cambios.
- D7. Textos al catalogo es/en; referencia regenerada.
- D8. `dejar_en` con la misma firma; `dejar_en_con` nueva; las ordenes reciben `c` como `orden_criterios`.
- D9. `Desafio::nuevo(op, verbo, tareas)` sobre `con_nonce`.
- D10. No se trocea.
- D11. `sin_persona` propio por verbo; un token de agente tras el gesto da `rechazada motivo=identidad rol=persona` sin escribir.

## 5. Riesgos

| # | Riesgo | Contencion |
|---|---|---|
| R1 (alta) | firma de un verbo vale para otro | `verbo=` firmado (enum cerrado); test de pedir-cambios; `una_firma_de_un_verbo_no_vale_para_otro` |
| R2 (alta) | el despacho ignora `--confirmar so` y el agente escribe por terminal | test por el binario con la clave canario en las cuatro |
| R3 | TOCTOU gesto-escritura | `con_version`/`exigir_version` en `aplicar`; unitarios y test con `durante` |
| R4 | romper terminal o tests ajenos | D2, D8; `n20_*`, `c1..c12`, `d1a_*`, dependencias (solo `None` en `tests/dependencias.rs:51`) |
| R5 | version-cambiada falso (mayusculas, CRLF) | normalizacion en un sitio; tests con `BETO` y `\r\n` |
| R6 | gesto gastado en rechazo previsible | D5 |
| R7 | cerrojo soltado antes de escribir | `Previo` vive hasta el final |
| R8 | fetch sin gesto por el agente | aceptado en la 265 (adenda D2) |
| R9 | referencia desfasada | `referencia_publicada_es_la_generada` |

Estados intermedios: antes del gesto solo refs remotas y cerrojo; tras el gesto, transaccion atomica. Compatibilidad: sin formatos nuevos; texto firmado de los verbos existentes igual. Vuelta atras: revertir.

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel |
|---|---|---|
| `previo_confirmado`, `Previo` | `presencia.rs:453`, `:422` | nucleo previo al gesto via `previo_de_tarea` |
| `presencia::Verbo` | `presencia.rs:102` | verbos ya declarados |
| `ciclo::con_persona` | `ciclo/mod.rs:464` | se parte en `previo_de_tarea` |
| `version_de_tarea`, `exigir_version` | `ciclo/operacion.rs` | `pub(crate)` para las cuatro, sin copiar |
| `presencia::version_de` | `presencia.rs:544` | blob del plan |
| `sacar_confirmar`, `uso`, `con_confirmacion` | `presencia.rs`, `lib.rs:863` | despacho como `lib.rs:350-363` |
| `destino_de` | `ciclo/mod.rs:624` | tambien en `leer(tras)` de reasignar |
| `paso_dejar`, `paso_dependencias`, `paso_pedir_cambios`, `en_seco_y_publicada` | ciclo y plan | mismos pasos tras el gesto |
| `fichero_o_uso` | `plan/mod.rs:206` | extraido a `leer_cambios` |
| `Entorno { quien: &confirmado, ..*e }` | `plan/mod.rs:563` | mismo truco |
| dobles de test (`Fijo`, `Registro`, `FirmaDesechable`, `Tokens`, `no_conceden`, `concedida`, `resolver`, `huella`, `clon_github`, `editar`, `cambiar_estado`, `firmado_aislado`, `motivo_del_canario`) | `tests/comun`, `tests/aprobar.rs` | todos los tests nuevos |

Nuevo: `previo_de_tarea` (generaliza en vez de una cuarta copia), `dejar_en_con`, `pedido`/`pedido_cambios` (un sitio por texto atado), `con_nonce`, `pedir_cambios_confirmado`, tres `*_SIN_PERSONA`.

## Zonas

- `crates/tc2/src/lib.rs`
- `crates/tc2/src/presencia.rs`
- `crates/tc2/src/ciclo/mod.rs`, `crates/tc2/src/ciclo/operacion.rs`, `crates/tc2/src/ciclo/liberar.rs`, `crates/tc2/src/ciclo/dependencias.rs`
- `crates/tc2/src/plan/mod.rs`, `crates/tc2/src/plan/aprobar.rs`
- `crates/tc2/src/i18n/catalogo/` (ciclo, plan, presencia y donde este `QUE_FINISH`)
- `docs/referencia.md`, `docs/referencia.en.md`
- `docs/adr/F11-2-panel-puesto-de-trabajo.md`, `docs/adr/F11-1-panel-web.md`
- tests: `crates/tc2/tests/{liberar,dependencias,aprobar,terminar,presencia}.rs` y unitarios de presencia, liberar, dependencias y aprobar

## Plan de pruebas

Criterio 1 (las cuatro rechazan sin firma valida sin escribir):
- Biblioteca con `no_conceden()`, agente como `quien`: `tests/liberar.rs::t291_liberar_y_reasignar_sin_firma_no_escriben`, `tests/dependencias.rs::t291_dependencias_sin_firma_no_escribe`, `tests/aprobar.rs::t291_pedir_cambios_sin_firma_no_escribe`: linea exacta (`approve` en pedir-cambios), huella intacta tras fetch previo, un `confirmar <verbo> TASK-001`, sin token ni resolver.
- Binario: `tests/aprobar.rs::t291_confirmar_so_por_el_binario_en_las_cuatro` con `firmado_aislado` y `motivo_del_canario()`: las cuatro dan `rechazada id=TASK-001 motivo=<canario>`, codigo 3, huella intacta; usos `confirmar-invalido`, `argumentos-de-mas` (pedir-cambios con `--vistas`), `confirmar-solo-tarea` (`--hito`).
- Mutantes: quitar `sacar_confirmar` del despacho; `dejar_en_con` ignora `c`; `pedir_cambios_confirmado` con `(e.quien)()`.

Criterio 2 (reasignar y dependencias con version remota distinta -> version-cambiada antes del gesto):
- `t291_reasignar_version_remota_distinta_no_pide_el_gesto` y `t291_dependencias_version_remota_distinta_no_pide_el_gesto` (calcan `t265` de criterios): `editar` desde otro clon; rechazo sin gesto; control positivo al relanzar.
- `t291_pedir_cambios_plan_remoto_distinto_no_pide_el_gesto`.
- `t291_reasignar_con_la_tarea_cambiada_durante_el_gesto_no_escribe` (`Fijo.durante`).
- Unitarios `con_version_solo_escribe_lo_confirmado` en liberar, dependencias y aprobar (`EnMemoria`): version correcta escribe, otra no, `None` como hoy; carla con version de beto no; `BETO` frente a `beto` escribe; `\r\n` frente a `\n` escribe.
- `reasignar TASK-001 nadie --confirmar so` -> `fuera-de-lista` sin gesto.
- Mutantes: quitar `exigir_version` de cada `aplicar`; comparar consigo misma; `traer` tras el gesto; version sin login; sin `poner`; sin minusculas; sin `replace("\r\n")`; `destino_de` solo en `paso_dejar`.

Criterio 3 (pedir-cambios firma `verbo=pedir-cambios`):
- `tests/aprobar.rs::t291_pedir_cambios_confirmado_firma_su_verbo` con `FirmaDesechable` y `Tokens` de persona: `approve ok ... ronda=1`, un `confirmar pedir-cambios TASK-001`, ningun `confirmar approve`, `cambios-pedidos-1.md` publicado.
- Mutantes: `Verbo::Approve` en `pedir_cambios_confirmado`; `nombre()` de PedirCambios = "approve".

Remanentes de la 265:
- M2 lote: `tests/aprobar.rs::t291_no_pendiente_del_lote_solo_cuenta_tras_el_fetch` (biblioteca, vistas None): TASK-002 planificada en `a` y pendiente en origin -> `version-cambiada`, sin gesto; mata `if lote`.
- M2 finish: `tests/terminar.rs::t291_rama_solo_en_origin_da_version_cambiada_y_luego_el_gesto`: primera vez `version-cambiada` sin gesto; relanzado, un `confirmar finish TASK-001 <punta>`; mata `if version == "-"`. Respalda M1.
- Observacion: `QUE_*` actualizados y referencia regenerada.
- Azar: `presencia::tests::sin_azar_la_linea_es_de_la_orden` (`con_nonce("approve", PedirCambios, .., None)` -> `comando == "approve"`, `op=approve`).

Regresiones verdes: `t1_*`, `t2_*`, `t258_*`, `t265_*`, `confirmado_escribe_y_con_la_tarea_cambiada_no`, `n20_*`, `c1..c12`, `uso_y_json`, dependencias, `d1a_pedir_cambios_y_plan_abre_la_ronda_2`, `una_firma_de_un_verbo_no_vale_para_otro`, dorado.

Verificacion: `tc2 verificar --perfil rapida`, clippy, fmt; mutantes del implementador y del revisor.

Duracion estimada: 140 min

(implementacion ~65, verificacion ~50, revision y cierre ~25; la parte a de la 265 se estimo en 150 y tardo 86.)

## Troceo

No se trocea: pasa de 60 min solo por la verificacion y el cierre, fijos por entrega. Partir en b1 (liberar, reasignar, dependencias) y b2 (pedir-cambios y remanentes) costaria ~75 min mas y dejaria `previo_de_tarea`, el despacho, `USO_*`/`QUE_*` y la referencia a medias (con `CONFIRMAR_SOLO_TAREA` y `USO_APPROVE` desfasados hasta b2). Decision por defecto de la cadena autonoma (lo recomendado).
