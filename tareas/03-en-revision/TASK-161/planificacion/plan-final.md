# Plan — TASK-161: Regla 4D: Fecha, lectura y proceso

Plan del rol brainstorm-arquitectura, el único que resolvió `taskctl plan`, contrastado con `develop` tras las olas 1 a 10. Incluye el arrastre MEN-4 de TASK-153. No se han lanzado los roles de riesgos, testing ni dominio.

## Enfoque propuesto

El cálculo de calendario puro pasa a la caja hoja `crates/distribucion`, en un módulo nuevo `distribucion::fecha` con `instante`, `fecha_de_dias`, `dias_desde_epoca`, `dias_del_mes` y `ahora`. El precedente es F2-12, que ya movió `sha256` allí para compartirlo entre `xtask` y `tc2`. Desde `tc2` todo se sigue llamando `crate::fecha`, que reexporta lo de la caja y conserva `hoy` y `ms_de_iso`. Lo de lectura acaba en `crate::lectura`, el ejecutable en `version` y la orden de shell en `proceso`.

El criterio para cada llamada es este: donde el sitio actual de `tc2` es el correcto se reexporta (`fecha`, `git::es_sha`), y donde estaba mal se cambian todas las llamadas (`identidad::ahora`).

Duracion estimada: 85 min

Un commit por ID, en este orden:

1. **4D-53.**
   - Se crea `crates/distribucion/src/fecha.rs` con `instante` y `fecha_de_dias`, movidas tal cual desde `tc2/src/fecha.rs:10-35` junto con sus tests. `tc2::fecha` las reexporta.
   - Se borra `xtask::fecha_utc` (`xtask/src/main.rs:428-449`) y sus asserts (`:710-711`); sus usos (`:394-395`) llaman a `distribucion::fecha::instante`.
   - Se quita el comentario de `tc2/src/fecha.rs:5-6` que dice que xtask tiene su copia.
2. **4D-51.**
   - `ahora()` se escribe en `distribucion::fecha` (0 si el reloj está antes de 1970) y `tc2::fecha` la reexporta.
   - Se borran las copias:
     - `identidad::ahora` (`:270-276`);
     - `plataforma/app_github.rs:306-311`;
     - el cálculo en línea de `plataforma/errores.rs:69-72`;
     - `xtask::segundos_unix` (`main.rs:408-412`).
   - `alta::hoy` (`alta.rs:720-727`) pasa a `fecha::hoy()`.
   - Todas las llamadas a `identidad::ahora`, en `src` y en `tests`, pasan a `fecha::ahora`.
   - Se quitan también las copias de los tests: `tests/identidades.rs:60-65`, `tests/plataforma.rs:821-825` y `tests/arnes_e2e/mod.rs:70`.
3. **4D-52.**
   - `dias_desde_epoca` y `dias_del_mes` (`inventario.rs:660-679`) van a `distribucion::fecha`.
   - `ms_de_iso` (`inventario.rs:681-750`) va a `tc2::fecha` con sus asserts.
   - Sus llamadas pasan a `crate::fecha::ms_de_iso`: `estimacion/real.rs:126`, `plataforma/app_github.rs:257`, `tarea/cuerpo.rs:249` e `inventario.rs:766`.
4. **MEN-4 (de TASK-153).**
   - `es_sha` se mueve tal cual desde `git/mod.rs:188-192`, con su test, a `distribucion::es_sha`. `git/mod.rs` hace `pub(crate) use distribucion::es_sha;`.
   - En `xtask` se borran `workflows.rs:415-417` y el cierre `hex` de `main.rs:424-425`; `commit_actual` usa `distribucion::es_sha`.
5. **4D-54.**
   - `lectura` gana `si_existe(ruta) -> io::Result<Option<Vec<u8>>>`, el núcleo de `opcional`, que pasa a construirse sobre ella.
   - Se borra `inventario::leer_fichero` (`:281-288`) y sus usos (`:303` y `:309`) llaman a `lectura::si_existe`.
6. **4D-55.**
   - `lectura` gana `texto_acotado_lossy(r: impl Read, tope) -> io::Result<Option<String>>`, y `texto_con_tope_lossy` se construye sobre ella.
   - Gana también `stdin_de_claude_code() -> String`: con tope y lossy, y vacío si falla o pasa del tope.
   - Una sola constante de 1 MiB sustituye a `progreso::LIMITE_STDIN` y a la de `verificacion/ejecutar.rs:46`.
   - Lo llaman `progreso/mod.rs:364-368` y `verificacion/ejecutar.rs:137-138`.
7. **4D-58.**
   - `seleccion::orden::Entorno.stdin` pasa a `&dyn Fn() -> io::Result<Option<String>>`, y `lib.rs` le pasa `lectura::texto_acotado_lossy(std::io::stdin(), TOPE_RUTAS)`.
   - De `leer_con_tope` sale `texto_o_informe(comando, p, leido)`, que usan `--rutas -` y `leer_con_tope`.
   - Desaparecen el `String::from_utf8` estricto y el «mas de N bytes» duplicado, y la documentación de `orden.rs:9-11` pasa a ser cierta.
8. **4D-56.**
   - `version.rs` gana `ejecutable(op) -> Result<PathBuf, Informe>` (`current_exe` más el informe `NO_SE_LEE_EL_EJECUTABLE`) y una función privada `ilegible(op, ruta, e)`, que también usa `version::datos` (tercera copia).
   - Lo llaman `lib.rs:344-354` y `actualizar_cli.rs:151-162`.
9. **4D-57.**
   - `orden_de_shell` (`verificacion/ejecutar.rs:319-344`) pasa a `proceso.rs` como `pub(crate)`.
   - Sobre ella se crea `#[cfg(test)] proceso::prueba::shell(windows, unix) -> Command`.
   - Lo usan el test de `proceso.rs:90-101` y `actualizar_cli.rs`, cuyo `shell` (`:770-784`) se borra.

**No se trocea**, aunque pase de 60 min. Lo largo (4D-51) es mecánico, los nueve commits dependen en cadena de `distribucion::fecha` y de `lectura::texto_acotado_lossy`, y la consigna de las cadenas es sin trocear.

## Reutilizacion (Regla 4D)

- **Se reutiliza:**
  - la caja `distribucion`, que ya comparten `xtask` y `tc2`;
  - `lectura::acotado`, `texto_con_tope_lossy`, `no_se_lee` y `opcional`;
  - `git::es_sha`, que se mueve sin cambios;
  - `NO_SE_LEE_EL_EJECUTABLE`;
  - `proceso` y el patrón de `git::prueba`;
  - los tests de `fecha.rs` y `git/mod.rs`, que se mueven en vez de reescribirse.
- **Se crea, y por qué:**
  - `distribucion::fecha`: `xtask` no puede depender de `tc2`;
  - `lectura::si_existe`: el inventario necesita el `io::Error`;
  - `texto_acotado_lossy`: stdin es un `Read`;
  - `stdin_de_claude_code`: lo usan dos sitios idénticos;
  - `version::ejecutable` e `ilegible`: tres copias;
  - `proceso::prueba::shell`: dos copias en tests.
- **Copias de más que entran:** `xtask::segundos_unix`, la segunda constante `LIMITE_STDIN`, `version.rs:65`, el «mas de N bytes» de `orden.rs:430` y las copias de `ahora` en los tests.
- **No son el mismo concepto:**
  - `confianza/cierre.rs:211` y `progreso/mod.rs:108`: mtime, no el reloj;
  - `instalacion.rs:202` y `main.rs:22`: otro contrato de `current_exe`;
  - `desinstalar/puertos.rs:248`: solo Windows;
  - `distribucion::hash_valido`: siempre 64;
  - `tarea/modelo.rs:130` y `verificacion/informe.rs:129`: comprueban la forma de la fecha, no su valor.
- **Mismo patrón, fuera de las filas del informe:** `git/rama.rs:255-259` e `init/aplicar.rs:92-96` (decisión D4).

## Riesgos aceptados y que los contiene

- **`distribucion` lee el reloj (`ahora`).** Es una función de tres líneas, sin ficheros ni red, y se corrige el doc de su `lib.rs:5`.
- **Desaparece API pública:** `tc2::identidad::ahora` y `progreso::LIMITE_STDIN`. Lo contiene que la lib solo la consumen el binario y los tests del repo, y que todos se actualizan en el mismo commit.
- **`xtask` rechaza un pin `uses: x@<sha>` en mayúsculas y acepta uno de 64.** Ningún workflow de `.github/` tiene un pin en mayúsculas (grep: 0).
- **El ayudante de shell de los tests pasa a `/d /s /c` en Windows.** Es la misma forma que usa `tc2 verificar`, y lo cubren los tests de `proceso` y `actualizar_cli`.
- **Más de 1 MiB de stdin en la status line da entrada vacía en vez de cortada.** Lo observable no cambia: un JSON cortado tampoco se analizaba.

## Plan de pruebas

Cada test nuevo va con el mutante que debe ponerlo en rojo:

- **4D-53:** se mueven `fechas_civiles` e `instante_en_utc`. Mutante: `div_euclid` por `/` en `fecha_de_dias`.
- **4D-52:** `dias_desde_epoca_es_la_inversa_de_fecha_de_dias` (con -1, 0, 11_016, 20_772 y el 29 de febrero de 2024 y de 2000), y se mueven los asserts de `ms_de_iso`. Mutante: `mes <= 2` por `mes < 2`.
- **4D-51:** `ahora_es_reciente`. Mutante: `ahora` devuelve 0.
- **MEN-4:** se mueve el test de `es_sha`, y un test de `xtask` comprueba que un pin en mayúsculas se rechaza. Mutante: volver a `is_ascii_hexdigit`.
- **4D-54:** `si_existe_distingue_ausente_de_ilegible`. Mutante: `Err(_) => Ok(None)`.
- **4D-55:** test unitario de `texto_acotado_lossy` (`0xff` da `U+FFFD`; `tope+1` da `None`) y test de integración en `tests/progreso.rs` con un byte no UTF-8 por stdin. Mutante: volver a `read_to_string`.
- **4D-58:** en `tests/revisoras.rs`, `--rutas -` y `--rutas <fichero>` con las mismas rutas no UTF-8 dan el mismo informe. Mutante: `String::from_utf8` estricto en la rama de `-`.
- **4D-56:** test de `ilegible`: `version error` sin `ruta=` y el diagnóstico con `current_exe`. Mutante: `ruta_en_linea` a `true`.
- **4D-57:** siguen valiendo los tests de `proceso`, `ejecutar_con_limite` y `tests/verificar.rs`. Mutante: `prueba::shell` siempre con `sh`.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»). Se aplica la opción recomendada en cada una:

- **D1.** `ahora` vive en `distribucion::fecha` y `crate::fecha` la reexporta: aplicada.
- **D2.** `xtask` acepta el `distribucion::es_sha` único (40 o 64, minúsculas): aplicada.
- **D3.** Un stdin de Claude Code de más de 1 MiB da entrada vacía: aplicada.
- **D4.** `git/rama.rs:257` e `init/aplicar.rs:94` (texto estricto con otra semántica) se anotan como pendiente en el `## Resultado`: aplicada.
- **D5.** Se reexporta donde el sitio en `tc2` es el correcto y se cambian las llamadas donde no lo es: aplicada.
- **D6.** `orden_de_shell` se mueve a `proceso` y el ayudante de test se construye sobre ella: aplicada.
- **Trocear:** no.
