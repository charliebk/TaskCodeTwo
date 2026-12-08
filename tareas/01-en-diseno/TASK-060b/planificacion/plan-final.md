# Plan — TASK-060b: ningún cambio del método sin dato (parte b de TASK-060)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 70 min

De la rama abierta al cierre con merge. El plan general estimaba 45 min, pero en el código hay dos cosas que no contaba. (1) El tope de claves de primer nivel ya está lleno (13 de 13), así que hace falta una adenda a F1-11. (2) Hay que regenerar `crates/tc2/esquemas/config.schema.json`. A eso se suma la ronda de revisión.

**Dónde encaja (leído en el código):**
- La puerta por versión de la 4D es `exige_autorrevision_4d(cuerpo)` (`crates/tc2/src/revision/operacion.rs:190-198`).
  - Toma la última fila `approve` de `## Transiciones` (`Cuerpo::transiciones`, `tarea/cuerpo.rs:255`) y compara su columna `version` con `distribucion::comparar` contra `AUTORREVISION_4D_DESDE = "2.0.0"` (`operacion.rs:185`).
  - Sin fila `approve`, o con una versión que no es semver, no exige nada.
  - El comentario de `operacion.rs:181-184` explica por qué el umbral es 2.0.0: esa columna mezcla versiones de taskctl (0.16.x, 0.20.x) y de tc2, y un umbral 0.x bloquearía las tareas de taskctl. En este repo taskctl ya escribe `0.22.0` (`tareas/04-terminadas/TASK-060a/tarea.md:69`).
- `paso` (`revision/mod.rs:257-415`) ya hace una comprobación con git antes de empujar: `autorrevision_en_rama` (`mod.rs:297-301`), después de `rama_y_base`, del worktree y de `url_origin`. La comprobación nueva va ahí mismo, porque necesita el diff. `Revisar::aplicar` solo ve el estado: decide sin git y se reconstruye desde la anotación (`operacion.rs:204`).
- `seleccion_de` (`mod.rs:491-535`) es `pub` pero solo la llama `paso` (`mod.rs:304`; grep en `crates/`).
  - Calcula `git::ficheros_de_rama(g, principal, NOMBRE, &git::en_origin(base), rama)` y, si falla, apunta el aviso `sin-diff` (`mod.rs:499-505`).
  - Además lee la config con `config::de_base_o_suelo_con_aviso` (`mod.rs:509`).
  - `paso` vuelve a leerla con `config::de_base` para `revisor_id` (`mod.rs:313-316`).
- `confianza::cierre::compilar_glob` (`confianza/cierre.rs:246`) ya lo usan `carril::minimo` (`carril.rs:407`) y el validador (`config/validar.rs:253`). En `carril::minimo`, un glob que no compila cuenta como si casara, para que solo pueda subir el carril (`carril.rs:396`, `415`).

**Qué se crea y qué se extiende, en orden:**
1. **Clave `rutas_metodo`** (lista de globs, por defecto `[]`):
   - `config/claves.rs::tabla()` gana `Campo::opcional("rutas_metodo", lista(texto(Regla::Glob), 0), "rutas del metodo: review exige ## Dato que lo motiva")`, con `.con_defecto(json!([]))` y `.de("F1-11 adenda de TASK-060b")`.
   - `Config` (`config/mod.rs:47`) gana `pub rutas_metodo: Vec<String>`, y `Config::suelo` (`mod.rs:329`) la pone vacía.
   - `TOPE_CLAVES` pasa de 13 a 14 (`claves.rs:14`) y se actualiza el `assert_eq!` de `claves.rs:667`.
   - Se regenera `crates/tc2/esquemas/config.schema.json` (lo vigila `tests/config.rs`, `esquema_publicado_es_el_generado`).
   - Adenda en `docs/adr/F1-11-extensiones-declaradas.md` con el mismo patrón que la de TASK-081 (`F1-11:839-862`).
   - La validación sale sola con `Regla::Glob` → `glob_malo`, como `rutas_carril` (`validar.rs:245-264`). No hace falta código nuevo.
2. **Puerta por versión compartida**: `exige_autorrevision_4d` se convierte en `pub(super) fn aprobada_desde(cuerpo: &Cuerpo, umbral: &str) -> bool`. Tanto la 4D como la regla nueva la llaman. Así se evita copiar las 7 líneas de buscar y comparar.
3. **Lectura de la sección** en `tarea/cuerpo.rs`, junto a `autorrevision_4d` (`cuerpo.rs:312`):
   - Constante `DATO_QUE_LO_MOTIVA = "Dato que lo motiva"`. Los títulos van sin `## ` y sin tildes, como `AUTORREVISION` (`cuerpo.rs:432`).
   - `pub fn dato_que_lo_motiva(&self) -> bool`: dice si alguna línea tiene un token `v<version>` válido según `distribucion::version_valida` (`distribucion/src/lib.rs:164`) y otro token con algún dígito.
4. **Comprobación pura** en `revision/operacion.rs`:
   - `pub const METODO_CON_DATO_DESDE: &str = "2.0.0";` (ver decisión 1).
   - `pub(super) fn metodo_con_dato(id: &str, rutas: &[String], globs: &[String], cuerpo: &Cuerpo) -> Result<(), Fallo>`.
   - Devuelve `Ok` si `globs` está vacía, si ninguna ruta casa (con `compilar_glob`; un glob que no compila casa, como en carril) o si `!aprobada_desde(cuerpo, METODO_CON_DATO_DESDE)`. Si no hay dato, devuelve `Fallo::de_tarea("metodo-sin-dato", Mensaje::nuevo(&txt::METODO_SIN_DATO), id)`.
   - Texto `METODO_SIN_DATO` (es/en) en `i18n/catalogo/revision.rs`, junto a `SIN_AUTORREVISION_4D`.
5. **`paso`** (`revision/mod.rs`):
   - Justo después de `url_origin`, lee la config una sola vez con `config::de_base_o_suelo_con_aviso` y calcula `ficheros_de_rama` una sola vez.
   - Llama a `operacion::metodo_con_dato` al lado de la comprobación 4D, antes de empujar.
   - `seleccion_de` pasa a recibir las rutas ya calculadas (`Result<&[String], ()>` o `Option`, para conservar el aviso `sin-diff`) y `&Config`, en vez de volver a pedirlas.
   - `revisor_id` sale de esa misma `Config`. Con config inválida, `suelo` deja `plataforma: None`, que es lo mismo que hoy da `.ok()`.

## Reutilizacion (Regla 4D)

**Se usa lo que ya existe:**
- `confianza::cierre::compilar_glob` (`cierre.rs:246`): no se crea un tercer compilador de globs.
- `git::ficheros_de_rama` (`git/diff.rs:26`): se sube de `seleccion_de` a `paso` y se calcula una vez. Hay otros usos que tienen otro rango o rama y no se unifican: `auto/mod.rs:200` (su propio flujo) y `solape.rs:228,245` (ramas ajenas).
- `distribucion::comparar` y `distribucion::version_valida`: la única comparación de versiones de tc2 (`lib.rs:181`) y el formato `X.Y.Z[-pre]`.
- La puerta por versión de `exige_autorrevision_4d`: se generaliza en `aprobada_desde`, no se copia.
- `Cuerpo::seccion` (`cuerpo.rs:182`) y el patrón de `autorrevision_4d` para leer la sección.
- `Regla::Glob` y `glob_malo` (`validar.rs:245`, `324`) para validar, igual que `rutas_carril`.
- `Fallo::de_tarea` e `Informe` para `rechazada motivo=...`, igual que `sin-autorrevision-4d`.
- Para los tests: `crate::estado::prueba::{motivo, ...}` y la `Cuerpo` de prueba de `operacion.rs::tests`.

**Se crea nuevo, con motivo:**
- La clave `rutas_metodo`. Reutilizar `rutas_carril` mezclaría dos efectos (subir el carril frente a exigir un dato). Además `rutas_carril` es un objeto con una clave por carril (`claves.rs:403-419`).
- `METODO_CON_DATO_DESDE`: es otra regla con su propio umbral, aunque hoy valga lo mismo que el de la 4D.
- `Cuerpo::dato_que_lo_motiva` y `metodo_con_dato`: hoy nada lee esa sección.

## Lo que el rol no cubrio

Solo se ha mirado la arquitectura. Quedan sin revisar:
- **Riesgos**: una cifra inventada o irrelevante en la sección; un renombrado o un fichero fuera de los globs que esquiva la regla; qué pasa si `ficheros_de_rama` falla (ver decisión 3).
- **Dominio**: si las tres rutas son todo "el método"; qué cuenta como "cifra" (¿vale la del número de versión? Propuesta: no, tiene que ser otro token).
- **Pruebas**: más allá de los mínimos de abajo.

Contra los criterios:
- **C1** (`rechazada motivo=metodo-sin-dato`): lo cubren `metodo_con_dato` y su llamada en `paso`. El test es unitario sobre la función pura. No hay test de extremo a extremo de `tc2 review`, porque exige red y PR (`Revisar::exige_red`).
- **C2** (vacía, no casa, aprobada antes): queda dentro de `metodo_con_dato`.
- **C3** (una sola llamada a `ficheros_de_rama` en `paso`, `compilar_glob`, `cargo test` y `clippy`): lo cubren el paso 5 y la ausencia de un compilador nuevo.
- **"En este repo"**: la `.taskcode/config.yml` del repo es formato 0.16. No tiene `---` ni `formato: 2` y lleva claves de `CLAVES_016`, así que tc2 la rechaza (`config/mod.rs:359`, `497-516`) y `review` usaría `suelo`, es decir `rutas_metodo` vacía. Hoy la regla no se activa en este repo hagas lo que hagas (ver decisión 2).

## Riesgos aceptados y que los contiene

- **Comprobación sintáctica**: mira que haya versión y un número; no comprueba la cifra. Lo trae arquitectura (ya estaba en el plan de 060a). Lo contiene la revisión por pares, con `tc2 metricas --informe` de la parte a a mano.
- **El umbral 2.0.0 deja fuera todas las tareas de taskctl**. Lo trae arquitectura, por el precedente de `operacion.rs:181-184`. Se acepta como hizo la 4D. Lo contiene que la regla nace para tc2.
- **Cambia la firma de `seleccion_de` (`pub`)**. Lo trae arquitectura. Lo contiene que solo tiene una llamada, la de `paso` (grep).
- **Glob que no compila = casa**. Lo trae arquitectura. Falla del lado de exigir de más, igual que en `carril::minimo`.

## Plan de pruebas

**C1 (rechazo sin dato)**: 2 tests en `revision/operacion.rs::tests`.
1. `metodo_con_dato` con `globs=["plugin/skills/**"]`, `rutas=["plugin/skills/x/SKILL.md"]` y `approve` en `2.0.0`, en tres casos: sin sección, con la sección vacía y con la sección `- v2.0.0` sin otra cifra. Los tres deben dar `motivo == "metodo-sin-dato"`. *Mutación*: devolver `Ok` siempre; aceptar la sección solo porque existe; contar la versión como cifra.
2. El mismo caso con `- v2.0.0: rondas medias 2,4 → 1,6` da `Ok`. Además, `Cuerpo::dato_que_lo_motiva` aplicado a `0.20.0` sin `v` da `false`. *Mutación*: no exigir la `v` ni `version_valida`.

**C2 (no se exige)**: 1 test con tabla de casos. `globs=[]`, la ruta `src/lib.rs` que no casa y `approve` en `0.22.0` (taskctl) o sin fila `approve` dan `Ok` sin sección. *Mutación*: quitar la puerta `aprobada_desde`, invertir la comparación o tratar `globs` vacía como "todo casa".

**C3 (una vez, sin tercer compilador, verde)**: 2 tests.
1. El test de `claves.rs` existente, con el tope a 14, más `tests/config.rs::esquema_publicado_es_el_generado` con el esquema regenerado. Uno nuevo en `validar.rs`: `rutas_metodo: ["../x"]` se rechaza con `glob_malo`. *Mutación*: declarar la clave sin `Regla::Glob`, o no regenerar el esquema.
2. La 4D sigue igual tras `aprobada_desde`: pasan los tests actuales de `operacion.rs:313-352`. *Mutación*: pasar el umbral equivocado a la 4D.

Que `ficheros_de_rama` se llame una sola vez se comprueba en la revisión con grep (una sola llamada en `revision/mod.rs`), no con un test. Ninguno es pesado: todo es puro, sin red ni remotos.

## Lo que necesita decision de una persona

**El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. **`METODO_CON_DATO_DESDE`**: el workspace está en `0.0.0` (`Cargo.toml:8`) y el `CHANGELOG.md` solo tiene `## Sin publicar`, así que tc2 aún no ha publicado ninguna versión. La "siguiente" ingenua sería `0.1.0`, pero en la columna `version` cualquier 0.x por debajo de 0.22 la superan las tareas de taskctl (este repo ya escribe `0.22.0`), y la regla se activaría en todas. Propuesta: `"2.0.0"`, la primera publicación de tc2, el mismo umbral y el mismo motivo que `AUTORREVISION_4D_DESDE`.
2. **La config del repo**: `.taskcode/config.yml` es formato 0.16, y tc2 no la lee. Añadir allí `rutas_metodo` no activa nada. Propuesta: no tocar ese fichero en esta tarea. Las tres rutas decididas se apuntan en la adenda de F1-11 y se ponen en la config al migrar el repo a `formato: 2`.
3. **Si `ficheros_de_rama` falla** con `rutas_metodo` declarada: o no se exige (como `seleccion_de`, que solo avisa `sin-diff`) o se rechaza (falla cerrado). Propuesta: rechazar, porque sin diff no se sabe si se toca el método y `push` va a fallar de todos modos.
4. **Subir `TOPE_CLAVES` a 14**, con adenda a F1-11 como la de TASK-081. La alternativa es meter la lista dentro de otra clave, y eso mezclaría conceptos (motivo por el que se descartó en `F1-11:850`). Propuesta: subir a 14.
5. **Troceo** (regla de una hora: 70 min > 60). Propuesta: no trocear. Es ya la parte b de un troceo, los 10 min de exceso son la adenda y el esquema, y partirla dejaría una clave declarada sin uso en una parte y su uso en otra.

**Respuestas de la persona (2026-12-08):**
- Decisión 1: `METODO_CON_DATO_DESDE = "2.0.0"`.
- Decisión 2: no se toca `.taskcode/config.yml`; las tres rutas van solo en la adenda de F1-11.
- Decisión 3: si `ficheros_de_rama` falla con `rutas_metodo` declarada, `review` rechaza (falla cerrado).
- Decisiones 4 y 5: `TOPE_CLAVES` sube a 14 con adenda a F1-11; no se trocea (motivo: ya es la parte b de un troceo y partirla separaría la clave de su uso).
