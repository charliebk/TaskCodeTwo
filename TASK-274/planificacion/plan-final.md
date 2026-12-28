# Plan final: TASK-274, campo `papel` en personas.yml (solo esquema)

> Rol único: brainstorm-arquitectura (sin unificador). Código leído en el árbol del 2026-12-28. Decisiones D1 y D3 tomadas por defecto con lo recomendado (instrucción vigente de Carlos: seguir en automático con lo recomendado); se pueden cambiar al aprobar.

## Enfoque propuesto

Duracion estimada: 110 min

Señales: 1 módulo nuevo (`doctor/personas.rs`, ~150 líneas de código y ~150 de tests); 4 ficheros extendidos (`plataforma/personas.rs`, `doctor/mod.rs`, `glob.rs`, `i18n/catalogo/identidad.rs`); 1 test de integración nuevo en `tests/doctor.rs`; 1 adenda en el ADR F11-2; diff previsto de 450-550 líneas. La estimación guardada da [45, 74] min de implementación y [99, 153] en total; con la verificación completa (~50 min) y el cierre salen ~110 min.

### Qué hay hoy (comprobado)

- `Personas::leer` (`crates/tc2/src/plataforma/personas.rs:137`) usa `EntradaCruda` con `#[serde(deny_unknown_fields)]` (`:75-88`); valida cada entrada con `PERSONAS_ENTRADA` (`:149-171`) y los repetidos con `ID_REPETIDO`, `LOGIN_REPETIDO`, `CORREO_REPETIDO`. No hay concepto de papel.
- `identidad::personas_de_base` (`crates/tc2/src/identidad.rs:367`) lee la lista de `origin/develop`; sin fichero `motivo=sin-personas`, lista que no vale `motivo=personas` (`rechazo`, `personas.rs:105`). La usan `identidad`, `ciclo/mod.rs:615`, `lib.rs:966`, `seleccion/carril.rs:352` y `roadmap::personas_y_aviso` (panel y `doctor`).
- CODEOWNERS: no hay comprobación en `crates/tc2/src`; solo `carril.rs:420-454` (sube el carril) y `seleccion/dominios.rs`. `tc2 init` no escribe CODEOWNERS y el repo no tiene ninguno.
- `doctor` agrega hallazgos puros (`doctor/mod.rs:356`). Modelo de forma: `doctor/legado.rs` (función pura más `comprobar(e)`, llamada solo con `formato2`, `mod.rs:394-396`).
- El panel no expone personas en el JSON (solo `entradas().len()` y el login de `asignado_a`).
- ~100 listas de fixtures, ninguna con `papel`; `.taskcode/personas.yml` del repo con una entrada sin `papel`.

### Orden de construcción

1. **Esquema (`plataforma/personas.rs`)**: `pub enum Papel { Responsable, Miembro }` con `nombre()`, y `pub const PAPEL_POR_DEFECTO: Papel = Papel::Responsable;` (D1). `EntradaCruda` gana `#[serde(default)] papel: Option<String>`, validado a mano en el bucle: un valor distinto de `responsable` o `miembro` es `entrada(&t::PAPEL_NO_VALIDO)` (D7). `Persona` gana `pub papel: Papel`. Tras el bucle, si ninguna entrada es responsable (también la lista vacía), `rechazo(Mensaje::nuevo(&t::PERSONAS_SIN_RESPONSABLE).con("ruta", RUTA))`, con el mismo `motivo=personas` (D2). `Persona::es_responsable()` y `Personas::responsables()`. El doc del módulo documenta el campo y el valor por defecto. `Personas::nuevas` no cambia.
2. **i18n (`i18n/catalogo/identidad.rs`)**: `PAPEL_NO_VALIDO` y `PERSONAS_SIN_RESPONSABLE` (es/en). Ningún literal con prosa en código.
3. **Comparador (`glob.rs`)**: variante `Mayusculas::Distintas` (distingue siempre, como GitHub y GitLab con CODEOWNERS) y su caso en `el_comparador_comun`.
4. **Módulo nuevo `doctor/personas.rs`, área `personas`**:
   - Parte pura `de_textos(lista, ficheros) -> Vec<Hallazgo>` con dos hallazgos:
     - `personas lista`: `ok`; `falla motivo=personas-no-valen arreglo=.taskcode/personas.yml`; `no-comprobado motivo=sin-personas`.
     - `personas codeowners`, por orden de gravedad (gana el de más arriba; con varios ficheros gana el peor, D5): `no-comprobado motivo=sin-personas|personas-no-valen`; `aviso motivo=sin-codeowners`; `aviso motivo=taskcode-sin-dueno ruta=…`; `aviso motivo=sin-responsables ruta=… duenos=…`; `aviso motivo=dueno-no-responsable ruta=… duenos=…`; `aviso motivo=dueno-no-verificable ruta=… duenos=…`; `aviso motivo=patron-no-valido`; `ok`.
   - Lector mínimo de CODEOWNERS: salta líneas vacías y comentarios (un token que empieza por `#` cierra la línea); secciones de GitLab (`[Nombre]`, `^[Nombre]`, `[Nombre][2]` con dueños por defecto; una regla sin dueños hereda los de su sección); gana la última regla que casa dentro de cada sección y los dueños efectivos son la unión de secciones. Patrón a glob con `glob::compilar(…, Mayusculas::Distintas)`: `/` inicial o intermedia ancla a la raíz, si no se antepone `**/`; `/` final añade `**`, sin ella se prueban `p` y `p/**`. Rutas comprobadas: `.taskcode/personas.yml` y `.taskcode/config.yml` (D4). `@login` se compara sin mayúsculas con los responsables; `@org/equipo` y correos no son verificables (D6). `duenos=` como mucho 10, escapados con `escapar_valor` y `cadena_json`.
   - Parte impura `comprobar(e)` sin red ni escritura: lista con `identidad::personas_de_base`; los cuatro candidatos de la base (`.github/CODEOWNERS`, `CODEOWNERS`, `docs/CODEOWNERS`, `.gitlab/CODEOWNERS`) con un solo `git::estado::leer_blobs(e.git, e.dir, "doctor", config::BASE, &rutas)`; antes `git::commit_de` (sin base: los dos hallazgos `no-comprobado motivo=sin-base`). Se lee de la base, no del worktree.
5. **`doctor/mod.rs`**: `mod personas;` y `hs.extend(personas::comprobar(e));` dentro de `if formato2`, después de `legado` (D9). No se añade a la rama sin git (no cambia `no-comprobado=4` de `tests/doctor.rs:591`).
6. **Adenda «TASK-274» en `docs/adr/F11-2-panel-puesto-de-trabajo.md`**, bajo la pieza 8: valor por defecto `responsable` y su motivo, el rechazo al leer, los hallazgos y motivos de `doctor`, las rutas y los límites del lector. Junto al doc del módulo, es la documentación que pide el criterio 3. Recoge también, de la TASK-273, que las zonas van como sección del plan y no como campo de la tarea (desviación de forma del ADR F1-17).

### Qué no cambia (compatibilidad)

- JSON del panel: sin cambios (exponer `papel` es de la TASK-275).
- JSON de `doctor`: solo crece (dos hallazgos más en `hallazgos[]`).
- `texto_de` (lo que escribe `tc2 init`) y `identidad::aviso_sin_lista` no escriben `papel` (D8).
- `.taskcode/personas.yml` del repo no se toca.
- Fuera de alcance: órdenes de personas (TASK-279), Asignar (TASK-275), que `init` escriba CODEOWNERS, y hacer cumplir «solo un responsable aprueba o asigna».

## Zonas

- crates/tc2/src/plataforma/personas.rs
- crates/tc2/src/doctor/personas.rs
- crates/tc2/src/doctor/mod.rs
- crates/tc2/src/glob.rs
- crates/tc2/src/i18n/catalogo/identidad.rs
- crates/tc2/tests/doctor.rs
- docs/adr/F11-2-panel-puesto-de-trabajo.md

## Reutilizacion (Regla 4D)

Se reutiliza:

- `Personas::leer` y su forma de validar (`entrada(&t::…)`) y rechazar (`rechazo`): el papel se valida ahí y todos los consumidores heredan el rechazo sin tocarlos.
- `identidad::personas_de_base` para la lista de la base en `doctor`.
- `git::estado::leer_blobs` (`git/estado.rs:176`): un solo `cat-file --batch` para los cuatro candidatos; no se copia el patrón `ls-tree` + `leer_blob`.
- `git::commit_de` y `config::BASE`.
- `glob::compilar`: una variante más de `Mayusculas`, no un comparador nuevo.
- `doctor::Hallazgo` (`nuevo`, `motivo`, `con`, `arreglo`) y la forma de `doctor/legado.rs`.
- `crate::tarea::login_valido` para descartar dueños con login imposible.
- Tests: `crate::prueba::cadenas`, `comun::Fixture` con `remoto_y_clon` y `subir_a_develop`, y el filtro por área de `tests/doctor.rs:154`.

Se crea nuevo, y por qué:

- `Papel`, `Persona::es_responsable` y `Personas::responsables`: no hay nada parecido (`identidad::Rol` es otra cosa).
- `doctor/personas.rs` con el lector mínimo de CODEOWNERS: no hay lector; `carril.rs` solo mira el nombre de la ruta.

## Decisiones

| # | Decisión | Elegida y motivo |
|---|---|---|
| D1 | Valor de `papel` cuando falta | **`responsable`** (recomendada, tomada por defecto). Un solo valor fácil de documentar; todas las listas de hoy siguen valiendo; mantiene F1-6 D6a (todas firman). Alternativas descartadas: `miembro` con «si nadie declara, todas responsables» (dos reglas), `miembro` siempre (rompe todas las listas), la primera entrada (arbitraria). |
| D2 | Dónde va el rechazo «sin responsable» | **Al leer y en `doctor`**: todas las órdenes fallan cerrado; `doctor` lo enseña con `personas lista falla`. La lista vacía también se rechaza. |
| D3 | Fuerza del hallazgo y qué pasa sin CODEOWNERS | **Aviso en todos los casos** (código 0), y **sin fichero, `aviso motivo=sin-codeowners`** (recomendada, tomada por defecto): F1-5 decisión 6 exige `/.taskcode/` bajo CODEOWNERS. Contra: hoy todo proyecto, este incluido, sale con este aviso, porque `init` no lo crea. |
| D4 | Qué es «CODEOWNERS de `.taskcode/`» | Los dueños efectivos de `.taskcode/personas.yml` y `.taskcode/config.yml`, con la última regla que casa. |
| D5 | Varios ficheros CODEOWNERS | Todos los que existan; gana el peor, con `ruta=`. No depende de detectar la plataforma. |
| D6 | Equipos y correos | `aviso motivo=dueno-no-verificable`: resolverlos necesita una operación fuera del puerto (F1-4). |
| D7 | Validación de `papel` | A mano, para que el mensaje nombre la entrada. |
| D8 | ¿`init` y `aviso_sin_lista` escriben `papel`? | No: con D1 no hace falta, y un `tc2` anterior con `deny_unknown_fields` rechazaría la lista. |
| D9 | Área y sitio en `doctor` | Área `personas`, ids `lista` y `codeowners`, dentro de `formato2`, después de `legado`. |
| D10 | Mayúsculas al comparar patrones | Nueva `Distintas`: con `SegunSistema`, en Windows `/.TASKCODE/` daría un `ok` falso. Los logins sí sin mayúsculas. |

## Riesgos

- `tc2` anteriores con `deny_unknown_fields` rechazan una lista con `papel`; lo contiene D8.
- Una lista sin responsable bloquea todas las órdenes con identidad (fallo cerrado); el arreglo es un PR de `personas.yml` y `doctor` lo nombra.
- Lector parcial de CODEOWNERS (sin `\ `, `!` ni el número de aprobaciones): puede dar un aviso de más, nunca un `ok` falso. Se escribe en la adenda.
- Aviso permanente sin CODEOWNERS (D3) hasta que `init` lo escriba.
- `duenos=` de un fichero no fiable va escapado y cortado en 10.
- Dos hallazgos más en `doctor` pueden mover avisos a «y N mas»; van al final y el implementador pasa `tests/doctor.rs` entero.
- Con D1 no hay que tocar fixtures; solo el literal `Persona { … }` de `texto_de_un_usuario_se_lee`.

## Lo que el rol no cubrió

Sin rol de testing, riesgos ni dominio. Reglas dadas por hechas: entrada sin `papel` = responsable; lista vacía = sin responsable; login de CODEOWNERS fuera de la lista = no responsable; «solo responsables» = todos los dueños efectivos son responsables y hay al menos uno.

## Plan de pruebas

Criterio 1, lista sin responsable rechazada (3 tests):

1. `plataforma::personas::tests::lista_sin_responsable_se_rechaza`: dos miembros dan `personas rechazada motivo=personas` con diagnóstico es/en que nombra `responsable`; `personas: []` también; responsable más miembro se lee con `responsables()` = [la primera]. Mutante: quitar la comprobación, o hacerla solo con lista no vacía.
2. `plataforma::personas::tests::papel_no_valido_se_rechaza_nombrando_la_entrada`: `admin`, `""` y `Responsable` dan error de la entrada 2 con la pista `papel`. Mutante: valor desconocido como `miembro`, o comparar sin mayúsculas.
3. `tests/doctor.rs::personas_sin_responsable_falla_en_doctor`: `develop` con solo miembros da `personas lista falla motivo=personas-no-valen arreglo=.taskcode/personas.yml` y `personas codeowners no-comprobado motivo=personas-no-valen`. Mutante: `doctor` con `personas_y_aviso` y lista por defecto.

Criterio 2, `doctor` avisa de CODEOWNERS sin responsables (3 tests):

1. `doctor::personas::tests::duenos_efectivos_de_taskcode`: tabla sobre `de_textos` con responsable `ana` y miembro `luis` (sin ficheros: `sin-codeowners`; `/.taskcode/ @luis`: `sin-responsables`; `/.taskcode/ @ana` y debajo `* @luis`: `sin-responsables`; `* @luis` y debajo `/.taskcode/ @ana`: `ok`; `@ANA`: `ok`; `.taskcode/ @ana` sin anclar: `ok`; `/.TASKCODE/ @ana`: `taskcode-sin-dueno`; `@ana @luis`: `dueno-no-responsable`; `@org/equipo`: `dueno-no-verificable`; `docs/ @ana`: `taskcode-sin-dueno`). Mutantes: gana la primera regla; logins con mayúsculas; patrones con `SegunSistema`; sin `**/`; equipo como `ok`.
2. `doctor::personas::tests::secciones_de_gitlab_unen_duenos`: la regla sin dueños hereda los de su sección y las secciones se unen (`dueno-no-responsable`); con varios ficheros gana el peor con su `ruta=`. Mutante: una sola última regla global, o solo el primer fichero.
3. `tests/doctor.rs::codeowners_de_la_base_sin_responsables_avisa`: `develop` con `ana` (sin papel) y `luis` (miembro) y `.github/CODEOWNERS` con `/.taskcode/ @luis`; en el worktree, sin publicar, uno arreglado. Da `personas codeowners aviso motivo=sin-responsables ruta=.github/CODEOWNERS duenos=@luis`, y `tc2 doctor` por el binario sale con código 0. Mutante: leer del worktree, o hallazgo `falla`.

Criterio 3, lista sin `papel` con el valor por defecto documentado (2 tests):

1. `plataforma::personas::tests::sin_papel_es_responsable_por_defecto`: dos sin `papel` son responsables, `PAPEL_POR_DEFECTO == Papel::Responsable`; en una mezclada, la sin `papel` es responsable y la `miembro` no. Mutante: valor por defecto `Miembro`.
2. `plataforma::personas::tests::texto_de_un_usuario_se_lee`, ajustado: lo que escribe `init` se lee con `Papel::Responsable`. Mutante: `texto_de` escribe `papel: "miembro"`.

Ajuste: `glob::tests::el_comparador_comun` gana el caso `Distintas` (`SRC/A.RS` no casa con `src/*.rs` en ningún sistema). Mutante: `Distintas` como `SegunSistema`.

Regresión: todo el árbol de tests sin cambiar fixtures de `personas.yml`. Total: 7 tests nuevos y 2 ajustados; ninguno pesado.

## Troceo

Recomendación: **no trocear**.

### Parte a: papel en el esquema, rechazo y valor por defecto

Criterios 1 y 3: `plataforma/personas.rs`, catálogo y adenda (~25 min de implementación).

### Parte b: comprobación de CODEOWNERS en doctor

Criterio 2 y el test 3 del criterio 1: `doctor/personas.rs`, `doctor/mod.rs`, `glob.rs` y `tests/doctor.rs` (~35 min). Depende de la parte a.

Motivo para no trocear: la implementación suma ~60 min; lo que pasa de la hora es la verificación completa (~50 min) y el cierre, que se pagarían dos veces. La parte b depende de la a, así que irían en serie sin ganar nada, y la parte a sola dejaría el ADR con «doctor lo comprueba» sin cumplir.
