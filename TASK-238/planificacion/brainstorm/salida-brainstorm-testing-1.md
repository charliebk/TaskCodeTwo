# Salida brainstorm — TASK-238, rol testing (ronda 1)

Base mirada: develop `820ffeba`. Todo lo citado lo he leído en ese árbol.

## Qué es observable sin llamar a ningún agente

- **Hoy hay 3 regex de rama, no 4** (los ha buscado `Grep` en todo el repo, sin contar `tareas/`):
  - `.github/workflows/carril.yml:147`, job `calcular`, paso «Carril efectivo»: `^(feature|fix|hotfix)/task-([0-9]{3,}[a-z]?)-.*`
  - `.github/workflows/revision-ia.yml:328`, job `preparar`, paso «Ronda anterior», y `:365`, paso «Seleccion y prompts»: `^(feature|fix|hotfix)/task-([0-9]{3,})-.*` (**sin `[a-z]?`**)
  - `docs/ci/carril.md:19`, en prosa: `` `feature|fix|hotfix/task-NNN-...` ``
- La fuente de verdad de los tipos es `tc2::tarea::TIPOS = ["feature","fix","chore","hotfix","release"]` (`crates/tc2/src/tarea/modelo.rs:13`, reexportada en `tarea/mod.rs:33`, y `tarea` es `pub mod` en `lib.rs:84`). La usa un test de integración.
- El productor de ramas es público: `tc2::alta::rama_de(id, tipo, titulo)` → `git::nombre_de_rama` = `format!("{tipo}/{id_minusc}-{slug}")` (`crates/tc2/src/git/mod.rs:322`). `alta.rs:932` (`rama_derivada_por_tipo_pasa_rama_valida`) ya fija que da `{tipo}/task-029-...` para todos los TIPOS.
- **El efecto observable del fallo** está en `carril.yml:153-163`: si la rama nombra una tarea que no se lee, el check sale en **rojo**. Con `chore/task-NNN-x` el `sed` no devuelve id, así que `tarea=()` queda vacío y el check sale **verde sin tarea**: falla abierto. Eso se puede reproducir con el arnés que ya existe en `xtask/src/workflows.rs:3948`, `el_check_carril_falla_cerrado`, que ejecuta el `run` real del paso con `bash` y con `git`, `tc2` y `gh` falsos. El caso `calcular(sin_tarea, 0, "fix/task-999-x")` da `failure`, y el mismo caso con `chore/...` hoy da `success`.
- En `revision-ia.yml` el efecto es que `tc2 hallazgos ronda` y la selección van sin `--tarea`. Para verlo, el paso que lo hace hay que ejecutarlo con `tc2` falso que registre sus argumentos (no hay arnés hoy para esos dos pasos).

## Plan de pruebas, cada una con su mutación

**P1. Lint de texto en `crates/tc2/tests/carril.rs`** (lo que pide el criterio). Esto es lo que vale del borrador de 2026-12-20:
- `esperados` sale de `tc2::tarea::TIPOS` menos `release`, ordenado. Se compara con el grupo de cada regex, ordenado, usando `Vec` con `assert_eq!`, nunca `HashSet` (ver trampas).
- Recorre **todas** las líneas que contienen `/task-` en los dos YAML, no solo las que contienen `sed -nE 's#^(`. Así, un regex escrito de otra forma no se escapa del filtro.
- Exige un número **exacto** de regex por fichero (`carril.yml` 1 y `revision-ia.yml` 2), no `>=` como el borrador.
- Mutaciones que la ponen roja:
  - (a) quitar `chore|` de cualquiera de los 3 regex;
  - (b) añadir `release|`;
  - (c) duplicar `fix|fix`;
  - (d) añadir un cuarto regex `^(feature|fix)/task-` en otro paso de `revision-ia.yml` (el conteo exacto lo detecta);
  - (e) añadir un tipo a `TIPOS` en `modelo.rs` sin tocar los YAML.

**P2. Doc en el mismo test**: extraer el grupo de `` `(…)/task-NNN-...` `` de `docs/ci/carril.md` y compararlo igual que en P1. Cubre el criterio 1, que el borrador no cubría. Mutación: quitar `chore|` de la doc.

**P3. Comportamiento, no texto (recomendada como complemento).** Añadir a `el_check_carril_falla_cerrado` (xtask) un caso por cada tipo de TIPOS salvo `release`: `calcular(sin_tarea, 0, &rama)` debe dar `conclusion=failure`. Lo ideal es que `rama` la genere `tc2::alta::rama_de("TASK-999", tipo, "x")`, que es el contrato entre productor y consumidor. Pero `xtask` no depende de `tc2` (`xtask/Cargo.toml`), así que dentro de xtask la lista va escrita a mano, o la prueba pasa a `tests/carril.rs` con su propio `bash`.
- Mutaciones que P1 no ve y esta sí:
  - (f) `sed -nE` → `sed -n` (BRE: el `|` pasa a ser literal y el texto del grupo no cambia);
  - (g) quitar el `^`, o `/task-` → `/tarea-`;
  - (h) cambiar `nombre_de_rama` a `{tipo}-task-…` (solo con `rama_de`);
  - (i) `\2` → `\1`.
- Si se acota, basta con `chore/task-999-x` → `failure`. La mutación (a) en `carril.yml` la pone roja.

**P4 (opcional, en el mismo arnés).** Ejecutar el `run` de los dos pasos de `revision-ia.yml`, «Ronda anterior» y «Seleccion y prompts», con un `tc2() { echo "$@" > args; }` falso, y comprobar que `--tarea TASK-238` aparece con `chore/task-238-x`. Mutación: (a) en `revision-ia.yml:328` o `:365`. El coste es alto, porque esos pasos leen `ronda.json`, `jq`, etc. Solo merece la pena si no basta con que P1 detecte (a) en esos sitios.

## Aserciones trampa que hay que evitar en esta tarea concreta

- `texto.contains("chore")` sobre el fichero entero: un comentario que diga «chore» lo pone en verde aunque el regex no lo tenga. Hoy no hay ningún «chore» en `.github/workflows` y la propia tarea tienta a añadir un comentario.
- Comparar con una lista literal `["feature","fix","chore","hotfix"]` en vez de con `TIPOS`: el test no envejece con el código, y la mutación (e) no lo pone rojo.
- Usar `HashSet` o `contains` por tipo en lugar de igualdad de listas ordenadas: no detecta `release|` añadido ni duplicados.
- `vistos >= minimo` del borrador: un regex nuevo con otra forma escapa al filtro `sed -nE 's#^(` y el test sigue verde.
- Partir con `split(")/task-")` y dar por bueno lo que sigue: el sufijo de id, `[a-z]?` en carril y nada en revision-ia, queda fuera de toda aserción. Esa divergencia ya existe hoy: una rama `fix/task-066a-…` casa en carril y no en revision-ia. Cualquier test que compare solo el grupo de tipos la mantiene oculta. Si la tarea no la corrige, que lo diga y no la oculte (decidirlo es de dominio y riesgos, no mío).
- Un lint en verde no demuestra que el `sed` case: es solo texto. Sin P3, la mutación (f) pasa.
- El caso `calcular(ok, 0, "chore/task-001-x")` → `success` no prueba nada, porque también da `success` cuando el regex no casa. El caso que discrimina es `sin_tarea` → `failure`.

## Qué pruebas existentes cambian de expectativa

- **Ninguna cambia de expectativa.** `el_check_carril_falla_cerrado` usa solo `fix/task-…` y `otra-rama`, y sigue valiendo. `rama_derivada_por_tipo_pasa_rama_valida` (`alta.rs:932`) ya incluye `chore` y sigue siendo la red de regresión del lado productor.
- Siguen como red de regresión: los tests de `tests/carril.rs`, que no leen los workflows; `el_llamador_de_carril_esta_una_sola_vez_en_la_guia` (`workflows.rs:3601`), que lee `docs/ci/carril.md` pero el bloque `name: carril`, no la línea 19; y el lint de `lint_carril` (xtask).
- Si se hace P3 con un bucle por tipo, `el_check_carril_falla_cerrado` crece pero no cambia lo que ya afirma.

## Cómo envejece

- **Un tipo nuevo en `TIPOS`** (p. ej. `docs` o `refactor`): con P1 basado en `TIPOS`, el test se pone rojo hasta que alguien toque los 3 regex y la doc. Esto es lo buscado. Con lista literal, envejecería en silencio.
- **Un cuarto consumidor del nombre de rama** (otro workflow, un script de `plugin/`, `primera-tarea.sh`): P1 solo mira los dos YAML. Para que no se escape, el lint debería recorrer `.github/workflows/*.yml` enteros buscando `/task-` y fallar ante cualquier regex que no esté en su lista conocida.
- **El formato del id cambia** (sufijo de troceo `[a-z]?`, ids de 4 cifras ya cubiertos por `{3,}`): sin una aserción sobre el sufijo, carril y revision-ia siguen divergiendo. Si se decide unificarlo, conviene un test que exija que los 3 regex sean idénticos carácter a carácter, lo que mata la divergencia de raíz.
- **`release` deja de ser la excepción**, o `hotfix` cambia de prefijo (`PREFIJO_HOTFIX`): la exclusión `!= "release"` está escrita a mano en el test. Conviene un comentario que remita al motivo para que nadie la copie a ciegas.
- **El regex se refactoriza a una variable o a un script compartido** (`scripts/rama-a-tarea.sh`): el lint de texto deja de encontrar líneas y, con el conteo exacto, se pone rojo, que es lo correcto. Entonces habría que mover la prueba a P3 (comportamiento), que sobrevive al refactor.
