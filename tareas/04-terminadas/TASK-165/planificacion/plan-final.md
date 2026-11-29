# Plan — TASK-165: Regla 4D: init, desinstalar y doctor

Este plan sale del rol brainstorm-arquitectura, el único que lanzó `taskctl plan`, y está contrastado con `develop` (7e64829). No se han lanzado los roles de riesgos, testing ni dominio. Se comprobaron los seis hallazgos contra el código actual y siguen todos abiertos. Algunas líneas se han movido:
- 4D-75 y 4D-76: sin cambios. `init/mod.rs:188-226`, `:228-266`, `:269-280`, `:292-308` y `desinstalar/mod.rs:213-251`, `:264-276`, `:303-314`, `:328-344`.
- 4D-77: el bloque de `maquina.rs` está hoy en `:492-502` (en `:483` queda el `dueno` de la status line) y el de `proyecto.rs` en `:337-347`.
- 4D-78: `aplicar.rs:160-173` envuelve el error en `:168-172`, y `init/mod.rs:451` y `:499-503` vuelven a envolverlo. Sin cambios.
- 4D-79: la primera búsqueda está en `plataforma.rs:278-282` y la repetida en `:302-306`.
- 4D-80: el `match` está en `recursos.rs:40-45` y el enum en `doctor/mod.rs:55-64`. Los bucles están en `recursos.rs:161-189`.

## Enfoque propuesto

Duracion estimada: 120 min

Cada duplicación queda con una sola fuente, en el sitio estable que ya existe para eso: `plan_dato`, que según su cabecera es el «esqueleto común a init y desinstalar» (A7-01, TASK-145). Para desinstalar, la fuente es `desinstalar/mod.rs`, donde ya está el ayudante compartido `orden_borrar`. En doctor es `recursos.rs`, que es puro y del que doctor ya depende. Va un commit por ID, en este orden: 76, 75, 77, 78, 79 y 80. El 76 va antes que el 75 porque deja los dos `comun` con la misma forma y así el 75 solo tiene que subir uno. El 77 va después del 75 para escribir el ayudante sobre la firma final de `Accion`.

1. **4D-76 (`init/mod.rs`): un solo `comun`.**
   - `Accion::comun` pasa a tener la forma de `desinstalar/mod.rs:264-276`: `fn comun<R>(&self, f: impl Fn(&LineaAccion<'_>) -> R) -> R`, con `extra` (motivo y orden) dentro.
   - `linea()` queda como `self.comun(LineaAccion::texto)`. `json()` hace `self.comun(LineaAccion::json)` y le añade la `propuesta` como ahora.
   - Se borran las dos copias de `extra`.
2. **4D-75 (`plan_dato.rs`, `init/mod.rs`, `desinstalar/mod.rs`): `Accion`, `Paso` y `Hecho` genéricos.**
   - En `plan_dato.rs` se crea `pub(crate) trait Decision: Copy + Eq { const APLICA: Self; const PENDIENTE: Self; fn texto(self) -> &'static str; }`.
   - También se crea `pub struct Accion<D, E, X>`. Lleva como campos públicos los comunes (`ruta`, `clase`, `dueno`, `decision`, `motivo`, `orden`) y como `pub(crate)` `efecto: E` y `extra: X`. El struct va sin trait bounds; los bounds van solo en los `impl`.
   - `impl<D: Decision, E: Default, X: Default>` con `nueva`, `con_efecto` (que sustituye a `crea` y `borra`, decisión D1), `motivo`, `orden` y `comun(mas, f)` (lo que sale del paso 1, con `mas` para las claves propias).
   - Un solo `impl<D: Decision, E, X> Paso for Accion<D, E, X>`.
   - `pub struct Hecho<A> { pub acciones: Vec<A>, pub informe: Informe }` con `solo`.
   - En cada orden:
     - `pub type Accion = plan_dato::Accion<Decision, Efecto, Extra>` y `pub type Hecho = plan_dato::Hecho<Accion>`;
     - `struct Extra` con lo propio: `propuesta`, `diagnostico` y `faltan` en init, y `sha` y `bloquea` en desinstalar;
     - `impl Decision` (que delega en el `texto` inherente, que se queda porque lo usan los tests);
     - `#[derive(Default)]` con `#[default] Ninguno` en los dos `Efecto`.
   - Se quedan en cada orden, como `impl` inherentes sobre su alias, lo que es suyo: `linea`/`json` (desinstalar pasa `sha` en `mas` e init la `propuesta`), `aviso()` y cada `Hecho::salida_en`.
   - Accesos que cambian: `a.sha`, `a.bloquea`, `a.propuesta`, `a.diagnostico` y `a.faltan` pasan a `a.extra.*`. Están en `init/{mod,inventario}.rs` y `desinstalar/{mod,proyecto}.rs`, y ningún test de integración los usa.
   - Se borran `init/mod.rs:188-226`, `:269-280` y `:292-308`, y `desinstalar/mod.rs:213-251`, `:303-314` y `:328-344`.
3. **4D-77 (`desinstalar/mod.rs`, `maquina.rs`, `proyecto.rs`): un ayudante para los avisos de hooks.**
   - En `desinstalar/mod.rs`, junto a `orden_borrar`, se crea `pub(crate) fn avisos_de_hooks(settings: &Path, valor: &serde_json::Value) -> Vec<Accion>`. Devuelve una línea `hook ajeno conserva motivo=nombra-tc2` por cada resultado de `texto::hooks_con_tc2`.
   - `maquina.rs:492-502` y `proyecto.rs:337-347` pasan a `v.extend(avisos_de_hooks(..))`.
4. **4D-78 (`init/aplicar.rs`): un solo envoltorio del fallo de publicar.**
   - En `ramas_raiz`, al fallar `publicar`, se devuelve `Informe::nuevo(NOMBRE, p.resultado).diagnostico(externo(format!("refs/heads/{r}: {}", p.ultimo)))`, usando el `plan_dato::externo` que ya existe (decisión D2).
   - `FALLO_AL_APLICAR` queda solo en `init/mod.rs:499-503`.
5. **4D-79 (`doctor/plataforma.rs`): una sola búsqueda.**
   - Antes de `:278` se calcula `let de_checks = ramas.iter().zip(&leidas).find(|((_, rama), _)| rama == RAMA_CHECKS).map(|(_, r)| r);`.
   - `:278-285` pasa a `if let Some(r) = de_checks`, y `:302-306` a `let develop = de_checks.and_then(|r| r.as_ref().ok());`.
6. **4D-80 (`recursos.rs`, `doctor/mod.rs`, `doctor/recursos.rs`): un solo `Estado` y un solo bucle.**
   - `texto()` y la documentación de las variantes pasan a `recursos::Estado`.
   - En `doctor/mod.rs:55-76` se borra el enum y se sustituye por `pub use crate::recursos::Estado;`. Así sigue valiendo `tc2::doctor::Estado`, que usa `tests/doctor.rs:14`.
   - Se borra el `match` de `doctor/recursos.rs:40-45`, que pasa a `x.estado`.
   - Los dos bucles de `:161-189` se unen en una `fn de_roles(fuente: &Fuente, r: &Roles) -> impl Iterator<Item = Recomendado>` privada. Recorre `[&r.diseno, &r.implementacion, &r.revision]`: primero las skills, después los agentes y por último `r.revision.agente`, en el mismo orden de hoy.

**No se trocea**, aunque pase de 60 min. Son seis correcciones con un commit por ID y sin cambiar el contrato de salida. La consigna es hacerlas consecutivas y sin trocear.

## Reutilizacion (Regla 4D)

- **Se reutiliza:**
  - `plan_dato` (`Paso`, `rechazar`, `aplicar_en_orden`, `externo`, `t`) como sitio del esqueleto común. Es el precedente de A7-01 (TASK-145).
  - El patrón `comun(f)` de `desinstalar/mod.rs:264-276`, que es justo lo que pide 4D-76.
  - `texto::hooks_con_tc2` y el sitio de `orden_borrar` para el ayudante compartido de desinstalar.
  - `contrato::LineaAccion`.
  - `recursos::Estado` como único enum. Doctor ya depende de `recursos`, y no al revés (`recursos.rs:13` dice «No depende de doctor»).
  - Los tests de `plan_dato`, que se adaptan en vez de duplicarse (ver «Plan de pruebas»).
- **Se crea:**
  - el trait `plan_dato::Decision`, `plan_dato::Accion<D, E, X>` y `plan_dato::Hecho<A>`;
  - `Extra` en cada orden;
  - `avisos_de_hooks` y `de_roles`.
  - Cada pieza sustituye a dos copias. No queda ningún envoltorio fino (`crea`/`borra`) que repita el constructor.
- **No se unifican, porque son otro concepto:**
  - `Decision` de cada orden: tienen variantes distintas (`Rechaza` y `Existe` frente a `Conserva`);
  - los `Efecto`;
  - `salida_en`: init cuenta las acciones `persona` y los motivos de relación, y desinstalar da un aviso por acción;
  - `git::remoto::informe_publicacion`: su `que_hacer` volvería a repetir el «arregla y repite» de `FALLO_AL_APLICAR`.
  - Tampoco se crea un `Roles::fases()` en `tarea/modelo.rs`, porque sería desviarse de los seis hallazgos.

## Riesgos aceptados y que los contiene

Esta sección no la ha mirado el rol de riesgos. Solo recoge lo que trae la forma elegida.

- **Visibilidad de los alias públicos.** `pub type Accion = plan_dato::Accion<.., init::Efecto, Extra>`, con `init::Efecto` en `pub(crate)`, puede disparar `private_interfaces`. Si salta, `init::Efecto` pasa a `pub`, igual que ya lo es `desinstalar::Efecto`. Lo contiene que el campo `efecto` es `pub(crate)`. Sin compilar todavía.
- **`sha`, `bloquea` y `propuesta` dejan de ser campos públicos.** Pasan a `extra` en `pub(crate)`. Ningún test de `crates/tc2/tests` los usa (comprobado con grep).
- **Patrones `Accion { efecto: .., .. }` a través del alias** (`maquina.rs:161` y `:329`). Rust los acepta. Si no, no compila, así que no puede fallar en silencio.
- **4D-78 cambia el texto del diagnóstico del fallo de publicar.** Ahora es una sola frase, con la ref delante. Lo fija el test nuevo.
- **4D-80 cambia de módulo la definición de `Estado`.** La ruta pública se mantiene por `pub use`, y si no fuera así, no compila.
- **4D-77 y 4D-79 no cambian comportamiento.** Lo contienen los tests que ya existen.

## Plan de pruebas

Este plan no lo ha revisado el rol de testing. Cada test nuevo tiene su mutante en rojo:

- **4D-78 (test nuevo del fallo de publicar):** `fallo_al_publicar_un_solo_envoltorio` en `tests/init.rs`.
  - Usa la misma preparación que `repo_vacio_con_remoto_publica` (`serie`, `github()`, `config_con_plataforma`, `con_token`). La única diferencia es un `hooks/pre-receive` en el bare que termina con `exit 1`. `publicar` lo clasifica como `[remote rejected]`, es decir `Denegada` sin reintentos, porque init pasa `esperas=&[]` (`git/remoto.rs:285-286` y `:362-363`).
  - Comprueba:
    - `informe.resultado == Error` y `informe.valor("ruta") == Some("refs/heads/main")`;
    - que en stderr aparecen exactamente una vez «no se pudo crear» y una vez «Lo de las lineas anteriores»;
    - que stderr contiene «pre-receive hook declined»;
    - y que las acciones siguientes quedan como `pendiente motivo=no-aplicada`.
  - Mutante: devolver el envoltorio de `aplicar.rs:168-172`. Las cuentas pasan a 2 y se pone en rojo.
- **4D-75:** los tests de `plan_dato` dejan la línea falsa `L` y usan el `plan_dato::Accion` real con una `Decision` de prueba de tres variantes. Así ejercitan el único `impl Paso` real. Mutantes:
  - en `aplazar`, cambiar `D::PENDIENTE` por `D::APLICA`;
  - en `aplicable`, cambiar `==` por `!=`.
  - Los dos ponen en rojo `corta_en_el_primer_fallo` y `rechazar_aplaza_las_aplicables`.
  - El resto lo cubren los tests que ya existen: `linea_y_json_con_propuesta`, `tests/init.rs` y `tests/desinstalar.rs`.
- **4D-76:** sin test nuevo, porque es un cambio de forma y `linea_y_json_con_propuesta` fija la línea. Mutante: quitar `orden` de `extra`, que pone en rojo ese test.
- **4D-77:** test unitario de `avisos_de_hooks` en `desinstalar/mod.rs`. Un `settings` con dos hooks que nombran `tc2` y uno ajeno da dos acciones `…#hooks hook ajeno conserva motivo=nombra-tc2`. Mutantes: cambiar el motivo, o hacer `take(1)`. Este test cubre a la vez el lado de `--proyecto`, que hoy no tiene test. El lado de máquina lo sigue cubriendo `hooks_nunca_se_editan_y_se_avisa`.
- **4D-79:** sin test nuevo, porque no cambia comportamiento. Lo cubren los tests de doctor/plataforma que ya existen.
- **4D-80:**
  - Test unitario de `de_roles`: con skills en las tres fases, agentes en dos y `revision.agente`, sale la lista esperada en orden y con su tipo. Mutantes: quitar `.chain(&r.revision.agente)`, o cruzar `Skill`/`Agente`.
  - `la_linea_de_un_recurso` sigue fijando el texto del estado.
- **Al terminar:** verificación completa (`cargo test` y `clippy` con el perfil del proyecto), con `target` propio para no solaparla con otra.

## Lo que el rol no cubrió

- **Riesgos:** no se han enumerado los modos de fallo de ninguno de los seis criterios, más allá de lo que trae la forma.
- **Testing:** no se ha valorado la cobertura de `--proyecto` en desinstalar ni la de doctor/plataforma, más allá del plan de pruebas de arriba.
- **Dominio:** no se ha revisado si «fallo de publicar» debe decir la ref o la acción (D2), ni si unir `Estado` de recursos y de doctor mezcla dos conceptos (D3).
- **Comprobaciones pendientes:** el lint `private_interfaces` de los alias y el `pre-receive` del test en Windows (Git for Windows ejecuta los hooks con su `sh`; si no, se usa `receive.maxInputSize=1` en el bare).

## Decisiones

- **D1. Constructor de la acción que se aplica.** A (recomendada): un único `Accion::con_efecto` genérico en lugar de `crea` y `borra`. B: dejar `crea` y `borra` como envoltorios de una línea.
- **D2. Diagnóstico del fallo de publicar.** A (recomendada): `externo("refs/heads/{r}: {ultimo}")`, que conserva la rama que falló. B: solo `externo(p.ultimo)`.
- **D3. Dueño de `Estado`.** A (recomendada): `recursos::Estado` y `pub use` en doctor. B: un módulo neutro nuevo. C: definirlo en doctor e invertir la dependencia.
- **D4. Orden de los commits:** 76, 75, 77, 78, 79, 80 (recomendada).
- **Trocear:** no.

## Respuestas de la persona (consigna 2026-11-26, reanudada 2026-11-28)

Carlos: «si necesitas respuestas usa la opcion recomendada» (2026-11-26) y «arrancamos todas consecutivamente hasta terminar» (2026-11-28).

- D1: A (`Accion::con_efecto`).
- D2: A (`externo("refs/heads/{r}: {ultimo}")`).
- D3: A (`recursos::Estado` con `pub use` en doctor).
- D4: 76, 75, 77, 78, 79, 80.
- Trocear: no.
