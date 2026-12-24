# Salida brainstorm-arquitectura — TASK-256, ronda 1

Base leída: develop `27e146ee`, solo lectura y sin compilar. Las líneas citadas son las de ese commit.

## Enfoque propuesto, con rutas y nombres concretos

Cinco cambios pequeños e independientes. Cada uno se cuelga de un sitio que ya resuelve algo parecido; no hace falta ningún módulo nuevo.

### C1. `start` rechaza sin plan aprobado (fricción 38)

Dónde vive hoy:
- `crates/tc2/src/toma/operacion.rs:48`: `EMPEZABLES = [PLANIFICADA, EN_DISENO]`. `Tomar::aplicar` (`:164-274`) deja pasar `en-diseno` con `plan_aprobado: false` sin mirar nada más. Es el fallo de la TASK-236: tras `tc2 replanificar` (`ciclo/liberar.rs:294-314`, que deja `en-diseno` y `plan_aprobado: false`), `start` la pasa a `en-curso`. La línea sale `sin-cambios` porque `Destino::crear` (`toma/mod.rs:312-330`) copia el resultado de `git::reanudar`, ya que la rama y el worktree existen, aunque el estado sí se escribió.
- `toma/mod.rs:127-131`: el sondeo `Tomar::aplicar(&SinHistorico(&vista))` rechaza antes de la transacción. Un rechazo ahí ya cumple «sin cambiarla de estado».

Propuesta:
1. **`Tomar::con_config(&Config)`** (builder `#[must_use]`, mismo patrón que `Aprobar::con_config` en `plan/aprobar.rs:94` y que `Tomar::con_commits` en `toma/operacion.rs:109`). En `toma/mod.rs::paso` se lee la configuración con `crate::config::de_base_o_suelo(g, &principal, NOMBRE)`, como hace `auto/mod.rs:215`, y se pasa al sondeo (`:127`) y a la operación (`:177`). `desde_anotacion` (`toma/operacion.rs:280`) usa `Config::suelo()` (`config/mod.rs:386`): `start` exige red y nunca queda pendiente.
2. En `Tomar::aplicar`, justo después de la comprobación de pausa (`toma/operacion.rs:211-217`) y antes de las dependencias:
   `if t.estado == EN_DISENO && !t.plan_aprobado && (replanificada(&cuerpo) || exige_plan) → Fallo::de_tarea("plan-sin-aprobar", Mensaje::nuevo(&txt::PLAN_SIN_APROBAR), &self.id)`.
   - `replanificada`: alguna fila de `## Transiciones` con `fase == ciclo::liberar::REPLANIFICAR` (`ciclo/liberar.rs:46`). Se usa el mismo recorrido que ya hace `toma/operacion.rs:190` (`cuerpo.transiciones().iter().any(|f| f.fase == NOMBRE)`).
   - `exige_plan`: la `Politica::plan` del carril congelado (`carril.rs:239`). **Se extrae, no se copia**: ese cálculo ya está repetido en `lote/planificar.rs:42-55` (carril de `t.carril` o el declarado por tipo → `carril::politica` → `.plan`), en `panel/mod.rs:130-137` y, con el carril efectivo, en `auto/mod.rs:256-269`. Se propone `pub fn carril::exige_plan(t: &Tarea, (base, rama): (&str, &str), config: &Config) -> Result<bool, &'static str>` en `carril.rs`, junto a `politica` (`:335`). Lo llaman `lote/planificar.rs:53` (hoy inline), `panel/mod.rs:130` y `start`. Así son tres llamadas a una función y no cuatro copias (Regla 4D, Duplicación).
3. `rechazo_de_toma` (`toma/mod.rs:103-115`) gana el brazo `Some("plan-sin-aprobar") => i.con("arreglo", "tc2 approve")`, igual que `pausada` → `tc2 reanudar` en `:111`.
4. Texto nuevo `PLAN_SIN_APROBAR` en `i18n/catalogo/toma.rs`, junto a `PAUSADA` (`:24`): «la tarea {id} está en diseño sin plan aprobado: la persona lo aprueba con tc2 approve {id} en su terminal antes de start».

### C2. Aviso de `.github/workflows` en `plan guardar` y en `start` (fricción 37)

Lo que ya existe:
- `regla4d/alcance.rs:37` `rutas_del_plan(plan)` saca las rutas entre comillas invertidas. `alcance.rs:136-141` las une con las de los criterios (inline), y `revision/mod.rs:765-782` lee `plan-final.md` y la sección «Criterios de aceptacion» de la vista para pasárselas.
- `carril.rs:397-445` `minimo` ya trata `.github` como riesgo alto, con la normalización de ruta (`split(['/', '\\'])`, sin `.`, sin vacíos).
- `plataforma/app_github.rs:45-62` `permisos(Rol::Agente)` es la fuente única de los permisos de la App del agente, y no incluye `workflows` (lo afirma el test `:462-470`).
- Avisos a stderr con código 0: el patrón `avisos: &mut Vec<Mensaje>` de `ciclo::orden_dependencias` (`ciclo/mod.rs:370`), que en `lib.rs:340-346` sale por `con_aviso` (`lib.rs:437-453`). Para `start` existe ya `con_aviso_de_solape` (`lib.rs:458-475`).

Propuesta:
1. Extraer de `alcance::avisos` (`alcance.rs:136-141`) `pub fn citadas(plan: &str, criterios: &str) -> Vec<String>`. `avisos` lo llama, y también lo llaman los dos puntos nuevos.
2. `pub fn carril::workflows(rutas: &[S]) -> Vec<String>` en `carril.rs`: las rutas cuyo primer componente es `.github` y el segundo `workflows`, sin distinguir mayúsculas. Usa la misma normalización que `minimo`; si se extrae en un `fn partes(ruta)` privado, mejor (lo usan los dos). Solo avisa si `permisos(Rol::Agente)` no trae `workflows`, para no fijar a mano lo que ya dice `app_github.rs`.
3. **`plan guardar`** (`plan/mod.rs:410-426`, `paso_guardar`): con `destino == PLAN_FINAL` y resultado `Ok | SinCambios`, `carril::workflows(&citadas(contenido, criterios))` no vacío → clave `avisos=workflows-los-sube-la-persona` en la línea (canal fiable, como `con_resumen` en `plan/mod.rs:442`) y `Mensaje` a stderr. Los criterios salen de la vista, como en `revision/mod.rs:776-782`. Como `Guardar` ya lee la tarea en `aplicar` (`plan/guardar.rs:100`), puede quedarse el `Cuerpo` en un `RefCell`, como `Tomar` hace con `rama`/`heredada`, y no hay que leer otra vez.
4. **`start`**: en `toma/mod.rs::paso`, ya con la toma hecha, leer `plan-final.md` de `vista` (`vista.leer(&plan::plantillas::ruta_plan_final(id))`, como `revision/mod.rs:765`) y los criterios del `Cuerpo` que devolvió `estado::tarea_de` (`:143`). Mismo aviso. Se añade a la línea y a stderr junto al solape: `con_aviso_de_solape` puede recibir los textos extra o pasar a `con_aviso` genérico.
5. Texto nuevo `AVISO_WORKFLOWS` en `i18n/catalogo/plan.rs`, que usan los dos: «el plan cita {rutas}: la App del agente no tiene permiso workflows, así que la rama de esta tarea la sube la persona (git push en su terminal) antes de review».

### C3. El rechazo `motivo=identidad` dice cómo lanzar `tc2 identidad` (fricción 39)

Los tres rechazos `identidad` que alcanza un clon recién hecho:
- Sin terminal y sin caché: `identidad.rs:281-286` `sin_guardada` con `SIN_IDENTIDAD_GUARDADA` (`i18n/catalogo/identidad.rs:65-68`). Es el de la TASK-236: `tc2 plan` lanzado por el agente.
- Con terminal y sin variable: `plataforma/conexion.rs:84-97` `FALTA_IDENTIDAD` más `SOLO_TERMINAL` (`i18n/catalogo/plataforma.rs:109-128`).
- `tc2 identidad` sin terminal: `identidad.rs:432-436` `NECESITA_TERMINAL` (`catalogo/identidad.rs:99-102`).

Todos nombran `TC2_TOKEN_PERSONA`, pero ninguno dice cómo ponerla ni que `tc2` tiene que estar en el PATH de ese terminal.

Propuesta: **un solo texto nuevo** `COMO_LANZAR_IDENTIDAD` en `i18n/catalogo/identidad.rs`. Por ejemplo, «en tu terminal (PowerShell: `$env:TC2_TOKEN_PERSONA = (gh auth token); tc2 identidad`; bash: `TC2_TOKEN_PERSONA=$(gh auth token) tc2 identidad`), con tc2 en el PATH de ese terminal». Se incrusta con `con_mensaje`, el mecanismo que ya usan `SIN_IDENTIDAD_GUARDADA` (`{estado}`, `identidad.rs:285`) y `FALTA_IDENTIDAD` (`{extra}`, `conexion.rs:89`):
- `SIN_IDENTIDAD_GUARDADA`: el final «lanza `tc2 identidad` en un terminal con TC2_TOKEN_PERSONA» se cambia por `{como}`, y `sin_guardada` hace `.con_mensaje("como", &t::COMO_LANZAR_IDENTIDAD)`.
- `NECESITA_TERMINAL`: igual.
- `FALTA_IDENTIDAD` con rol persona: `SOLO_TERMINAL` gana el `{como}`, o `conexion.rs:88-92` encadena los dos mensajes.

El rechazo `sin_persona` de `approve`/`finish`/`confiar` (`identidad.rs:689-700`) **no** se toca: allí la persona no tiene que lanzar `identidad`, sino la propia orden. Ponerle `arreglo=tc2 identidad` sería un consejo falso. Por eso no se propone clave `arreglo` genérica para `motivo=identidad` en `estado/dueno.rs:136` (`con_arreglo`).

### C4. `plan guardar` avisa sin «Reutilización (Regla 4D)» (fricción 40)

- `plan/aprobar.rs:124-126` `reutilizacion_rellena(plan)` es privada. Se hace `pub(crate)` y la llama `paso_guardar` (`plan/mod.rs:410`) cuando `destino == PLAN_FINAL`. Si sale `false`, añade `avisos=plan-sin-reutilizacion-4d` (el mismo código de motivo que `approve`, `aprobar.rs:256`) y el texto a stderr. Comparte el canal y el `Vec<Mensaje>` de C2.
- Texto: se reutiliza `PLAN_SIN_REUTILIZACION` (`i18n/catalogo/plan.rs:113-116`), que ya dice qué escribir y «publícalo con tc2 plan guardar». Su final «y vuelve a aprobar» no encaja antes del primer `approve`. Si molesta, se parte en un hueco `{despues}` y no se escribe un segundo texto casi igual.
- Es aviso y no rechazo: lo pide el criterio, y `guardar` se usa también para borradores intermedios.

### C5. Ronda 2 local: diagnóstico de `review` y guía con el camino completo (fricción 41)

Lo que ya existe:
- `revision/mod.rs:391-425` `ronda_no_repetida` rechaza con `ronda-repetida` y `arreglo=tc2 hallazgos ronda --tarea {id} --local --salida <carpeta>`. Su texto `RONDA_REPETIDA` (`i18n/catalogo/revision.rs:56-59`) nombra `ronda --local`, `veredicto --ronda` y `validar --abiertos`, pero **no** `revisoras --detalle` ni `hallazgos abiertos`, que son los que fabrican `abiertos-<i>.json`.
- El camino completo existe y está probado, pero solo en el soporte de tests: `crates/tc2/tests/comun/mod.rs:292-355` (`veredicto_local_con`: `abiertos --ronda --detalle --salida` → `validar ... --abiertos <sal>/abiertos-0.json` → `veredicto ... --ronda`). La orden `abiertos` está en `hallazgos/orden.rs:42-43` y `:1043`, y `revisoras --detalle` en `seleccion/orden.rs:414`.

Propuesta:
1. Reescribir `RONDA_REPETIDA` (es y en) con los pasos numerados y sus rutas, en el mismo orden que `veredicto_local_con`:
   (1) `tc2 hallazgos ronda --tarea {id} --local --salida <c>`;
   (2) `tc2 revisoras --rutas <nul> --nul --tarea {id} --detalle <c>/detalle.json`;
   (3) `tc2 hallazgos abiertos --ronda <c>/ronda.json --detalle <c>/detalle.json --salida <c>/abiertos`;
   (4) `tc2 hallazgos validar ... --abiertos <c>/abiertos/abiertos-<i>.json` por revisora;
   (5) `tc2 hallazgos veredicto ... --ronda <c>/ronda.json`;
   (6) `tc2 review {id} --informe <dir>`.
   La clave `arreglo` se queda como está (primer paso, `revision/mod.rs:419-422`), porque el texto lleva el resto.
2. `docs/guia.md` y `docs/guia.en.md`, párrafo «Sin puertas» (`guia.md:87-89`): la misma secuencia en una frase. **Límite duro**: las dos guías tienen exactamente 100 líneas y `tests/referencia.rs:171` fija `TOPE = 100` (`guias_caben_en_el_tope_y_estan_enlazadas`, `:417`). El texto se alarga dentro de las líneas que ya existen, que no tienen límite de ancho: `guia.md:21` ya es larga. No se añaden líneas, o se compensan.
3. Opcional, con el mismo texto: `guia.md:21` puede llevar el ejemplo de PowerShell de C3 sin añadir líneas. El test `guias_dicen_lo_que_exige_a_la_persona` (`tests/referencia.rs:312-330`) solo exige que `TC2_TOKEN_PERSONA`, `terminal` e `identidad cache=falta` sigan entre `tc2 identidad` y `tc2 plan`.

### Orden de construcción

1. Extracciones puras sin cambio de conducta: `carril::exige_plan` (y migrar `lote/planificar.rs:42-55` y `panel/mod.rs:130-137`), `alcance::citadas`, `aprobar::reutilizacion_rellena` a `pub(crate)`.
2. C1, que es lo que cambia el contrato de `start`.
3. C4 y C2 sobre `plan guardar` (mismo `Vec<Mensaje>` y la misma clave `avisos`), y después C2 en `start`.
4. C3 y C5, que son solo catálogo y documentación.

## Qué se extiende y qué se crea

**Se extiende** (fichero:línea):
- `toma/operacion.rs:52-89` (`Tomar` gana el campo `config` y `con_config`) y `:211` (nueva comprobación).
- `toma/mod.rs:103-115` (`rechazo_de_toma`, brazo `plan-sin-aprobar`), `:117-177` (lee la configuración y avisa de workflows).
- `plan/mod.rs:410-426` (`paso_guardar`: avisos), `plan/mod.rs:84` / `lib.rs:350` (`plan::orden` recibe `&mut Vec<Mensaje>` y el brazo de `lib.rs` pasa por `con_aviso`, como `lib.rs:340-346`).
- `plan/aprobar.rs:124` (visibilidad).
- `regla4d/alcance.rs:130-141` (extrae `citadas`).
- `carril.rs` (nuevas `exige_plan` y `workflows` junto a `politica`/`minimo`).
- `lote/planificar.rs:42-55`, `panel/mod.rs:130-137` (pasan a llamar a `carril::exige_plan`).
- `identidad.rs:281-286`, `:432-436`; `plataforma/conexion.rs:84-97` (incrustan `COMO_LANZAR_IDENTIDAD`).
- Catálogo: `i18n/catalogo/toma.rs` (`PLAN_SIN_APROBAR`), `plan.rs` (`AVISO_WORKFLOWS`), `identidad.rs` (`COMO_LANZAR_IDENTIDAD` y los huecos), `revision.rs:56` (`RONDA_REPETIDA`).
- `docs/guia.md` y `docs/guia.en.md` (líneas 21 y 87-89, sin pasar de 100).

**Se crea**: ningún módulo ni fichero. Solo cuatro textos de catálogo y tres funciones pequeñas que salen de código que ya existe: `exige_plan` y `citadas` se extraen, y `workflows` comparte la normalización con `minimo`.

**Lo que no se toca**: `auto/fase.rs:94-97` decide `Start` con su propio `Observado::exige_plan` (`auto/mod.rs:269`), sobre el carril **efectivo** (el mínimo incluye los ficheros de la rama). Ya para en `approve` en el caso de la TASK-236 si la rama toca `.github`. Ver la decisión de abajo.

## Límites que cruza

- **Contrato de `start`** (línea y JSON): motivo nuevo `rechazada motivo=plan-sin-aprobar arreglo=tc2 approve`, con código de salida de rechazo. Lo leen `tc2 auto` (que hoy puede ordenar `Start` en `en-diseno` sin aprobar si `!exige_plan`, `auto/fase.rs:97`), el panel y el plugin `/auto`. Si `docs/referencia.md` lista motivos por orden, hay que regenerarla. Los diagnósticos no están allí: busqué los textos de `RONDA_REPETIDA`, `SIN_IDENTIDAD_GUARDADA`, `FALTA_IDENTIDAD` y `plan-sin-reutilizacion` en `docs/` y no salen.
- **Contrato de `start` y `plan guardar`**: clave `avisos=` nueva en sus líneas (`plan` ya la tiene; `guardar` y `start` no) y texto a stderr con código 0. El esquema JSON del contrato (`contrato.rs`), si fija las claves por orden, se amplía.
- **Firma de `plan::orden`** (`plan/mod.rs:84`): gana `&mut Vec<Mensaje>`, y su brazo en `lib.rs:350` deja de ser un `de_una_tarea` simple.
- **Firma de `Tomar`**: `con_config`. `Tomar` también la construye `desde_anotacion` (`toma/operacion.rs:280`) y la usa el orquestador (`toma/mod.rs:52-54`, «El orquestador de F4-4 lo usa directamente»).
- **Catálogo i18n**: cuatro textos nuevos más cambios de huecos en tres existentes. La guarda `i18n/guarda.rs:157` exige que nada de prosa salga del catálogo; `.con("arreglo", ...)` ya tiene precedente (`revision/mod.rs:419`).
- **Documentación con test**: `docs/guia.md` y `docs/guia.en.md` (tope de 100 líneas, `tests/referencia.rs:171` y `:417`; orden de pasos, `:312`).
- No cruza formatos de fichero de la rama de estado (`tarea.md`, anotaciones). La anotación `start|TASK-NNN|<id>|<login>` no cambia, porque la configuración no viaja en ella.

## La decisión de diseño que más me preocupa

**Qué condición exactamente hace que `start` rechace una tarea `en-diseno` sin aprobar.** El criterio dice «sin plan aprobado (en-diseno o replanificada)». Leído literalmente («toda `en-diseno` con `plan_aprobado: false`»), rompe un flujo que hoy es legal y que el propio orquestador usa: `auto/fase.rs:96-97` pasa de `EN_DISENO` a `Start` **sin** `approve` cuando el carril no exige plan (`Politica::suelo`, `carril.rs:255`: `plan = carril >= Funcionalidad`, así que errata y fix no lo exigen; este repo no endurece `politica_carriles`, `.taskcode/config.yml`). `lote/planificar.rs:53` sigue la misma regla.

Propongo `!plan_aprobado && (replanificada || exige_plan(carril congelado))`:
- cubre la TASK-236, porque la fila `replanificar` está;
- no rompe errata ni fix sin plan.

Pero tiene dos costes que el unificador debe sopesar:
- `start` mira el carril **congelado**, mientras que `auto` mira el **efectivo** (con el mínimo por ficheros de la rama, `auto/mod.rs:250-269`). Una tarea no replanificada cuya rama ya toca `.github` podría pasar `start` y parar en `auto`. Igualarlos exige que `start` haga `git::ficheros_de_rama`, con un coste de git más en cada `start`.
- `auto/fase.rs:97` no conoce «replanificada». Si no se le añade al `Observado`, `auto` puede ordenar un `Start` que `start` rechaza. La alternativa es que `Observado::exige_plan` use el mismo `carril::exige_plan` más el flag de replanificada, y así una sola función decide en los dos sitios.

La otra opción, rechazar siempre en `en-diseno` sin aprobar, es más simple y literal, pero obliga a cambiar `auto/fase.rs:97` y la política de errata/fix. Eso ya no es un fix: es una decisión de dominio.
