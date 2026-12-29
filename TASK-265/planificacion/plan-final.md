# Plan final: TASK-265 (N2 del ADR F11-2), parte a. Desafio con verbo y fetch con version-cambiada antes del gesto

**Alcance troceado (D10, lo recomendado):** esta tarea implementa solo la parte a (secciones 1.1, criterios 2 y 3 sobre approve, finish y criterios/ronda-extra). La parte b (1.2: pedir-cambios, reasignar, liberar, dependencias) pasa a la TASK-291 y la parte c (1.3: confiar, init, actualizar --plan, pendiente de la decision D7 de Carlos) a la TASK-292. Las secciones 1.2 y 1.3 se conservan como contexto de esas tareas; el criterio 1 de la TASK-265 («cada orden rechaza sin firma valida») queda cubierto aqui para approve, finish, criterios y ronda-extra (ya existentes) y para las ordenes nuevas en 291 y 292.

Ronda 1. Arquitectura y riesgos escritos por el mismo agente en una sola pasada junto con la unificacion: los desacuerdos son reales entre los dos enfoques, pero no salen de dos lecturas independientes.

## 0. Base verificada (develop b3bc65d2)

- El texto firmado ya lleva el verbo: `Desafio::texto()` (`presencia.rs:128-135`) escribe `tc2-confirmacion\nverbo=<op>\n` + `tarea=<id> version=<v>` + `nonce=`. Lo desfasado es el comentario de `:126`. El problema real: `Desafio::nuevo(verbo: &str, ..)` recibe el `op`; `approve --pedir-cambios` firmaria `verbo=approve`, y la lista no esta cerrada.
- Tres copias del esquema cerrojo -> version sin traer -> desafio -> gesto -> `quien_confirmado`: `ciclo::con_persona` (`ciclo/mod.rs:463-486`, trae tras el gesto), `plan::aprobar_lote_confirmado` (`plan/mod.rs:515-591`, fetch dentro de `paso_aprobar_version` tras el gesto), `terminar::terminar_confirmado_con_tokens` (`terminar/mod.rs:149-191`, sin fetch antes del gesto por D2 de TASK-258).
- Comprobacion tras el gesto ya en su sitio: `operacion::exigir_version` (`operacion.rs:113`), `Aprobar::con_version` (`plan/aprobar.rs:186`), `integrar` (`terminar/mod.rs:486`).

| Orden | Hoy exige persona | `--confirmar so` hoy |
|---|---|---|
| `approve --pedir-cambios` | no (`PedirCambios::nueva` admite agente) | `uso motivo=confirmar-solo-tarea` |
| `reasignar` | `requiere-persona` en la operacion (TASK-286) | `argumentos-de-mas` |
| `liberar` | solo sobre ajena | `argumentos-de-mas` |
| `dependencias` | `exigir_persona` por TTY | `argumentos-de-mas` |
| `confiar` | `exigir_persona`, almacen local | `uso motivo=argumentos` |
| `init` | no (solo `--aplicar-puertas` via `plataforma::exigir_persona`) | opcion desconocida |
| `actualizar --plan` | no | opcion desconocida |

Conflicto con «nada de red antes del gesto» (TASK-245 `presencia.rs:21-24`, D6 de TASK-258) frente a la pieza 2.4 de F11-2 (fetch antes del gesto). La huella de los tests (`tests/comun/mod.rs:237`) no se mueve con un fetch sin cambios remotos: los tests existentes siguen verdes; cambia la regla escrita (adenda).

## 1. Enfoque

### 1.1 Nucleo comun en `presencia.rs` (parte a)
1. `pub enum Verbo` cerrado (`Approve`, `PedirCambios`, `Finish`, `Criterios`, `RondaExtra`, `Reasignar`, `Liberar`, `Dependencias`, `Confiar`, `Init`, `Actualizar`) con `nombre()` y `TODOS`; `Desafio::nuevo(verbo: Verbo, tareas)`. Texto de los verbos existentes byte a byte igual; los de repo escriben `objeto=<clave|repo> version=<v>`.
2. `pub fn previo_confirmado(c, (op, verbo, ids), sin_persona, leer, traer, vistas)`: `tomar_confirmacion`; `antes = leer()` sin red; `traer()`; `ahora = leer()`; compara cada version de `ahora` con su vista (`--vistas` o `antes`): si difiere, `rechazada motivo=version-cambiada` con el id, sin desafio ni gesto (mensaje nuevo `VERSION_REMOTA_CAMBIADA`); `Desafio::nuevo(verbo, ahora)` y `quien_confirmado`; devuelve `{cerrojo, quien, versiones, nonce}`.
3. `con_persona`, `aprobar_lote_confirmado` (pendiente y version del plan tras el fetch; `LOTE_VERSION_VISTA` con `--vistas`) y `terminar_confirmado` (`version_de_la_rama`; `sin-punta` tras el fetch) sobre `previo_confirmado`. La comprobacion tras el gesto no se toca.
4. Comentario de `presencia.rs:126` y cabecera del modulo al dia.

### 1.2 Ordenes de tarea (parte b)
Despacho en `lib.rs` con `sacar_confirmar`: `liberar`/`reasignar` -> `ciclo::dejar_en(.., Some(c))`; `dependencias` -> `orden_dependencias(.., Some(c))`; `approve TASK-NNN --pedir-cambios <f> --confirmar so` -> `pedir_cambios_confirmado` nuevo (`--hito` sigue `confirmar-solo-tarea` con texto corregido).

| Orden | Version |
|---|---|
| dependencias | `version_de_tarea(md, "quitar=a,b;poner=c")` |
| reasignar | `version_de_tarea(md, "reasignar=<login>")` |
| liberar | `version_de_tarea(md, "liberar")` |
| pedir-cambios | `version_de(plan-final + "\n" + contenido)` |

Tras el gesto: `con_version(Option<&str>)` en `CambiarDependencias`, `Liberar`, `Reasignar` y `PedirCambios`, via `exigir_version`. El camino de terminal no cambia. `paso_dejar` se parte para usar el `principal` del `traer` de `previo_confirmado`.

### 1.3 Ordenes de repo (parte c)
| Orden | Version | Antes del gesto | Tras el gesto |
|---|---|---|---|
| `confiar <clave> --confirmar so` | huella del cierre (`confianza/mod.rs:303`) | se calcula | se recalcula antes de guardar; si difiere, `version-cambiada` |
| `init --confirmar so` | hash de las lineas `accion` del inventario | inventario y hash | se repite: si difiere `version-cambiada`, si no `aplicar` |
| `actualizar --plan <h> --confirmar so` | `h` (`Plan::hash`) | `aplicar::validar`; `plan-distinto` antes del gesto | aplicar |

`actualizar` no hace fetch. Necesitan `con_confirmacion` fuera de `de_una_tarea`. Bloqueo: sin `personas.yml` (repo nuevo o 0.16) `quien_confirmado` falla (D7).

## 2. Desacuerdos

| # | Arquitectura | Riesgos | Gana |
|---|---|---|---|
| 1 | firmar la version remota tras el fetch | comparar con lo visto y rechazar si difiere | riesgos (criterio 2 y pieza 2.4) |
| 2 | `objeto=` para todos | ni un byte distinto en los existentes | las dos por ambito |
| 3 | fetch antes del gesto | ninguna red antes del gesto | arquitectura con contencion (sin token, sin escribir la rama de estado; adenda) |
| 4 | init/actualizar sin lista con cuenta verificada | fallar cerrado | riesgos por defecto (D7) |
| 5 | `Verbo` enum | - | arquitectura |

## 3. Decisiones por defecto (lo mas seguro)

- D1. Vista implicita: la version del clon antes del fetch; con `--vistas` (solo approve) la dada. Distinta de la remota: `version-cambiada` antes del gesto, sin token y sin escribir.
- D2. `git::traer` antes del gesto en todas las ordenes de tarea confirmadas (tambien approve, finish, criterios, ronda-extra), tras tomar `confirmacion.lock`; la comprobacion tras el gesto se mantiene. Adenda en F11-2 (pieza 2) y nota en la adenda TASK-258 de F11-1.
- D3. `pedir-cambios` firma `verbo=pedir-cambios`; ningun verbo comparte nombre.
- D4. Cada version ata tambien los argumentos.
- D5. Ordenes nuevas de N=1; sin lote ni `--vistas` hasta N5.
- D6. Camino de terminal y panel sin cambios.
- D7. Ordenes de repo confirmadas exigen persona de `personas.yml`; sin lista, `rechazada motivo=identidad rol=persona` antes del token. Admitir la cuenta verificada sin lista queda para decision de Carlos antes de la parte c.
- D8. `actualizar --plan` sin fetch y con `plan-distinto`; `confiar` sin fetch.
- D9. Textos nuevos al catalogo es/en (`VERSION_REMOTA_CAMBIADA`, `CONFIRMAR_SOLO_TAREA`, `CONFIRMAR_INVALIDO`, `USO_*`, `*_SIN_PERSONA`).
- D10. Trocear en a, b y c; empezar por a.

## 4. Riesgos

| # | Riesgo | Contencion |
|---|---|---|
| R1 (alta) | Hello no ensena el verbo; facial vale presente | verbo y argumentos firmados, nonce, verificacion en proceso, cerrojo, N=1, ordenes de tarea reversibles; parte c necesita D7 |
| R2 (alta) | firma de un verbo vale para otro | `verbo=` firmado y enum cerrado; test con clave desechable |
| R3 | el agente provoca un fetch sin gesto | mismas credenciales que `tc2 status`, sin token ni escritura; adenda |
| R4 | rechazo falso con copia vieja | antes del gesto, mensaje de relanzar |
| R5 | TOCTOU entre gesto y escritura | `con_version` dentro de `aplicar` en cada reintento; `integrar` en finish |
| R6 | cerrojo tomado durante el fetch | plazos de git; `confirmacion-ocupada` sin dialogo |
| R7 | romper el camino del agente | D6; tests `n20_*` y de pedir-cambios intactos |
| R8 | compatibilidad | sin formatos nuevos; texto firmado identico para verbos existentes |

Estados intermedios: antes del gesto solo se mueven refs remotas y el cerrojo; tras el gesto, transaccion atomica. Vuelta atras: revertir commits.

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel |
|---|---|---|
| `presencia::Desafio` | `presencia.rs:89-136` | cambia el tipo del verbo; texto igual |
| `tomar_confirmacion`, `quien_confirmado`, `version_de`, `version_del_plan`, `version_de_la_rama`, `sacar_confirmar`, `uso` | `presencia.rs` | se reutilizan |
| `ciclo::con_persona` | `ciclo/mod.rs:463` | precedente (TASK-261), sobre `previo_confirmado` |
| `operacion::version_de_tarea` / `exigir_version` | `operacion.rs:105/113` | pasan a liberar, reasignar, dependencias |
| `version_vista` / `pendiente` | `plan/mod.rs` | lote de approve |
| `integrar` | `terminar/mod.rs:486` | no se toca |
| `git::traer` | `git/mod.rs:70` | se reutiliza |
| `con_confirmacion` y despacho | `lib.rs:863`, `:350-363` | patron de despacho |
| `Plan::hash`, `aplicar::validar` | migrar | version de actualizar |
| huella de confianza | `confianza/mod.rs:303` | version de confiar |
| dobles `Fijo`, `Registro`, `FirmaDesechable`, `Tokens`, `no_conceden`, `otro_clon`, `editar`, `huella` | `tests/comun` | tests nuevos |

Nuevo: `presencia::Verbo` (con `&str` pedir-cambios heredaba approve; no es `panel::accion::Verbo`, que es el contrato HTTP); `previo_confirmado` (une las tres copias, unico sitio del fetch y la comparacion previa); `VERSION_REMOTA_CAMBIADA`; `con_version` en cuatro operaciones con `exigir_version` compartido.

## Zonas

- Parte a: `crates/tc2/src/presencia.rs`, `crates/tc2/src/ciclo/mod.rs`, `crates/tc2/src/plan/mod.rs`, `crates/tc2/src/terminar/mod.rs`, `crates/tc2/src/i18n/catalogo/presencia.rs`, tests `crates/tc2/tests/{presencia,aprobar,terminar,criterios}.rs` y `tests/comun/presencia.rs`, `docs/adr/F11-2-panel-puesto-de-trabajo.md`, `docs/adr/F11-1-panel-web.md`.
- Parte b: `crates/tc2/src/lib.rs`, `crates/tc2/src/plan/{mod,aprobar}.rs`, `crates/tc2/src/ciclo/{mod,liberar,dependencias,operacion}.rs`, catalogo `{ciclo,plan,presencia}` y referencia, tests `{liberar,dependencias,aprobar}.rs`.
- Parte c: `crates/tc2/src/lib.rs`, `crates/tc2/src/confianza/mod.rs`, `crates/tc2/src/init/{mod,inventario}.rs`, `crates/tc2/src/migrar.rs`, catalogo `{confianza,init,actualizar}`, tests `{init,actualizar_proyecto}.rs` y unitarios de confianza.

## Plan de pruebas

Criterio 1 (cada orden rechaza sin firma valida): por orden, test con `no_conceden()`: linea `<op> rechazada id=.. motivo=<m>`, huella sin cambios, `confirmar <verbo> <id>` una vez, token y resolver ninguna. Parte b: `t265_reasignar_y_liberar_sin_firma_no_escriben`, `t265_dependencias_sin_firma_no_escribe`, `t265_pedir_cambios_sin_firma_no_escribe`; parte c: equivalentes. Por el binario: tabla en `confirmar_so_por_el_binario_va_al_camino_confirmado` con el motivo del canario. Mutantes: despacho que ignora `--confirmar so`; `quien` del entorno.

Criterio 2 (version remota distinta -> version-cambiada antes del gesto): parte a, `t265_version_remota_distinta_no_pide_el_gesto` en aprobar (plan v2 desde `otro_clon`), terminar (push desde otro clon) y criterios (`editar`): `version-cambiada`, `confirmar` 0, token 0. Parte b: igual para reasignar y dependencias. Mutantes: quitar la comparacion; `traer` tras el gesto; comparar `ahora` consigo misma. Los tests de cambio tras el gesto (`t1_3`, `t258_*`, `confirmado_escribe_y_con_la_tarea_cambiada_no`) siguen verdes.

Criterio 3 (el desafio nombra el verbo): `presencia::tests::cada_verbo_firma_su_nombre` (todos los `Verbo::TODOS`, nombres distintos); test dorado del texto de approve y finish byte a byte; `tests/presencia.rs::una_firma_de_un_verbo_no_vale_para_otro` con clave desechable real; parte b: `confirmar pedir-cambios TASK-001 <v>`. Mutantes: quitar `verbo=`; `PedirCambios` -> "approve"; version de reasignar sin login.

Verificacion de cada entrega: `tc2 verificar --perfil rapida` (~50 min), clippy, fmt.

## Troceo

Hecho al planificar: parte a en esta tarea; parte b en TASK-291 y parte c en TASK-292 (ambas dependen de TASK-265).

### Parte a (esta tarea)

`presencia::Verbo` (cerrado, con los 11 verbos para que b y c solo lo usen) y `previo_confirmado`; reescritura de `con_persona`, `aprobar_lote_confirmado` y `terminar_confirmado` sobre el; mensaje `VERSION_REMOTA_CAMBIADA`; comentario y cabecera de `presencia.rs`; adenda TASK-265 en F11-2 (pieza 2, D2) y nota en la adenda TASK-258 de F11-1. Tests: `t265_version_remota_distinta_no_pide_el_gesto` en aprobar, terminar y criterios; `cada_verbo_firma_su_nombre`; test dorado de approve y finish; `una_firma_de_un_verbo_no_vale_para_otro`. Sin regresiones en `t1_*`, `t2_*`, `t258_*` ni en los tests de lote.

Duracion estimada: 150 min

(implementacion ~70, verificacion completa ~50, revision y cierre ~30. Pasa de 60 solo por la verificacion y el cierre; el nucleo comun no se puede partir mas sin dejar tres copias del esquema a medias.)