# Plan final: TASK-258. finish por POST del panel con una tarea y la punta de la rama exigida

- feature, carril funcionalidad, complejidad simple. Depende de TASK-246 (en develop). Precedentes: TASK-245, TASK-285, TASK-266.
- Roles arquitectura y riesgos consolidados por el unificador en una sola pasada (no hay salidas separadas por rol; las posturas se reconstruyen y atribuyen aqui).

## Estado actual (evidencia)

1. El POST del panel rechaza hoy todo finish: `panel/servidor.rs:621-625` da `400 verbo-invalido` (decision 1 de la adenda TASK-246 de F11-1, `F11-1-panel-web.md:522`; su seguimiento, `:557`, es esta tarea).
2. La accion ya limita finish a una tarea: `panel/accion.rs:161` (`uso motivo=id-invalido`, test `accion.rs:477-481`); lanza `tc2 finish TASK-NNN --confirmar so` sin `--vistas` (`:184`).
3. `panel/trabajo.rs:174` calcula `dialogos = vistas.len() + 1`, valido para approve; finish sella `Sello::Normal` (un dialogo).
4. El desafio de finish firma una punta que nadie vuelve a exigir: `terminar_confirmado_con_tokens` (`terminar/mod.rs:159-166`) lee `presencia::version_de_la_rama` (sin fetch: `origin/<rama>`, si no `refs/heads/<rama>`, si no `-`) y firma `tarea=<id> version=<v>`; luego `paso` hace `git::traer` e `integrar` -> `merge_de_la_rama` cierra con el `head` traido sin compararlo. Hueco: tras el gesto alguien empuja X y lo mergea `--no-ff`; finish cierra con X. Con `-` el desafio se firma igual (`presencia.rs:371`).
5. El camino confirmado solo cierra en `modo_revision: local` (`:345-350`), pero el hotfix (`base == main`) va a `hotfix::integrar` -> `integrar_pr`, merge en main con el sha de la API.
6. Patron existente: `plan/aprobar.rs:201-211` (`version-cambiada`), `ciclo/operacion.rs:113-135` (`exigir_version`), doble `Fijo.durante` (`tests/comun/presencia.rs:56-79`).
7. `lote fin` (`lote/mod.rs:37-44`) queda fuera de alcance.

## Enfoque

1. `terminar/mod.rs`: `paso(e, id, tokens, confirmado: bool)` -> `paso(e, id, tokens, confirmada: Option<&str>)` (`None` terminal, `Some(punta)` confirmado); `confirmado && ...` -> `confirmada.is_some() && ...`.
2. `terminar_confirmado_con_tokens`: si `version_de_la_rama` da `-`, `rechazada motivo=sin-punta` sin pedir el gesto ni traer nada. La version del Desafio es la misma que se pasa a `paso`.
3. `paso`, con `(rama, base)`: si `confirmada.is_some() && base == MAIN`, `rechazada motivo=carril-no-soportado` con texto nuevo `HOTFIX_CONFIRMADO`, antes de `hotfix::integrar` (D3).
4. `integrar`: recibe `confirmada`; en `(_, Ok(Some((head, merge))))`, si `Some(c)` y `head != c`, `Err` con `rechazada motivo=version-cambiada rama=<r>` y texto nuevo `PUNTA_CAMBIADA` (`{id} {rama} {confirmada} {actual}`), antes de `tras_el_merge`. Una sola lectura (la que cierra). `Ok(None)` igual.
5. `panel/servidor.rs::post_trabajo`: verbos `approve` y `finish`; finish con `tareas.len() != 1` -> `400 tareas-invalidas` sin llamar a `Trabajos::lanzar`. `PedidoTarea.version` pasa a `Option<String>` con `#[serde(default)]`: obligatoria en approve (si falta, `400 cuerpo-invalido`); en finish debe faltar o ser null (con valor, `400 cuerpo-invalido`); la Vista interna de finish lleva `version: "-"`. Se lanza con el Verbo correspondiente, no `Verbo::Approve` fijo.
6. `panel/trabajo.rs::lanzar`: dialogos segun verbo via nuevo `Verbo::dialogos(n)` en `accion.rs` (approve `1 + N`, finish `1`); doc de `Trabajo.verbo` al dia.
7. i18n: `PUNTA_CAMBIADA`, `SIN_PUNTA`, `HOTFIX_CONFIRMADO` en `i18n/catalogo/presencia.rs`, es/en.
8. Docs: adenda TASK-258 en `docs/adr/F11-1-panel-web.md` (contrato nuevo del POST y limites), ajuste de la decision 8 de esa adenda y de la doc del modulo `panel/accion.rs`. La UI no entra (D5).

## Reutilizacion (Regla 4D)

| Existe | Donde | Reutilizacion |
|---|---|---|
| `presencia::version_de_la_rama` | `presencia.rs:389` | sin cambios; el rechazo de `-` va en quien llama |
| `Desafio`, `quien_confirmado`, `tomar_confirmacion`, `rechazo_de` | `presencia.rs` | sin cambios |
| `merge_de_la_rama` | `terminar/mod.rs:507` | su `head` es lo que se compara; sin otra lectura |
| motivo `version-cambiada` | `plan/aprobar.rs`, `ciclo/operacion.rs` | mismo motivo para que `trabajo::clasificar` y la bandeja lo traten igual; texto nuevo (habla de rama) |
| motivo `carril-no-soportado` | `revision::rama_y_base` | reutilizado para el hotfix confirmado; texto nuevo |
| rechazo del camino confirmado | `terminar/mod.rs:345-350` | misma forma y sitio |
| limite N<=1 en la accion | `accion.rs:161` | segunda barrera |
| `post_trabajo`, `Trabajos::lanzar`, `Lanzado` | `servidor.rs:603`, `trabajo.rs:149` | se extienden |
| `Verbo::orden` | `accion.rs:70` | `Verbo::dialogos` a su lado |
| dobles `Fijo.durante`, `mergear_a_mano`, `en_revision_local`, `finish_confirmado`, `Apunta`, `post_de` | tests | base de los tests nuevos; `Apunta` se amplia con el Verbo |

Lo nuevo: tres textos i18n, `Verbo::dialogos` y el parametro `confirmada`.

## Zonas

- `crates/tc2/src/terminar/mod.rs` y `crates/tc2/tests/terminar.rs`
- `crates/tc2/src/panel/servidor.rs` (y sus tests)
- `crates/tc2/src/panel/trabajo.rs`
- `crates/tc2/src/panel/accion.rs`
- `crates/tc2/src/i18n/catalogo/presencia.rs`
- `crates/tc2/tests/panel_servidor.rs` (aserccion de finish -> 400 en `:897-903`)
- `docs/adr/F11-1-panel-web.md`

No se tocan: `presencia.rs`, `lib.rs`, `lote/`, `web/`, `estado/`.

## Desacuerdos entre roles

1. Fetch antes del gesto: arquitectura lo pedia (pieza 2.4 de F11-2); riesgos se opone (TASK-245/285 fijan nada de red antes del gesto, lo prueban t1 y t2_1 con la huella; un agente provocaria trafico sin gesto). Gana riesgos: la revalidacion tras el fetch basta; el fetch previo es de N2.
2. Donde revalidar: en el punto de uso con el `head` de `merge_de_la_rama` (riesgos), no tras `git::traer` (dos lecturas). Gana riesgos.
3. Hotfix confirmado: rechazarlo (riesgos) en vez de comparar el sha del PR. Gana riesgos (D3).
4. Version vista en el POST de finish: no exponerla ni `--vistas` (riesgos). Gana riesgos (D4); queda para N2/N5.

## Decisiones por defecto (lo recomendado, lo mas seguro)

- D1. finish por POST solo con exactamente 1 tarea: `400 tareas-invalidas` en el servidor sin lanzar; se mantiene `accion.rs:161`.
- D2. La punta se exige en el punto de uso y se compara con la firmada: `version-cambiada` sin escribir. Sin fetch antes del gesto.
- D3. Hotfix con `--confirmar so`: `carril-no-soportado` antes de integrar; se cierra desde terminal.
- D4. En el POST de finish, `version` falta o es null; con valor, `400 cuerpo-invalido`; en approve sigue obligatoria.
- D5. Solo backend; el boton en Accion queda para N5.
- D6. Punta `-`: `rechazada motivo=sin-punta` antes del gesto y sin traer nada.
- D7. `dialogos_esperados` de finish = 1.

## Riesgos y contencion

| # | Riesgo | Contencion |
|---|---|---|
| R1 (critico) | la punta cambia entre gesto y cierre y finish cierra con X | D2, T2.1 |
| R2 | hotfix confirmado mergea en main un sha no firmado | D3, T2.3 |
| R3 | desafio firmado con `-` | D6, T2.2 |
| R4 | lote de finish por POST | D1, T1.1 y T1.2 |
| R5 | rechazo falso por ref local vieja | falla cerrado; el fetch de paso actualiza y el reintento pasa; texto dice «vuelve a lanzar finish»; raiz en N2 |
| R6 | dialogos esperados erroneos | D7, aserccion en T1.1 |
| R7 | estados intermedios | todo rechazo nuevo va antes de la transaccion, del worktree y de develop; el cerrojo se suelta al salir |
| R8 | compatibilidad | terminal con `None` igual; approve por POST mismo contrato; el POST v1 solo se amplia |
| R9 | vuelta atras | revertir el commit; sin datos que migrar |

Limites aceptados (a la adenda): Hello facial vale «presente», no «quiso»; un tc2 compilado por el agente no queda contenido (TASK-257); el panel no muestra la punta antes del gesto.

## Plan de pruebas

Criterio 1 (finish por POST con N>1 se rechaza):
- T1.1 `panel::servidor::tests::post_de_finish_solo_con_una_tarea` (Apunta con `(Verbo, Vec<Vista>)`): finish con 2 tareas -> `400 tareas-invalidas` y Apunta vacio; 1 tarea con version -> `400 cuerpo-invalido`; 1 tarea sin version -> `202` con `dialogos_esperados: 1` y Apunta registra `Verbo::Finish`; approve sin version -> `400 cuerpo-invalido`.
- T1.2 `tests/panel_servidor.rs::post_como_curl_da_403_con_el_servidor_real` ajustado: finish con dos tareas -> 400 `tareas-invalidas`, refs sin cambios.
- Mutantes: quitar `len() != 1`; dialogos sin depender del verbo; lanzar siempre Approve; aceptar version en finish.

Criterio 2 (punta cambiada tras el gesto -> rechazo sin integrar):
- T2.1 `t258_finish_confirmado_con_la_punta_cambiada_tras_el_gesto_no_cierra`: `en_revision_local` + `mergear_a_mano`; con `Fijo { durante }` otro clon empuja X a la rama y lo mergea `--no-ff`; se espera `finish rechazada id=TASK-001 motivo=version-cambiada rama=<RAMA>`, `en-revision`, rama de estado sin cambios, registro con la punta P de antes.
- T2.2 `t258_finish_confirmado_sin_punta_no_pide_el_gesto`: sin worktree ni refs de la rama -> `motivo=sin-punta`, ningun gesto, huella intacta.
- T2.3 `t258_finish_confirmado_de_un_hotfix_no_integra`: hotfix local con confirmacion -> `carril-no-soportado`, sin conectar ni escribir.
- Control positivo: `t1_finish_confirmado_solo_cierra_con_la_confirmacion` sigue cerrando ok.
- Mutantes: quitar la comparacion; `!=` por `==`; quitar el rechazo de `-`; quitar el rechazo del hotfix; pasar `None` en vez de la punta.

Verificacion completa: fmt, clippy, `tc2 verificar --perfil rapida`. Prueba manual en Windows (al Resultado si se hace): POST de finish con una tarea local mergeada -> un dialogo y `finish ok`; con push y merge durante el dialogo -> `version-cambiada`.

Duracion estimada: 140 min

(implementacion ~60, verificacion completa ~50, revision y cierre ~30; dentro de la estimacion guardada 99-153.)

## Troceo

No se trocea: pasa de 60 min solo por la verificacion y el cierre; el cambio es pequeno y atomico. Publicar el criterio 1 sin el 2 dejaria el panel cerrando con una punta sin exigir (R1 abierto desde el navegador); el orden inverso no aporta nada. Dos verificaciones completas costarian mas. Decision por defecto de la cadena autonoma (lo recomendado).
