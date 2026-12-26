# Plan — TASK-261: Orden de tc2 para reescribir criterios de una tarea con permiso de la persona

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian. Llegaron las dos salidas completas. Los dos roles discrepan en varios puntos concretos —numeración de la ronda, qué ata la versión del desafío, si la orden basta sin endurecer los lectores—: no hay señal de contexto clonado.)

## Enfoque propuesto

Duracion estimada: 90 min

Dos órdenes nuevas de nivel superior, cada una como `Operacion` de la rama de estado, con la forma de sus precedentes más cercanos (arquitectura): `ciclo/dependencias.rs` para la de criterios y `ciclo/autorrevision.rs` para la de ronda extra. Las dos exigen persona, **sin vía «decisión anotada»** (decisión ya tomada, RR-04; riesgos CRÍTICO 2): por TTY con `identidad::exigir_persona`, o con `--confirmar so` (ADR F11-2, «Cómo cambian las tareas existentes»: «los dos criterios ganan "por TTY o `--confirmar so`"; el 2 lo usa la bandeja (N4)»).

### Criterios de aceptación con los que se trabaja

La propia TASK-261 no puede reescribir sus criterios con la orden que aún no existe (riesgos IMPORTANTE 4, «caso de arranque»). El implementador trabaja ya contra la redacción del ADR F11-2 con RR-04, y lo deja escrito en `## Resultado`:

1. Una orden de tc2 reescribe los criterios de una tarea no empezada (`planificada`, o `en-diseno` sin plan aprobado y sin ronda de brainstorm abierta), por TTY con rol persona o con `--confirmar so`, con commit firmado (test).
2. Una orden de tc2 anota una ronda extra en `## Rondas extra` con quién la autoriza, por TTY con rol persona o con `--confirmar so` (test).

La «o decisión anotada» del texto original desaparece (ver «Lo que necesita decisión de una persona»).

### Orden 1 — `tc2 criterios TASK-NNN --criterio "<texto>"... [--confirmar so]`

- **Nuevo** `crates/tc2/src/ciclo/criterios.rs`: `pub const NOMBRE: &str = "criterios"`, `pub struct CambiarCriterios` (`impl Operacion`).
- **Estados**: `PLANIFICADA` o `EN_DISENO`; con `t.plan_aprobado` → `rechazada motivo=plan-aprobado` (copia de la decisión de `dependencias.rs:137-147`, riesgos CRÍTICO 3). Todo lo demás (`en-curso`, `en-revision`…) → `por_estado`.
- **`en-diseno` con ronda abierta** → `rechazada motivo=ronda-abierta arreglo=tc2 approve TASK-NNN --pedir-cambios`. Se detecta con `plan::operacion::ronda_mayor` (operacion.rs:260), que ya devuelve `(n, peticiones, cerrada)`: se admite si `n == 0` o `cerrada`. Ver desacuerdo D1.
- **Las comprobaciones van en `aplicar`** (no solo antes), para que el reintento del CAS las repita sobre el estado fresco (riesgos, «Gesto concedido, push fallido»).
- **Validación**: la misma que `new` vía `alta::criterios_listos` (extraída, ver Regla 4D). Rechaza vacío, hueco de plantilla, repetido, caracteres de control **incluido `\n`** (alta.rs:82-89 ya no admite salto en criterios) y lo que rechaza `heuristica::Enunciado::validar` (`MAX_CRITERIOS = 12`). Con el salto rechazado y cada criterio prefijado por `- [ ] `, no se puede inyectar una sección (riesgos MENOR 8 queda cubierto por la reutilización; no hace falta regla nueva).
- **Escritura**: solo `## Criterios de aceptacion`, con `Cuerpo::poner_seccion` (cuerpo.rs:362) y el texto de `lista_de_criterios` (extraída de `con_enunciado`). Resto del cuerpo byte a byte. Sin fila en `## Transiciones`, como `dependencias`.
- **Sello**: `Sello::Firmado { trailers: vec![] }`, el mismo que ya usa `PedirCambios` (aprobar.rs:405-406). **Sin trailer `Tarea-Blob`** (ver D3).
- **`exige_red() -> true`**, `AnotacionConDueno` con `resto: None`, **sin `desde_anotacion`** (como `autorrevision`): nunca queda pendiente, así nadie la reaplica luego como agente (riesgos, «Pendiente sin red»).

### Orden 2 — `tc2 ronda-extra TASK-NNN "<motivo>" [--confirmar so]`

- **Nuevo** `crates/tc2/src/ciclo/ronda_extra.rs`: `pub const NOMBRE: &str = "ronda-extra"`, `pub struct AnotarRondaExtra`.
- **Estados**: `EN_CURSO` o `EN_REVISION` (los de `autorrevision`).
- **Motivo**: una línea; rechaza control/salto (misma regla de control que los criterios) y lo que rechace `ciclo::motivo_valido` (operacion.rs:90).
- **La línea**: `- Ronda extra autorizada por @<login> el <AAAA-MM-DD> — <motivo>`. `<login>` sale del `Quien` resuelto (TTY o confirmado), **nunca** de un argumento. **Sin número de ronda** (ver D2).
- **Añadir, no reemplazar** (riesgos, «Reemplazar en vez de añadir»): se añade detrás del último texto de la sección existente, conservando líneas y CRLF, con el helper extraído de `autorrevision.rs:84-100`. Si existe `## Ronda extra` (singular) y no la plural, se añade en esa; si no existe ninguna, se crea `## Rondas extra`.
- **Sello**: `Sello::Normal` (arquitectura; ver D4). `exige_red() -> true`, sin `desde_anotacion`.

### Quién (las dos órdenes)

- **TTY**: `identidad::exigir_persona(NOMBRE, &txt::<X>_SIN_PERSONA, (e.quien)())` (identidad.rs:713), como `paso_dependencias`. Sin TTY → `rechazada identidad rol=persona`.
- **`--confirmar so`**: patrón de `finish` confirmado de una tarea (terminar/mod.rs:146-172): `presencia::tomar_confirmacion` (toma `confirmacion.lock`, riesgos) → `estado::leer` → `Desafio::nuevo(NOMBRE, &[(id, version)])` → `presencia::quien_confirmado` → `Entorno` con `quien` fijado → paso de siempre.
- **`version` del desafío** = `presencia::version_de(Some(&format!("{tarea_md_actual}\n{texto_nuevo}")))`: ata a la vez el `tarea.md` base y el texto que se va a escribir (lista de criterios o línea de la ronda), leído una sola vez en memoria. `aplicar` la recalcula sobre el estado fresco y, si no coincide, `rechazada motivo=version-cambiada` (riesgos IMPORTANTE 6; ver D5). En la vía TTY no hay versión (`Option<String>` a `None`).

### Despacho

- `lib.rs` (341-368): dos brazos con el patrón de `approve`: `presencia::sacar_confirmar(&resto)` → `de_una_tarea(...)` o `de_una_tarea(..., |e| con_confirmacion(e, |c| ...))`. `con_confirmacion` (lib.rs:837) ya es genérico; solo cambia su comentario.
- `ciclo/mod.rs`: `pub mod criterios; pub mod ronda_extra;`, `orden_criterios` y `orden_ronda_extra` con el esqueleto de `orden_dependencias` (mod.rs:370): argumentos → `git::traer` → quién → operación en seco → `roadmap::transaccion_con_roadmap`. Sin `--criterio`: `uso motivo=sin-criterios`; sin motivo: `uso motivo=sin-motivo`.
- **El panel no se toca aquí**: `Verbo::RondaExtra` lo añade la N4/N5 del ADR F11-2, que ya depende de la TASK-261 (ver D6).

### Orden de construcción

1. Extracciones sin cambio de comportamiento (constantes, `lista_de_criterios`, `criterios_listos`, `anadir_a_seccion`); tests existentes de `alta`, `heuristica`, `cuerpo`, `ronda` y `autorrevision` en verde. (~15 min)
2. `ronda_extra.rs` + `orden_ronda_extra` + brazo de `lib.rs`, vía TTY. (~20 min)
3. `criterios.rs` con `Sello::Firmado` + `orden_criterios` + brazo, vía TTY. (~25 min)
4. `--confirmar so` en los dos brazos con la versión compartida. (~15 min)
5. Catálogo i18n es/en, referencia generada y `docs/guia.md`. (~15 min)

## Reutilizacion (Regla 4D)

Se reutiliza tal cual (sin tocar):

- `ciclo/dependencias.rs:137-147` — forma de estados admitidos y `plan-aprobado` (se copia la decisión, no el código; el rechazo usa el mismo `Fallo`/`por_estado`).
- `plan/operacion.rs:260` `ronda_mayor` — saber si hay ronda abierta; usos actuales: `plan`, `approve`, `plan guardar`.
- `tarea/cuerpo.rs:362` `Cuerpo::poner_seccion` — escribir la sección (usos: `autorrevision`, `resultado`, `dependencias`…).
- `identidad.rs:713` `exigir_persona` — vía TTY (usos: `approve`, `finish`, `dependencias`).
- `presencia.rs`: `sacar_confirmar` (397), `tomar_confirmacion`, `Desafio`, `quien_confirmado`, `version_de` (344) — vía `--confirmar so` (usos: `approve`, `finish`). No se añade nada a `presencia.rs`.
- `lib.rs:837` `con_confirmacion` — genérico ya.
- `estado/transaccion.rs` y `git/estado.rs:715` — `Sello::Firmado { trailers: vec![] }` ya existe (aprobar.rs:405, `PedirCambios`).
- `ciclo/operacion.rs:90` `motivo_valido`; `AnotacionConDueno`; `roadmap::transaccion_con_roadmap`.
- `hallazgos/ronda.rs:413` `rondas_extra` — no cambia; se usa como oráculo de los tests (la orden sube la cuenta en 1).

Se extrae (una sola regla en vez de dos copias):

- `alta.rs:74-115` → `pub(crate) fn criterios_listos(objetivo: &str, criterios: &[String]) -> Result<(), NoListo>`, llamada desde `Entrada::listo` y desde `CambiarCriterios::aplicar` (objetivo leído de la tarea, porque `validar` lo exige). Así los `motivo=` salen idénticos a los de `new` (arquitectura).
- `tarea/cuerpo.rs:160-167` (formateo inline de `con_enunciado`) → `fn lista_de_criterios(criterios: &[String]) -> String`, usada en `con_enunciado` y en la orden 1.
- `ciclo/autorrevision.rs:84-100` (añadir una línea al final de una sección conservando CRLF, o crearla) → `Cuerpo::anadir_linea(titulo, linea)` en `tarea/cuerpo.rs`, usada por `autorrevision` y por `ronda-extra`. Sin esta extracción la orden 2 sería una copia con pequeñas diferencias.
- `pub const CRITERIOS: &str = "Criterios de aceptacion"` en `tarea/cuerpo.rs` (junto a `AUTORREVISION`, cuerpo.rs:452), sustituyendo los literales de `estimacion/historico.rs:305`, `revision/mod.rs:779`, `tarea/cuerpo.rs` y la `const CRITERIOS` privada de `plan/heuristica.rs:72` (4 sitios, mecánico).
- `pub const RONDAS_EXTRA: &str = "Rondas extra"` en `tarea/cuerpo.rs`, usada en `hallazgos/ronda.rs:414` y en la orden 2 (`"Ronda extra"` sigue como lectura de compatibilidad).

Se crea nuevo, y por qué no sirve lo que hay:

- `ciclo/criterios.rs` y `ciclo/ronda_extra.rs`: no hay operación que escriba esas secciones; `dependencias` cambia otro campo (frontmatter) y `autorrevision` valida líneas 4D, no motivos ni quién.
- Textos de catálogo (`USO_CRITERIOS`, `USO_RONDA_EXTRA`, `CRITERIOS_SIN_PERSONA`, `RONDA_EXTRA_SIN_PERSONA`, `RONDA_ABIERTA`) en `i18n/catalogo/ciclo.rs`, siguiendo `USO_DEPENDENCIAS`/`DEPENDENCIAS_SIN_PERSONA`. Los demás `motivo=` se reutilizan (`plan-aprobado`, `estado-no-valido`, `identidad rol=persona`, `confirmar-invalido`, `confirmacion-*`, `version-cambiada`, los de `new`).

## Desacuerdos entre roles, y como se resuelven

- **D1 — `en-diseno` con ronda abierta.** Arquitectura recomienda la variante (c) «la orden cierra la ronda» escribiendo `cambios-pedidos-<n>.md` en la misma transacción (dos `Cambio` en el commit firmado). Riesgos acepta cerrar la ronda o admitir solo `planificada`. **Gana una variante más pequeña de la de arquitectura: rechazar con `motivo=ronda-abierta` y `arreglo=tc2 approve TASK-NNN --pedir-cambios`.** Motivo: deja el desajuste plan/criterios igual de imposible (no se reescribe con ronda abierta), reutiliza `ronda_mayor` y la orden de cierre que ya existe en vez de duplicar `PedirCambios` dentro de otra operación, y la operación escribe un solo fichero. Coste para la persona: una orden más, que ya tiene que lanzar ella. Admitir solo `planificada` (riesgos, opción mínima) se descarta porque dejaría fuera las `en-diseno` con ronda cerrada o sin ronda, que no tienen riesgo.
- **D2 — Número de ronda en la línea.** Arquitectura: `- Ronda <n>: …` con `n = tope + rondas_extra + 1`. Riesgos: el recuento sale mal con datos ya inflados (`TASK-011` tiene `- code-quality-reviewer — 4f79940` contado como ronda). **Gana riesgos: la línea no lleva número.** `rondas_extra` cuenta elementos, no números, así que el tope sube igual y no se escribe un dato que puede ser falso.
- **D3 — Trailer `Tarea-Blob` en el commit de criterios.** Arquitectura lo propone; riesgos avisa de que quien busque `Plan-Blob` por trailer no debe confundirse y de que hoy ningún lector verifica commits de criterios. **Gana no ponerlo**: sin lector que lo use es decorativo (riesgos CRÍTICO 1) y añade una constante y un formato de commit. El seguimiento S3 lo introducirá cuando haya quien lo lea.
- **D4 — ¿Commit firmado en la ronda extra?** Arquitectura: `Sello::Normal` (el criterio no lo pide; F1-16/F6-6). Riesgos pide que el lector cuente solo lo firmado en el carril. **Gana arquitectura en esta tarea**: firmar daría dos gestos con clave `-sk` en la bandeja y no sirve mientras el lector no lo verifique. Lo decide el seguimiento S1 junto con el endurecimiento del lector.
- **D5 — Qué ata la `version` del desafío.** Arquitectura: criterios → hash de la lista nueva; ronda extra → `version_de_la_rama` (punta del código). Riesgos: hash del texto nuevo y rechazo si el `tarea.md` base cambió. **Gana riesgos para las dos órdenes**: `version_de(tarea.md actual + texto nuevo)`, un solo helper privado compartido. Lo que se autoriza es lo que se escribe; atar la punta del código no impide escribir otra cosa con la firma de Carlos.
- **D6 — `Verbo::RondaExtra` en el panel.** Arquitectura lo mete en esta tarea con motivo fijo. **Se saca**: la N4/N5 del ADR F11-2 depende de la TASK-261 y es quien lanza el hijo `--confirmar so`; meterlo aquí obliga a tocar `Verbo::TODOS` y los tests del panel para un motivo fijo que N4 cambiará. Riesgos no se pronuncia.
- **D7 — Endurecer los lectores (riesgos CRÍTICO 1, «el riesgo que más me preocupa»).** Riesgos pide que `tope_efectivo` solo cuente líneas de la orden, o dejarlo escrito como hallazgo abierto. Arquitectura lo deja fuera («el lector ya existe y no cambia»). **Se resuelve como pide riesgos en su segunda opción**: fuera de esta tarea (seguimiento S1) y escrito en `## Resultado` como hallazgo abierto; el criterio 2 se da por cumplido como «la orden existe y escribe quién autoriza», **no** como «RR-04 cerrado para rondas extra». Motivo: corte por fecha/commit para 35 secciones escritas a mano y fixtures `corpus-016` alargan la tarea muy por encima de 90 min.
- **D8 — Vía TTY para la ronda extra (riesgos IMPORTANTE 7).** Riesgos se inclina por exigir solo `--confirmar so`. **Gana el ADR F11-2 (TTY o `--confirmar so`)**: es una decisión ya tomada y la debilidad es la misma que `approve`; la bandeja usará siempre `--confirmar so`. Queda como riesgo aceptado.

## Riesgos aceptados y que los contiene

- **El agente puede seguir escribiendo `## Rondas extra` a mano con git** (riesgos CRÍTICO 1). Contiene: nada en código en esta tarea; se escribe como hallazgo abierto en `## Resultado` y lo cierra S1. La orden da la vía legítima, que hoy no existe.
- **Los criterios de `tarea.md` no están sellados por `approve`** (riesgos CRÍTICO 3, edición a mano tras aprobar). Contiene: la orden rechaza `plan-aprobado`; la edición a mano posterior la cubre S3.
- **Quitar palabras de los criterios baja dominios y puertas de seguridad** (riesgos IMPORTANTE 5). Contiene: solo la persona puede reescribir, y en `planificada`/`en-diseno` sin ronda abierta las señales se calculan de nuevo en el `plan` siguiente con el texto nuevo, que la persona aprueba. No se añade el aviso de dominios antes/después.
- **Vía TTY tan débil como la de `approve`** (riesgos IMPORTANTE 7). Heredado; no empeora.
- **`estimacion.n` y `complejidad` quedan con los criterios viejos** (riesgos, campos derivados). Menor: el siguiente `plan` los recalcula.
- **Dos gestos con clave `-sk` en la orden 1** (Hello del desafío y firma del commit). Si el segundo se cancela no se escribe nada; el mensaje debe decir que falló la firma del commit (riesgos), reutilizando el texto de error de `approve`.
- **Sin orden para quitar una ronda extra** (riesgos, «Vuelta atrás»). Se deshace con `git revert` de la persona en la rama de estado; la orden propia es S2.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

**Criterio 1 — `tc2 criterios` (3 tests)**

1. Unitario de `CambiarCriterios::aplicar` en `ciclo/criterios.rs` (dobles `estado::prueba`), tabla: `planificada` → reescribe solo `## Criterios de aceptacion` y deja el resto byte a byte; `en-diseno` sin ronda y con `cambios-pedidos-1.md` → admite; `en-diseno` con ronda 1 abierta → `ronda-abierta`; `plan_aprobado` → `plan-aprobado`; `en-curso` → `estado-no-valido`; criterio repetido / con `\n` → motivo de `new`; y `op.sello() == Sello::Firmado { trailers: vec![] }`.
2. Integración en `crates/tc2/tests/criterios.rs` (modelo: `tests/dependencias.rs`): sin TTY → `rechazada identidad rol=persona` y la rama de estado no cambia; persona por TTY → commit en `taskcodetwo/tareas` firmado (verificable con `git log --show-signature` del doble de firma que ya usa `tests/aprobar.rs`).
3. `--confirmar so` (modelo: `tests/presencia.rs` y `comun/presencia.rs`): gesto concedido → escribe con el login de la persona confirmada; `tarea.md` cambiado entre el desafío y `aplicar` → `version-cambiada` y nada escrito.

**Criterio 2 — `tc2 ronda-extra` (3 tests)**

1. Unitario de `AnotarRondaExtra::aplicar`: con `## Rondas extra` existente (CRLF incluido) añade la línea detrás de las anteriores sin borrarlas y `rondas_extra` sube en 1; sin sección la crea antes de `## Transiciones`; con solo `## Ronda extra` añade en esa; `planificada` → `estado-no-valido`; motivo con salto → rechazo; la línea lleva `@<login>` del `Quien`, no de un argumento.
2. Integración en `tests/ronda_extra.rs`: sin TTY → `identidad rol=persona` y nada escrito; persona por TTY → línea escrita y `tc2 hallazgos` ve el tope + 1.
3. `--confirmar so`: `quien` sale de la persona confirmada; `version-cambiada` si la tarea cambió.

**Extracciones**: sin tests nuevos; las cubren los existentes de `alta`, `heuristica`, `cuerpo`, `ronda` y `autorrevision`, que tienen que seguir en verde sin tocarlos.

**Mutación**: `cargo mutants` acotado a `ciclo/criterios.rs`, `ciclo/ronda_extra.rs`, `alta::criterios_listos`, `Cuerpo::anadir_linea` y `Cuerpo` `lista_de_criterios`; cero supervivientes o cada uno justificado en `## Resultado`. Con cerrojo o `target` propio (no solapar verificaciones).

## Lo que necesita decision de una persona

Checkpoint humano obligatorio: este plan no vale hasta `tc2 approve TASK-261`. Al aprobarlo, Carlos ratifica:

1. **Se quita «o decisión anotada» del criterio 1** y los dos criterios pasan a la redacción de «Criterios de aceptación con los que se trabaja» (ADR F11-2 + RR-04). Como la orden aún no existe, el `tarea.md` de la 261 conserva el texto viejo y el `## Resultado` lo explica (decisión por defecto (recomendada), revisable por Carlos al aprobar).
2. **`en-diseno` con ronda abierta se rechaza** con `arreglo=tc2 approve TASK-NNN --pedir-cambios` (D1), en vez de cerrar la ronda dentro de la orden (decisión por defecto (recomendada)).
3. **El criterio 2 no cierra RR-04 para rondas extra** mientras los lectores cuenten cualquier línea (D7): queda como hallazgo abierto y seguimiento S1 (decisión por defecto (recomendada)).
4. Dar de alta los seguimientos S1-S3 (abajo).

## Troceo

No trocear. La estimación (90 min) pasa de 60, pero las dos órdenes comparten las extracciones del paso 1, el despacho de `lib.rs`, la vía `--confirmar so` y el helper de versión: partirlas duplicaría la revisión y dejaría la primera parte con helpers sin segundo uso. Lo que alargaba de verdad (endurecer lectores, quitar ronda, sellar criterios, panel) ya está fuera, en seguimientos o en N4/N5. Ciclo corto pedido por Carlos; el troceo no es orden de tc2 y se ha decidido igual en casos así.

## Seguimientos

- **S1 — Los lectores de rondas extra solo cuentan lo que escribe `tc2 ronda-extra`.**
  Objetivo: que `tope_efectivo` (hallazgos/ronda.rs:424, usado por `hallazgos/orden.rs:714` y `auto/mod.rs:301`) cuente solo líneas añadidas por un commit con anotación `ronda-extra` (y decidir si además firmado), para que el agente no pueda subirse el tope con git. Lo anterior a un corte (commit o fecha) cuenta como hoy, para no bajar el tope de las 35 secciones escritas a mano.
  Criterios: una línea añadida con un commit sin anotación `ronda-extra` no sube el tope (test); las secciones anteriores al corte y los fixtures `corpus-016` mantienen su cuenta (test); `tc2 doctor` avisa de commits de la rama de estado sin anotación de tc2 que tocan `## Rondas extra` (test).
- **S2 — Orden para quitar la última ronda extra.**
  Objetivo: deshacer una ronda extra autorizada por error sin `git revert` a mano en la rama de estado. Con la misma exigencia que la orden de añadir (TTY persona o `--confirmar so`).
  Criterios: `tc2 ronda-extra TASK-NNN --quitar` borra la última línea de `## Rondas extra` y `rondas_extra` baja en 1 (test); sin persona, `identidad rol=persona` y nada escrito (test); sin rondas extra, `rechazada motivo=sin-rondas-extra` (test).
- **S3 — La aprobación del plan sella también los criterios.**
  Objetivo: que una edición a mano de `## Criterios de aceptacion` después de `approve` deje la aprobación no vigente, como ya pasa si cambia `plan-final.md`. Cierra el hueco que riesgos señala en `aprobacion_vigente` (git/estado.rs:300), que hoy solo mira `Plan-Blob`.
  Criterios: `approve` añade un trailer con el hash de los criterios y `aprobacion_vigente` exige que coincida (test); criterios cambiados tras aprobar → la puerta del plan del carril rechaza (test); `tc2 doctor` avisa de commits sin anotación de tc2 que tocan `## Criterios de aceptacion` (test).
