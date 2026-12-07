# Plan — TASK-170c: candidatos de duplicacion deterministas en local (parte c de TASK-170)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 75 min

Senales: 1 modulo nuevo y puro (`crates/tc2/src/regla4d/`), 3 ficheros que se extienden (hallazgos/mod.rs, hallazgos/orden.rs, git/diff.rs), texto de uso y `lib.rs`; sin esquema nuevo, sin tocar `review`, `finish`, la skill ni CI; 4 criterios, 7 tests.

**Se crea:** `regla4d/mod.rs` y `regla4d/duplicacion.rs`, puro (no conoce git ni `hallazgos`; dependencia hallazgos -> regla4d): `candidatos(nuevas: impl Iterator<Item = (&str, &BTreeMap<u32, String>)>, corpus: &[(String, String)]) -> Vec<Candidato>`, `Candidato { nuevo: (String, u32), originales: Vec<(String, u32)> }`, `markdown(c, tope) -> String`.
- Normalizar: `trim`, espacios seguidos a uno, fuera lineas vacias, sin alfanumericos (`}`, `);`) y `^(- )?uses: `.
- Bloque: 6 lineas significativas seguidas (un hueco en la numeracion del diff corta).
- Indice sobre el lado pequeno: `HashMap<String, (ruta, linea)>` con los bloques del diff; el corpus se recorre una vez; clave = texto normalizado (comparacion exacta, sin crate de hash).
- Triviales: un bloque con menos de 4 «formas» distintas no cuenta (identificadores a `a`, digitos a `0`, interior de literales vacio): descarta el `match` de literales, listas de enum o claves YAML y la llamada que delega.
- Exclusiones: rutas `tareas/` en los dos lados; blobs > 512 KiB o con NUL; coincidencias con la misma ruta que el fichero nuevo (codigo movido).
- Agrupacion: bloques consecutivos que coinciden dan un candidato en la primera linea; hasta 3 originales y «y N mas»; tope de 20 candidatos y «- y N mas».

**Se extiende:**
- `hallazgos::Diff` (hallazgos/mod.rs:516): solo `pub fn ficheros(&self)`.
- git/diff.rs: `pub(crate) fn texto_de_rama(git, dir, op, base) -> Paso<(String, String)>` junto a `ficheros_de_rama` (:26): `merge-base HEAD <base>` como `diff_paso` (:59) y `diff -U0 --no-color --no-ext-diff --no-renames <mb>`.
- hallazgos/orden.rs: suborden `candidatos --base <ref>` como brazo propio en `orden()` (:232), como `instrucciones` (:234-248): sin `--json` el bloque Markdown; con `--json` un `Informe` con `total`, `mostrados` y `con_lista("candidatos", ...)`. Reutiliza `opciones`, `es_ref`, `carpeta_actual`. Un fallo de git sale `hallazgos ok candidatos=0 aviso=<motivo>` con codigo 0; solo un error de argumentos da `Uso`. Doc del modulo y `USO_HALLAZGOS` al dia.
- `lib.rs`: `pub mod regla4d;`.

Salida alineada con taskctl (TASK-170b/revision/peticion-revision-1-rust-wasm-reviewer.md:703-713): `## Candidatos 4D`, «Pistas generadas desde el diff, no hallazgos», `### Posible duplicacion con lo que ya existia` y vinetas `` - `ruta:linea` ~ `ruta:linea`, ... y N mas ``, comparando por cuerpo.

Orden: `Diff::ficheros` -> `regla4d::duplicacion` con tests puros -> `texto_de_rama` -> suborden con test en repo temporal -> catalogo y doc.

**Fuera de alcance, sin romper criterios:** copias entre dos ficheros nuevos del mismo diff; comparar por nombre; similitud aproximada; umbrales configurables; conectarlo a `review`, `finish`, la skill o el prompt de CI; unificar las tres busquedas de merge-base (diff.rs:59, orden.rs:647, git/mod.rs:147).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `hallazgos::Diff::leer` (unico parser de diff) con un accesor nuevo.
- `git::estado::listar_arbol` (estado.rs:90, `ls-tree -r -z --name-only`) y `leer_blobs` (estado.rs:122, un `cat-file --batch`), ya usados desde estado/lectura.rs:13 y seleccion/catalogo.rs:303: no se crea otro lector (corrige al plan de 170a).
- `git::exigir` y `Subcomando::{Diff, MergeBase, LsTree, CatFile}`: sin subcomando nuevo.
- `opciones`, `es_ref`, `carpeta_actual`, `uso` (orden.rs), `Informe::con_lista`, el patron texto/`--json` de `instrucciones`.
- `git::prueba::{carpeta, sh, aislar}` para el repo temporal.

**Se crea nuevo:** `regla4d::duplicacion` (no hay detector de duplicacion en el repo; el de taskctl esta fuera y mira nombres); `texto_de_rama` (`diff_paso` solo saca `--numstat` y `ficheros_de_rama` solo nombres). «y N mas» aparece en linea en doctor/mod.rs:283 y toma.rs:53 con textos distintos; no se crea helper para un `format!` de una linea (anotado).

## Lo que el rol no cubrio

Solo arquitectura; umbrales (6 lineas, 4 formas, tope 20) sin validar con dominio; tasa real de falsos positivos sobre el repo sin medir; coste real estimado, no ejecutado. Criterios 1-3 cubiertos por la forma; el 4 lo pasa `finish`.

## Riesgos aceptados y que los contiene

- Ruido de falsos positivos (riesgos de TASK-170a): siempre pista, filtro de formas, regla `uses:`, exclusion de `tareas/`, tope 20.
- Copias entre dos ficheros nuevos no se ven (solo se compara con la base): fuera de esta parte, anotado.
- Copias dentro del mismo fichero perdidas (se salta la misma ruta): precio de no marcar codigo movido.
- Copias reales con menos de 4 formas o 6 lineas perdidas: a cambio de no marcar tablas.
- Coste: todo el arbol de la base salvo `tareas/` en memoria con dos procesos de git: tope por blob, salto de binarios, indice sobre el diff.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1: puro (`src/a.rs` 8 lineas y `scripts/b.sh` 7 en el corpus; el diff los copia en `src/c.rs` y en `scripts/d.sh` con otra sangria: exactamente 2 candidatos con la linea del original; mutaciones: desfase de uno, sin colapso de espacios); orden en repo temporal (`hallazgos candidatos --base <rama>` codigo 0 con `## Candidatos 4D` y las dos vinetas; mutaciones: corpus vacio, leer el corpus de HEAD sin excluir la misma ruta).
- C2: puro (fn con `match self` de 6 brazos literales da 0; mutacion: sin minimo de formas); puro (paso de workflow con `- uses: actions/checkout@v4` da 0; mutacion: sin regla `uses:`).
- C3 (tareas y tope): puro (copia bajo `tareas/` no sale; 25 copias dan 20 vinetas y «y 5 mas»; mutaciones: sin exclusion, sin tope).
- C4 (nunca falla): orden con `--base` inexistente da `hallazgos ok candidatos=0 aviso=...` codigo 0 (mutacion: propagar el error con `?`).
- C5: `cargo xtask verificar --perfil rapida` en `finish`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

- Fallo de git en `candidatos` da `ok` con `aviso` (recomendado).
- Umbrales fijos 6 lineas, 4 formas, tope 20, 3 originales (recomendado; sin configuracion).
- Fuera: duplicacion entre ficheros nuevos de la tarea y conexion con `review` o la skill (recomendado; tarea aparte si resultan utiles).

Respuestas (2026-12-02): opcion recomendada en las tres, por la consigna de Carlos para la cadena del H7.

## Motivo para no trocear

Ya es la parte c de TASK-170, troceada por Carlos. El detector sin su orden no entrega el criterio 1 de punta a punta y la orden sin detector no tiene contenido.

## Criterios de aceptacion de la parte

- [ ] un diff con una copia real en `.rs` y otra en `.sh` da los dos candidatos con fichero:linea del original (tests en `crates/tc2/src/regla4d/duplicacion.rs` y de la orden `tc2 hallazgos candidatos`)
- [ ] un `match` de literales y `uses: actions/checkout@` no salen como candidatos
- [ ] `tareas/` se excluye y el tope corta con «y N mas»
- [ ] los candidatos nunca hacen fallar ninguna orden (`tc2 hallazgos candidatos` sale con codigo 0 tambien si git falla)
- [ ] `cargo xtask verificar --perfil rapida` en verde
