# Salida brainstorm — TASK-261, rol arquitectura (ronda 1)

Pregunta: dado lo que ya existe, ¿dónde encaja este cambio y qué forma tiene?

Contexto añadido que no está en la petición: el ADR F11-2 (aún sin mergear,
`.taskcodetwo/worktrees/TASK-263/docs/adr/F11-2-panel-puesto-de-trabajo.md`,
§«Cómo cambian las tareas existentes», línea 459) dice que **los dos criterios
de la 261 ganan «por TTY o `--confirmar so`»** y que **el 2 (ronda extra) lo
usa la bandeja (N4)**. Lo trato como parte del alcance de la forma, no como
cambio de criterios (ese cambio lo hará la propia orden que diseña esta tarea,
o el plan).

## Enfoque propuesto, con rutas y nombres concretos

Dos órdenes nuevas de nivel superior, cada una como operación de la rama de
estado y con la forma ya fijada por sus dos precedentes más cercanos:

### Orden 1 — `tc2 criterios TASK-NNN --criterio "<texto>"... [--confirmar so]`

- **Fichero nuevo**: `crates/tc2/src/ciclo/criterios.rs`, con
  `pub const NOMBRE: &str = "criterios"` y `pub struct CambiarCriterios`
  (`impl Operacion`). Es casi un calco de
  `crates/tc2/src/ciclo/dependencias.rs` (TASK-252/253), que hoy resuelve el
  mismo problema para otro campo: «cambia las `dependencias` de una tarea que
  aún no ha empezado sin tocar `tareas/` a mano» (cabecera del módulo, líneas
  1-26). Lo que se copia de forma, no de código:
  - Estados admitidos `PLANIFICADA | EN_DISENO` y rechazo con
    `plan-aprobado` si `t.plan_aprobado` (dependencias.rs:137-147). Las
    destinatarias reales lo cumplen: TASK-133, 134, 135 y 260 están
    `planificada` con `plan_aprobado: false` (leído de `tareas/*/tarea.md`), y
    la propia TASK-261 está `en-diseno`.
  - `exige_red() -> true`, la anotación por `AnotacionConDueno` y
    `desde_anotacion` registrado en `ciclo::desde_anotacion`
    (ciclo/mod.rs:96-100), aunque al exigir red nunca quede pendiente (los
    criterios no caben en la anotación: se hace como `autorrevision`, con
    `resto: None`, autorrevision.rs:49-57, y sin `desde_anotacion`).
  - `aplicar` sustituye **solo** la sección `## Criterios de aceptacion` con
    `Cuerpo::poner_seccion` (tarea/cuerpo.rs:362) y escribe por
    `Lanzada::reescribir` (ciclo/operacion.rs:177: solo `actualizado` y el
    cuerpo). Sin fila en `## Transiciones`, como `dependencias` y `resultado`
    (dependencias.rs:23-25).
- **Validación de los criterios: reutilizar, no reescribir.** La regla ya
  existe dos veces y debe ser una sola:
  - `alta::Entrada::listo` (alta.rs:74-115): vacío, hueco de plantilla,
    repetido (`tarea::texto::plegar`), control.
  - `plan::heuristica::Enunciado::validar` (llamada desde alta.rs:108-114),
    con `MAX_CRITERIOS = 12` (heuristica.rs:67).
  Propongo sacar de `Entrada::listo` el trozo que mira solo la lista de
  criterios a una función `pub(crate) fn criterios_listos(objetivo: &str,
  criterios: &[String]) -> Result<(), NoListo>` en `alta.rs` y llamarla desde
  `listo` y desde `CambiarCriterios::aplicar` (con el objetivo leído de la
  tarea, porque `validar` exige objetivo si hay criterios). Los motivos
  `sin-criterios`, `criterio-vacio`, `repetido`, `demasiados-criterios`… salen
  así idénticos a los de `new`.
- **Escritura de la lista: reutilizar el formateo de `Cuerpo::con_enunciado`**
  (cuerpo.rs:160-167, `- [ ] {c.trim()}` unido por `\n`). Hoy está inline;
  extraerlo a `fn lista_de_criterios(criterios: &[String]) -> String` en
  `tarea/cuerpo.rs` y usarlo en los dos sitios. Y la constante del título:
  hoy `"Criterios de aceptacion"` está como literal en `estimacion/historico.rs:305`,
  `revision/mod.rs:779`, `tarea/cuerpo.rs` y como `const CRITERIOS` privada en
  `plan/heuristica.rs:72`. Propongo `pub const CRITERIOS: &str` en
  `tarea/cuerpo.rs` (junto a `TRANSICIONES`, `AUTORREVISION`, `RETOMADA`) y
  que la nueva orden la use; migrar los otros literales es la ocasión barata
  de quitar la duplicación (Regla 4D), y es acotado (4 sitios).
- **Orden en `ciclo/mod.rs`**: `pub fn orden_criterios(args, e, c:
  Option<&Confirmacion>) -> Informe` con el mismo esqueleto que
  `orden_dependencias` (ciclo/mod.rs:370-432): argumentos primero
  (`--criterio` repetible, como en `alta::entrada_de_args`, alta.rs:198 y
  224; sin ninguno, `uso motivo=sin-criterios`), luego `git::traer`, luego
  quién, luego la operación en seco y luego
  `roadmap::transaccion_con_roadmap`.
- **Quién**: los dos caminos que pide F11-2.
  - **TTY**: `identidad::exigir_persona(NOMBRE, &txt::CRITERIOS_SIN_PERSONA,
    (e.quien)())`, exactamente como `paso_dependencias` (ciclo/mod.rs:413-417).
  - **`--confirmar so`**: el patrón de `finish` confirmado para una sola
    tarea (terminar/mod.rs:146-172): `presencia::tomar_confirmacion` →
    `estado::leer` → `Desafio::nuevo(NOMBRE, &[(id, version)])` →
    `presencia::quien_confirmado(...)` → un `Entorno` con `quien` fijado a la
    persona confirmada → el paso de siempre. La `version` del desafío:
    `presencia::version_de(Some(&texto_de_la_lista_nueva))` (el blob de los
    criterios que se van a escribir), para que el gesto ate el contenido, no
    solo el id. Sin función nueva en `presencia.rs`.
- **Commit firmado**: `fn sello(&self) -> Sello` devolviendo
  `Sello::Firmado { trailers: vec![(TAREA_BLOB, format!("{id}/tarea.md"))] }`
  (mecanismo de `approve`, plan/aprobar.rs:184-188, y
  `git/estado.rs:633-645, 715-733`). El trailer nuevo
  `pub const TAREA_BLOB: &str = "Tarea-Blob"` va en `ciclo/criterios.rs`.
  Con esto la «decisión anotada» del criterio 1 queda en el propio commit
  firmado por la clave de la persona (y, si se quiere el texto del porqué,
  una opción `--motivo "<texto>"` que va al mensaje del commit vía la
  anotación, validada con `ciclo::motivo_valido`, operacion.rs; no en el
  cuerpo de la tarea).

### Orden 2 — `tc2 ronda-extra TASK-NNN "<motivo>" [--confirmar so]`

- **Fichero nuevo**: `crates/tc2/src/ciclo/ronda_extra.rs`, `pub const
  NOMBRE: &str = "ronda-extra"`, `pub struct AnotarRondaExtra`. Calco de
  `ciclo/autorrevision.rs` (TASK-175): añade una línea al final de una
  sección, la crea antes de `## Transiciones` si falta, conserva la sección
  byte a byte y CRLF (autorrevision.rs:84-101), `exige_red() -> true`, sin
  fila de transición.
- **La línea**: `- Ronda <n>: autorizada por @<login> el <AAAA-MM-DD> — <motivo>`,
  donde `<n> = tope_rondas + rondas_extra(cuerpo) + 1` y `<login>` sale del
  `Quien` resuelto (TTY o confirmado), **nunca** de un argumento. Es la forma
  que se escribió a mano en TASK-245 (`tareas/TASK-245/tarea.md:79-81`:
  «- Ronda 3: autorizada por Carlos el 2026-12-25 (...)») y la que cuenta
  `hallazgos::ronda::rondas_extra` (hallazgos/ronda.rs:413-420: elementos de
  lista de primer nivel con texto). El lector ya existe y no cambia: se
  reutiliza `rondas_extra` para calcular `n` y como oráculo del test
  («después de la orden, `rondas_extra` sube en 1»).
- Estados: `EN_CURSO | EN_REVISION` (los de `autorrevision`); la sección que
  se escribe es `"Rondas extra"`. Ese literal hoy está solo en
  hallazgos/ronda.rs:414; propongo `pub const RONDAS_EXTRA: &str = "Rondas
  extra"` en `tarea/cuerpo.rs` y usarla en los dos sitios.
- Quién: igual que la orden 1 (TTY con `exigir_persona` o `--confirmar so`).
  El `Desafio` lleva como versión la de la punta de la rama de la tarea
  (`presencia::version_de_la_rama`, presencia.rs:375), la misma que confirma
  `finish`: lo que se autoriza es «una ronda más sobre este código».
- ¿Commit firmado? El criterio 2 no lo pide; F1-16 (adenda F6-6,
  docs/adr/F1-16-lotes-desatendidos.md:936-945) dice que si el agente la
  escribiera «solo ganaría rondas (tokens), no saltaría ninguna puerta». Lo
  que sí pide el criterio es «con quien la autoriza»: lo da el login del
  `Quien` en la línea. Recomiendo `Sello::Normal` y dejar la firma solo a la
  orden 1.

### Despacho y panel

- `lib.rs` (líneas 341-368): dos brazos nuevos con el patrón de `approve`:
  `match presencia::sacar_confirmar(&resto)`, `Ok((resto, false))` →
  `de_una_tarea(...)`; `Ok((resto, true))` → `de_una_tarea(..., |e|
  con_confirmacion(e, |c| ...))`. `con_confirmacion` (lib.rs:837-853) ya es
  genérico: no cambia. Su comentario («de `approve` y `finish`») sí.
- `panel/accion.rs:56-76`: `enum Verbo` gana `RondaExtra` (lo usa la bandeja,
  N4 de F11-2) y `Verbo::TODOS` pasa a 3. `ejecutar` (accion.rs:147-190) ya
  admite una tarea con versión opcional (rama de `Finish`); `RondaExtra` va
  por esa misma rama. El motivo tendría que viajar como argumento: hoy
  `ejecutar` no pasa texto libre al hijo, así que la primera entrega de la
  bandeja puede mandar un motivo fijo («autorizada desde el panel») y dejar
  el texto libre para N4. `Criterios` **no** entra en el panel en esta tarea
  (F11-2 solo cita el 2 para la bandeja).

### Orden de construcción

1. Extracciones sin cambio de comportamiento: `CRITERIOS` y `RONDAS_EXTRA` en
   `tarea/cuerpo.rs`, `lista_de_criterios`, `criterios_listos` en `alta.rs`.
   Tests existentes de `alta`, `heuristica`, `cuerpo` y `ronda` en verde.
2. `ciclo/ronda_extra.rs` + `orden_ronda_extra` + brazo de `lib.rs` (camino
   TTY). Es la más pequeña y cierra el hallazgo 43.
3. `ciclo/criterios.rs` con `Sello::Firmado` + `orden_criterios` + brazo de
   `lib.rs` (camino TTY).
4. `--confirmar so` en los dos brazos (reutilizando `presencia`).
5. `panel/accion.rs`: `Verbo::RondaExtra`.
6. Catálogo i18n y referencia (ver límites).

## Qué se extiende y qué se crea

**Se crea**

- `crates/tc2/src/ciclo/criterios.rs` (`NOMBRE`, `TAREA_BLOB`,
  `CambiarCriterios`).
- `crates/tc2/src/ciclo/ronda_extra.rs` (`NOMBRE`, `AnotarRondaExtra`).
- Textos en `crates/tc2/src/i18n/catalogo/ciclo.rs`: `USO_CRITERIOS`,
  `USO_RONDA_EXTRA`, `CRITERIOS_SIN_PERSONA`, `RONDA_EXTRA_SIN_PERSONA` y los
  rechazos propios (siguiendo `USO_DEPENDENCIAS`, `DEPENDENCIAS_SIN_PERSONA`).
- Tests de integración en `crates/tc2/tests/` siguiendo los de
  `dependencias` y `aprobar.rs`/`presencia.rs` (el cómo es del rol de
  testing).

**Se extiende**

- `crates/tc2/src/ciclo/mod.rs`: `pub mod criterios; pub mod ronda_extra;`,
  `orden_criterios`, `orden_ronda_extra`, y la doc del módulo (lista de
  órdenes, líneas 1-66).
- `crates/tc2/src/lib.rs`: dos brazos del `match orden` con
  `presencia::sacar_confirmar`.
- `crates/tc2/src/panel/accion.rs`: `Verbo::RondaExtra`.
- `crates/tc2/src/tarea/cuerpo.rs`: `CRITERIOS`, `RONDAS_EXTRA`,
  `lista_de_criterios` (extraída de `con_enunciado`).
- `crates/tc2/src/alta.rs`: `criterios_listos` (extraída de `Entrada::listo`).
- `crates/tc2/src/hallazgos/ronda.rs`: usar `RONDAS_EXTRA` (y `"Ronda extra"`
  sigue como lectura de compatibilidad).
- `crates/tc2/src/plan/heuristica.rs`, `estimacion/historico.rs`,
  `revision/mod.rs`: usar `CRITERIOS` en vez del literal.
- `docs/referencia.md` / `crates/tc2/src/referencia.rs` (sale de los `USO_*`
  del catálogo, lib.rs:446-449) y `docs/guia.md`: las dos órdenes.

**No se toca**

- `presencia.rs`: todo lo que hace falta (`sacar_confirmar`, `uso`,
  `tomar_confirmacion`, `Desafio`, `quien_confirmado`, `version_de`,
  `version_de_la_rama`) ya es público y genérico en `op`.
- `estado/transaccion.rs` y `git/estado.rs`: `Sello::Firmado` ya admite
  cualquier operación (transaccion.rs:388-391).
- `identidad.rs`: `exigir_persona` tal cual.

## Límites que cruza

1. **Contrato del CLI** (líneas `orden resultado clave=valor`, códigos de
   salida, `--json`): dos órdenes nuevas con sus `motivo=`. Deben reutilizar
   los motivos que ya existen (`plan-aprobado`, `estado-no-valido`,
   `identidad rol=persona`, `confirmar-invalido`, `confirmacion-*`,
   `clave-sin-proteger`) y los de `new` para la forma de los criterios. Nombre
   `ronda-extra`: no choca con ninguna orden de `lib.rs`; `hallazgos ronda` es
   subcomando de otra orden. Ojo con el `--ronda-extra` de la 0.16 que F1-11
   (fila 14) retira: es una opción de `taskctl`, no de `tc2`.
2. **Formato de `tarea.md`** (ADR F1-9): la orden 1 reescribe una sección del
   núcleo; la orden 2 escribe una sección que F1-9 punto 4 (línea 281) trata
   como «texto libre sin significado para el CLI» y que F1-16/F6-6 ya lee el
   CLI. Ninguna clave nueva de frontmatter.
3. **Huella del núcleo de los lotes** (F1-16, líneas 530-555): los criterios
   están dentro (cambiarlos aparta la tarea de un lote: es lo que se quiere);
   `## Rondas extra` está fuera (no aparta). Sin cambios en la lista; el ADR
   dice «si el CLI empieza a escribir otra sección, se añade a la lista»: esta
   ya está.
4. **Rama de estado y commits**: un trailer nuevo `Tarea-Blob` en commits
   firmados que no son `approve`. Quien verifique firmas de la rama de estado
   por el trailer (`Plan-Blob`) no debe confundirlos.
5. **Peticiones de brainstorm ya publicadas**: en `en-diseno`, las
   `peticion-brainstorm-*.md` y la del unificador citan los criterios
   literalmente (plan/plantillas.rs:169-180). Ver la decisión de abajo.
6. **Panel (F11-1/F11-2)**: `Verbo::TODOS` es cerrado y los tests del panel
   lo recorren (accion.rs:54-55); el JSON de la bandeja (`datos.rs`) no cambia
   en esta tarea.
7. **Catálogo i18n es/en** y la referencia generada: textos nuevos en los dos
   idiomas.

## La decisión de diseño que más me preocupa

**Qué hace `tc2 criterios` con una tarea `en-diseno` que ya tiene una ronda
de brainstorm publicada.**

`plan` copia los criterios, tal cual, dentro de cada petición de la ronda y
de la del unificador (`plan/plantillas.rs:169-180`), y `approve` sella solo
el `Plan-Blob` del `plan-final.md` (plan/aprobar.rs:184-188), no el
`tarea.md`. Si la orden se limita a reescribir `## Criterios de aceptacion`
de una `en-diseno` (lo que hace `dependencias` con su campo), la persona
podría aprobar un plan diseñado contra los criterios viejos sin que nada lo
señale. Y el caso no es raro: es justo el de esta tarea (la 261 está
`en-diseno` y F11-2 le cambia los dos criterios).

Tres formas, de menos a más intrusiva:

- **(a)** Solo `planificada`. Simple, pero no sirve para la 261 ni para
  ninguna tarea a la que se le cambian los criterios después de `plan`.
- **(b)** `planificada` o `en-diseno`, y en `en-diseno` con alguna petición
  publicada la línea lleva `arreglo=tc2 plan TASK-NNN` (como
  `replanificar`, ciclo/mod.rs:351) y `approve` no se entera. Barato, pero
  deja la puerta a la persona.
- **(c)** Como (b), y además `approve` comprueba que los criterios del
  `tarea.md` son los que trae la petición de la ronda mayor (o la orden
  cierra la ronda publicando un `cambios-pedidos-<n>.md` como
  `PedirCambios`, plan/aprobar.rs:11-14, y así el siguiente `plan` abre la
  `n+1`).

**Mi recomendación es (c) en su variante «cerrar la ronda»**: reutiliza
`PedirCambios` y `ronda_mayor` (plan/operacion.rs) tal cual, deja a
`approve` sin cambios y hace que el desajuste sea imposible en vez de
avisado. Hay que decidirlo antes de implementar, porque cambia qué ficheros
escribe la operación (uno o dos `Cambio`) y lo que va en el commit firmado.
