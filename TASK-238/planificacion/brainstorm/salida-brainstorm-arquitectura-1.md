# Brainstorm arquitectura — TASK-238, ronda 1

Base mirada: `develop` en 820ffeba (solo lectura).

## Enfoque propuesto, con rutas y nombres concretos

El cambio es de datos, no de forma: hay tres copias del mismo `sed` que sacan la tarea de la rama, más una frase en la documentación. Se amplía la alternancia de tipos y se ata a la fuente de verdad con un lint.

1. **Fuente de verdad (no se toca):** `crates/tc2/src/tarea/modelo.rs:13`
   `pub const TIPOS: [&str; 5] = ["feature", "fix", "chore", "hotfix", "release"];`
   Es pública como `tc2::tarea::TIPOS` (re-export en `crates/tc2/src/tarea/mod.rs:33`, `pub mod tarea` en `lib.rs:84`). La rama se deriva como `{tipo}/task-NNN-slug` para todos los tipos (`alta.rs:932-938`, test `rama_derivada_por_tipo_pasa_rama_valida`).
2. **Las tres copias del regex**, que pasan de `(feature|fix|hotfix)` a `(feature|fix|chore|hotfix)`:
   - `.github/workflows/carril.yml:147`: `s#^(feature|fix|hotfix)/task-([0-9]{3,}[a-z]?)-.*#TASK-\2#p` (admite el sufijo de troceo `[a-z]?`).
   - `.github/workflows/revision-ia.yml:328` (paso de la ronda) y `:365` (paso «Seleccion y prompts»): `s#^(feature|fix|hotfix)/task-([0-9]{3,})-.*#TASK-\2#p` (sin `[a-z]?`).
3. **Documentación:** `docs/ci/carril.md:19` (`feature|fix|hotfix/task-NNN-...`) pasa a incluir `chore`.
4. **Lint nuevo** en `crates/tc2/tests/carril.rs`, siguiendo el precedente de los tests de integración que leen ficheros del repo con `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../…")` (`tests/importar.rs:509`, `tests/plugin.rs:92`). El test:
   - lee los dos workflows y `docs/ci/carril.md` (sin CRLF, como hace `sin_crlf` en `xtask/src/workflows.rs:990`);
   - busca cada línea con `sed -nE 's#^(`…`)/task-` y extrae la alternancia;
   - exige que el conjunto sea `TIPOS` sin `release`;
   - exige que el número de sitios encontrados sea **exactamente** 1 en `carril.yml` y 2 en `revision-ia.yml`. Si no, un regex que cambie de forma deja de casar con el extractor y el test pasa en verde sin comprobar nada.

Orden: primero el test (se pone en rojo contra develop tal cual, porque falta `chore`), después los tres regex y la documentación.

## Qué se extiende y qué se crea

- **Se extiende:** los dos workflows (solo la alternancia; ni pasos ni permisos), `docs/ci/carril.md` y `crates/tc2/tests/carril.rs` con un `#[test]` más. El módulo de ese fichero (líneas 1-12) se presenta como «`tc2 carril` lanzado como binario»; conviene añadir una línea `//! TASK-238: …` para que el lint no quede escondido.
- **Se crea:** solo la función de test y, como mucho, un ayudante privado que extraiga la alternancia. No hace falta un módulo nuevo ni tocar `TIPOS`.
- **Lo que no se extiende, aunque lo parezca:** `xtask/src/workflows.rs` ya es el lint de workflows (perfiles `CARRIL`, `LLAMADOR_CARRIL` y `REVISION`, con su `leer()` del repo). Allí el test no puede ver `TIPOS`, porque `xtask/Cargo.toml` no depende de `tc2`, y tendría que copiar la lista, que es justo la deriva que se quiere evitar. El criterio de aceptación lo pone en `carril.rs` y esa elección es la correcta.
- **Fuera de alcance, ya visto:** `crates/tc2/src/estimacion/historico.rs:7,117` casa `merge(feature|fix): …` de los merges de la 0.16. Es otro contrato (histórico), no el de la CI, y no se toca. Tampoco `docs/ci/revision-ia.md:100,212`, que solo cita `feature/task-NNN-...` como ejemplo, no como lista.

## Límites que cruza

- **`.github/`**: sube el carril a riesgo-alto (`tests/carril.rs:70-85`); es justo la razón por la que esto se separó de la TASK-233.
- **Contrato rama → tarea de la CI:** el nombre de la rama decide si los workflows pasan `--tarea TASK-NNN` a `tc2 carril` y a `tc2 hallazgos ronda` / selección. Hoy una rama `chore/task-NNN-*` sale sin tarea: el carril se calcula solo por rutas y la puerta «tarea-no-leida» de `carril.yml:153-156` no se aplica. Con el cambio, esas ramas entran en el camino de tarea. Las consecuencias son del rol de riesgos.
- **Workflows reutilizables fijados por SHA:** los proyectos llaman a `carril.yml` y `revision-ia.yml` de TaskCodeTwo por SHA (`herencia_admitida` en `xtask/src/workflows.rs:474`; llamador por `workflow_run` en `docs/ci/carril.md`, TASK-255). El cambio solo llega a quien suba el SHA. Ninguna entrada ni salida del `workflow_call` cambia de forma, así que no hay ruptura de interfaz.
- No cruza formatos de fichero ni esquemas: el frontmatter y `TIPOS` siguen igual.

## La decisión de diseño que más me preocupa (UNA sola)

**Cómo extrae el lint los regex de los YAML.** Hay que elegir entre:

- (a) buscar el literal `(feature|fix|...)` con un patrón muy pegado al texto actual;
- (b) localizar cada línea `id=$(… sed -nE 's#^(` por su ancla `/task-` y sacar la alternancia, exigiendo un número exacto de apariciones por fichero (1 + 2).

Recomiendo la (b) con el recuento exacto. Con la (a), o sin el recuento, quien reescriba el `sed` (otro delimitador, o pasar a `[[ =~ ]]`) deja el test en verde sin que compruebe nada: el «quitar chore lo pone en rojo» del criterio se cumpliría hoy, pero dejaría de proteger mañana sin avisar.

Va unido a esto, y queda para el implementador: las copias ya difieren entre sí (`[a-z]?` solo en `carril.yml`). El lint debe comparar **solo la alternancia de tipos**, no el regex entero, o mezclaría esta tarea con otra divergencia que no le toca.
