# Plan final — TASK-266: cerrojo de confirmación por usuario

> Rol: brainstorm-arquitectura (rol único). Código leído en `develop` el 2026-12-28; se citan fichero:línea.

## Enfoque

El cerrojo ya es del SO: `estado::Cerrojo` usa `File::try_lock` (`crates/tc2/src/estado/cerrojo.rs:6-9`, `:54`), así que el SO lo suelta al terminar o morir el proceso y el fichero que queda no bloquea. Eso ya da los criterios 2 y 3. Solo cambia **dónde vive el fichero**: de `<común>/taskcodetwo/confirmacion.lock` (`tomar_confirmacion` con `dir_comun(g, dir)`, `presencia.rs:151-153`) a la raíz de datos del usuario de tc2: `%LOCALAPPDATA%\taskcodetwo\confirmacion.lock` en Windows, `$XDG_CACHE_HOME/taskcodetwo` o `~/.cache/taskcodetwo` en el resto. Es la raíz del almacén de confianza (`confianza/mod.rs:116-122`, `instalacion.rs:328-355`).

La carpeta llega **inyectada** en `presencia::Confirmacion` (`presencia.rs:201-211`), la costura ya existente (`presencia.rs:26-28`). Así cada test en proceso usa su propia carpeta: no toca el perfil real y los tests concurrentes no se bloquean entre sí. El compilador obliga a cada constructor de `Confirmacion` a decir su carpeta.

Orden de construcción:

1. **`estado/cerrojo.rs`**: `tomar_en(comun, nombre, espera)` (`:41-65`) se sustituye por `tomar_en_carpeta(carpeta, nombre, espera)` (`create_dir_all(carpeta)`, abre `carpeta/nombre`, mismo bucle de `try_lock`). `tomar(comun, espera)` (`:37-39`) queda como `tomar_en_carpeta(&huella::dir_propio(comun)?, FICHERO, espera)`. `tomar_en` desaparece (su único otro uso es `presencia.rs:153`). Actualizar el `//!` (`:1-9`).
2. **`instalacion.rs`**: tras `raices_de_cache` (`:332-355`), `Entorno::raiz_de_datos(&self) -> Option<PathBuf>` = `self.raices_de_cache().pop()`. `confianza::almacen` (`confianza/mod.rs:120-122`) pasa a `e.raiz_de_datos().map(|r| r.join("confianza"))`.
3. **`presencia.rs`**:
   - `Confirmacion` gana `pub carpeta_usuario: Option<&'a Path>` (doc: carpeta del cerrojo por usuario, TASK-266; `None` falla cerrado).
   - `tomar_confirmacion(carpeta: Option<&Path>, op, ids) -> Paso<estado::Cerrojo>` (hoy `:145-167`): con `None`, `op error` con `CERROJO_ERROR` y el error «sin carpeta de datos del usuario (LOCALAPPDATA, XDG_CACHE_HOME o HOME)»; con carpeta, `Cerrojo::tomar_en_carpeta(c, FICHERO_CONFIRMACION, Duration::ZERO)`; ramas `Ocupado` e `Io` sin cambios.
   - Doc de `FICHERO_CONFIRMACION` (`:76-80`): «uno por usuario y máquina».
4. **Llamadas** (3 en producción):
   - `ciclo/mod.rs:475` → `p::tomar_confirmacion(c.carpeta_usuario, op, id)`
   - `plan/mod.rs:489` → `p::tomar_confirmacion(c.carpeta_usuario, op, &ids.join(","))`
   - `terminar/mod.rs:156` → `presencia::tomar_confirmacion(c.carpeta_usuario, NOMBRE, id)`
   - Docs: `ciclo/mod.rs:456-457`, `plan/mod.rs:464`, `terminar/mod.rs:153-154`.
5. **`lib.rs`**: helper privado `fn entorno_de_variables() -> instalacion::Entorno` con el bloque de `dir_claude` (`:976-984`); `dir_claude` lo usa. `con_confirmacion` (`:853-869`) calcula `let carpeta = entorno_de_variables().raiz_de_datos();` y pasa `carpeta_usuario: carpeta.as_deref()`. El hijo del panel hereda `LOCALAPPDATA` (`accion.rs:126-138` solo quita tokens, `SSH_*`, `TC2_TOKEN_*`).
6. **`i18n/catalogo/presencia.rs:58-61`**: `CONFIRMACION_OCUPADA` pasa de «en este clon» a «de tu usuario en esta máquina (en este u otro clon)», es y en. Ningún test compara el texto.
7. **Docs**: `panel/trabajo.rs:9-11` añade «por usuario»; adenda TASK-266 en `docs/adr/F11-2-panel-puesto-de-trabajo.md` (decisión 6 de la pieza 2, `:148-149`, y fila N3, `:451`) con la ruta, la inyección y que no es frontera de seguridad. La fila 7 de F11-1 (`F11-1-panel-web.md:528`) queda como historia con referencia a la adenda.
8. **Tests**: ver plan de pruebas.

## Ficheros a tocar

| Fichero | Líneas | Qué |
|---|---|---|
| `crates/tc2/src/estado/cerrojo.rs` | 1-9, 33-65, tests 68-88 | `tomar_en` → `tomar_en_carpeta`; `tomar` encima; doc |
| `crates/tc2/src/instalacion.rs` | tras 355 | `Entorno::raiz_de_datos` |
| `crates/tc2/src/confianza/mod.rs` | 116-122 | `almacen` usa `raiz_de_datos` |
| `crates/tc2/src/presencia.rs` | 76-80, 145-167, 201-211, tests 802+ | campo, firma nueva, tests C3 y `None` |
| `crates/tc2/src/ciclo/mod.rs` | 456-457, 475 | llamada y doc |
| `crates/tc2/src/plan/mod.rs` | 464, 489 | llamada y doc |
| `crates/tc2/src/terminar/mod.rs` | 153-156 | llamada y comentario |
| `crates/tc2/src/lib.rs` | 853-869, 974-984 | carpeta real; helper compartido |
| `crates/tc2/src/i18n/catalogo/presencia.rs` | 58-61 | texto |
| `crates/tc2/src/panel/trabajo.rs` | 9-11 | doc |
| `crates/tc2/tests/comun/mod.rs` | tras 112 | `Fixture::datos()`, `Fixture::carpeta_usuario()` (calculada con `Entorno::de_variables(...).raiz_de_datos()` y `LOCALAPPDATA`/`XDG_CACHE_HOME` = `datos`), `Fixture::entorno_datos()` |
| `crates/tc2/tests/aprobar.rs` | 607, 651, 704, 739, 948, 1041, 1100, 1150; 955-967; 772-860; nuevos | campo; cerrojo por usuario; aislar binario; C1 y C2 |
| `crates/tc2/tests/terminar.rs` | 1907, 1926, 1986, 2004; 1931-1935 | campo; cerrojo sostenido |
| `crates/tc2/tests/criterios.rs` | 123, 152 | campo |
| `crates/tc2/tests/ronda_extra.rs` | 110, 140 | campo |
| `crates/tc2/tests/panel_servidor.rs` | 851-861 | `LOCALAPPDATA` y `XDG_CACHE_HOME` = `f.datos()` |
| `docs/adr/F11-2-panel-puesto-de-trabajo.md` | 148-152, 451 | adenda |

## Reutilización (Regla 4D)

- `estado::Cerrojo` tal cual (usado también en `estado/transaccion.rs:267`, `estado/montaje.rs:196`, `migrar.rs:1452`, `migrar/aplicar.rs:888`). Quitar `tomar_en` evita dos constructores casi iguales.
- `presencia::tomar_confirmacion` y `FICHERO_CONFIRMACION` siguen siendo el único punto de entrada (ADR F11-2:151-152); mismo contrato de salida.
- `raiz_de_datos()` extrae el `.pop()` de `confianza::almacen` para no copiarlo. Sin crate `dirs` ni lectura manual de `LOCALAPPDATA`.
- Helper `entorno_de_variables()` en `lib.rs` compartido con `dir_claude`.
- Inyección por `Confirmacion`: sin variable `TC2_*` nueva.
- Dobles: `comun::presencia::Fijo` con `durante` (`tests/comun/presencia.rs:56-79`).
- Proceso hijo: patrón de `tests/estado_concurrencia.rs:25-92` (relanzar el ejecutable de tests con `--exact` y `TC2_HIJO_*`).
- Aislamiento de `LOCALAPPDATA`/`XDG_CACHE_HOME`: precedente `tests/comun/verificacion.rs:170-171`, `:215`.

## Decisiones

| # | Decisión | Alternativas | Motivo |
|---|---|---|---|
| D1 | Ruta `<raíz de datos>/confirmacion.lock` (`%LOCALAPPDATA%\taskcodetwo\` en Windows) | `%APPDATA%`; `%TEMP%`; mutex Win32 con nombre | Roaming no pinta nada en un cerrojo de máquina; TEMP se limpia; el mutex pide FFI/crate, es por sesión y no cubre otras plataformas. La raíz ya la usan instalador, lanzador y confianza. |
| D2 | Inyección por `Confirmacion.carpeta_usuario` | Leer `LOCALAPPDATA` dentro; variable `TC2_CERROJO_DIR` | Los tests en proceso tocarían el perfil real y se pelearían por el fichero; la variable contradice `presencia.rs:26-28`. |
| D3 | Sin carpeta de datos: falla cerrado (`error`, sin diálogo) | Volver al cerrojo por clon | Dos caminos es Desviación y reabre el intercalado. |
| D4 | `Option<&Path>` | `&Path` resuelto en `lib.rs` | `con_confirmacion` es genérica y no puede devolver `Informe` antes de `f`. |
| D5 | Los `confirmacion.lock` viejos por clon se dejan | Borrarlos | Vacíos e inertes; no escribir en `.git` sin necesidad. |
| D6 | Tests nuevos en `aprobar.rs` | Binario de tests nuevo | Fixtures ya allí; un enlazado menos. |

Decisiones de persona (tomadas con lo recomendado, revisables al aprobar): D1 sí; D3 sí (falla cerrado); R2 aislar solo los dos tests del binario que llegan a `--confirmar so`; R3 aceptado (no es frontera de seguridad, lo dice la adenda).

## Riesgos

- **R1** Liberación diferida en Windows al morir el proceso (`LockFileEx`): el test de C2 reintenta ~10 s cada 20 ms.
- **R2** Tocar el perfil real en tests: lo contienen D2 y aislar los dos tests del binario con `--confirmar so` (`aprobar.rs:772-860`, `panel_servidor.rs:847-861`). Un test futuro sin aislar crearía un fichero vacío inocuo.
- **R3** No es frontera de seguridad: otro `LOCALAPPDATA` se salta el cerrojo, pero solo logra otro diálogo de Hello que la persona tiene que aceptar.
- **R4** `desinstalar` borra la raíz (`desinstalar/maquina.rs:291`); con una confirmación en curso el borrado puede fallar. Raro e inocuo.
- **R5** Mismo usuario en dos sesiones de Windows comparte el cerrojo: es lo que pide «por usuario».
- **R6** Texto de `CONFIRMACION_OCUPADA`: se cambia en el paso 6.

## Plan de pruebas

Dobles de `tests/comun/presencia.rs` y `f.carpeta_usuario()`; ningún test lanza Windows Hello.

**C1. Dos clones a la vez: el segundo sale `confirmacion-ocupada` sin diálogo.**
- **T1a** (`aprobar.rs`, en proceso): clon A (`preparar_hito`) y clon B (`f.otro_clon(&bare, "b")`) con la misma `f.carpeta_usuario()`. El confirmador de A es un `Fijo` cuyo `durante` lanza `lote_confirmado` sobre B con su propio `Registro`. Comprueba: B da `["approve rechazada id=TASK-001 motivo=confirmacion-ocupada"]`, registro de B vacío (ningún `confirmar`), A acaba `ok`. Mutación: carpeta por clon o quitar `tomar_confirmacion` → B confirma y falla.
- **T1b** (`aprobar.rs`, binario): el test sostiene `tomar_confirmacion(Some(&f.carpeta_usuario()), ...)` y lanza `tc2 approve TASK-001 --confirmar so` en otro clon con `con_firma(...)` y `f.entorno_datos()`. Espera código 3 y `motivo=confirmacion-ocupada`, huella del remoto igual. Control positivo: suelta y relanza; el motivo es el del canario de `aprobar.rs:778-784`, no `ocupada`. Mutación: `lib.rs` pasa `None` u otra ruta → falla.

**C2. Se libera al terminar o morir el hijo.**
- **T2** (`aprobar.rs`): test `hijo_confirmacion` que sale enseguida sin `TC2_HIJO_CARPETA_USUARIO`; con ella toma `tc2::presencia::tomar_confirmacion(Some(dir), "approve", "TASK-001")`, escribe `tomado` y espera `soltar` (≤60 s). El principal lo lanza dos veces con `current_exe() hijo_confirmacion --exact --nocapture --test-threads=1`:
  - muerte: `tomado` → padre `ocupada` → `kill()`+`wait()` → reintenta hasta `Ok` (~10 s); el fichero sigue existiendo;
  - final normal: `tomado` → `ocupada` → `soltar` → `wait()` ok → `Ok`.
  - Mutación: fichero marcador (`create_new` + borrar en `Drop`) deja el marcador tras `kill` y vence el plazo; sin tomar el cerrojo falla el primer `ocupada`.
- La liberación al soltar en el mismo proceso ya la cubren `aprobar.rs:967-978` y `terminar.rs:1943-1945`; solo se adaptan.

**C3. Un cerrojo huérfano de un proceso muerto no bloquea.**
- **T3a** (unitario en `presencia.rs`, `crate::git::prueba::carpeta`): `confirmacion.lock` con basura (`"pid=999999\n"`); `tomar_confirmacion(Some(dir), ...)` da `Ok`; con él tomado, otro intento da `ocupada`; tras soltar, el fichero sigue y otro intento da `Ok`. Mutación: `create_new(true)` o tratar como ocupado un fichero existente → falla.
- **T3b**: mitad «muerte» de T2.
- Extra: `tomar_confirmacion(None, ...)` da `approve error` (D3).

**Ajustes**: los 16 literales de `Confirmacion` ganan `carpeta_usuario: Some(&usuario)`; `aprobar.rs:958` y `terminar.rs:1934` sostienen con `Some(&usuario)`. El test de `cerrojo.rs:74-87` sigue valiendo vía `tomar`.

**Verificación** (un solo cargo a la vez, target propio): `cargo fmt --all`; `cargo clippy -p tc2 --all-targets -- -D warnings`; `cargo test -p tc2 --lib presencia cerrojo confianza`; `--test aprobar`, `terminar`, `criterios`, `ronda_extra`, `panel_servidor`, `verificar`, `estado_concurrencia`; la verificación completa la lanza el orquestador.

Duracion estimada: 75 min

Señales: 10 ficheros de producción con cambios pequeños (60-80 líneas); 16 literales y 2 sostenes en 4 binarios de tests; 4 tests nuevos (uno con hijo y plazo); aislar dos tests del binario; un texto i18n y una adenda ADR; 7 binarios de integración en serie.

## Troceo

Pasa de 60 min. **Recomendación: no trocear** (decisión por defecto tomada).

### Parte a: cerrojo por usuario y tests en proceso
Pasos 1 a 7, los 16 literales, aislar los dos tests del binario, T1a y T3a (~40 min).

### Parte b: cableado del binario y muerte del hijo
T1b y T2 (~35 min).

**Motivo para no trocear**: la parte a ya cambia el comportamiento visible; publicarla sin T1b dejaría sin test el cableado real de `lib.rs` y sin T2 el criterio 2. Las dos partes tocan los mismos ficheros (`aprobar.rs`, `comun/mod.rs`): trocear añade una ronda de revisión y conflictos sin bajar riesgo. Lo que alarga es compilar y probar, no el diseño.
