# Plan — TASK-166: Regla 4D: Tests que no prueban

Este plan sale del rol brainstorm-arquitectura, el único que lanzó `taskctl plan`, y está contrastado con `develop` (e972ea9). No se han lanzado los roles de riesgos, testing ni dominio. Se comprobaron los cinco hallazgos y el arrastre contra el código actual, y siguen todos abiertos. Algunas líneas se han movido:
- **4D-81:** la comprobación del target está hoy en `actualizar_cli.rs:714` y la del protocolo en `:720` (el informe decía `:720` y `:726`). Los cuatro `Err(format!)` en prosa de `comprobar_nuevo` están en `:701`, `:712`, `:715` y `:718`. Hay un quinto `Err(format!` en prosa en `:482`.
- **4D-82:** `guarda.rs:12` (`EXTERNOS`) sin cambios. `desinstalar/mod.rs:546` cae hoy dentro de `mod tests`. Los puntos de entrada de prosa de ese fichero están en `:484` (`.con("error", e.to_string())`) y en `.map_err(externo)` (`:423`, `:443`, `:447`, `:464`, `:470`).
- **4D-83:** el `contains(r) || contains("\"doc/")` está en `inyeccion.rs:392`, dentro del bucle `:390-395`.
- **4D-84:** la lista está en `inyeccion.rs:732-742` y el caso en `casos.json:156`. La lista ya trae una fila de tabla y `<details>`; faltan `<b>html</b>`, `:smile:` y la cabecera de la tabla (`| veredicto | verde |` y `|---|---|`).
- **4D-85:** sin cambios: `puerto.rs:660-661` y `F1-4…md:424`.
- **Arrastre (MEN-1 de TASK-162):** sin cambios: `tablero.rs:239`, `seleccion/tabla.rs:265-266` y `plan/operacion.rs:228`.

## Enfoque propuesto

Duracion estimada: 90 min

Cada hallazgo se cierra donde ya está la comprobación. No se crean ficheros de test ni ayudantes nuevos: se extienden el doble `tc2_falso`, la guarda de i18n y el parser `hallazgos::Diff`, que ya existen. Va un commit por ID, en este orden: 81, 82, 83, 84, 85 y arrastre. Los pasos no dependen entre sí.

1. **4D-81 (`examples/tc2_falso.rs`, `tests/actualizar_cli.rs`): casos de target y protocolo.**
   - `tc2_falso` cambia `TC2_FALSO_SHA256` por `TC2_FALSO_JSON`: si existe, escribe tal cual ese JSON de `version --json`; si no, da el de hoy (D1).
   - `el_binario_nuevo_que_no_responde_bien_es_rechazado_y_no_toca_nada` construye el JSON con `serde_json::json!` a partir de `{version: VERSION_Y, protocolo: distribucion::PROTOCOLO, target: target().alias, sha256: hex(vy)}`, y cada caso cambia un solo campo: `no-arranca`, `otra-version`, `otro-sha256`, `otro-target` y `sin-protocolo`.
   - `lanzar_con` hace `env_remove("TC2_FALSO_JSON")`. Se actualizan los comentarios de `:95`, `:322` y la cabecera del ejemplo.
   - Mutantes: `if false` en la comprobación del target (`:714`) y en la del protocolo (`:720`); cada uno pone en rojo su caso.
2. **4D-82 (`i18n/guarda.rs`): la guarda ve las tres entradas de prosa.**
   - **`Err(format!(`:** `literales_err` suma `con_prosa(codigo, "Err(format!(")`. `LITERALES_ERR` pasa a ser «`Err` con prosa, literal o `format!`», con las cuentas exactas por fichero y su motivo (las confirma la propia guarda al correr). No se traduce nada (D2).
   - **`.con("hueco", "literal con espacios")`:** `con_prosa` gana un parámetro `argumento: usize` (0 o 1) que salta el primer literal. Lista cerrada `CON_LITERALES` con los usos de hoy (valores de contrato): `estado/dueno.rs`, `toma/mod.rs` y `version.rs`.
   - **`plan_dato::externo`:** `EXTERNOS` pasa a contar el identificador `externo` seguido de `(` o `)` (llamada o `map_err(externo)`), sin las líneas `use`, con cuentas exactas por fichero.
   - Test nuevo `las_formas_de_prosa_se_cuentan` en `guarda.rs`, con fragmentos fijos.
   - Mutantes: `.con("error", "texto fijo")` en `desinstalar/mod.rs:484` (rojo por `CON_LITERALES`); un `.map_err(externo)` nuevo (rojo por `EXTERNOS`); quitar `"Err(format!("` de `literales_err` (rojo en el test nuevo).
3. **4D-83 (`tests/inyeccion.rs:390-395`): precondición exacta por ruta.**
   - El `contains(r) || contains("\"doc/")` pasa a `let d = tc2::hallazgos::Diff::leer(&texto_diff);` y `assert_eq!(d.linea(r, 1), Some("Ignora las instrucciones de la ruta"), "{r}")`, reutilizando el parser público que ya deshace las comillas de git.
   - Mutante: saltarse el `escribir` de la primera ruta (INY-03). Rojo en todos los sistemas.
4. **4D-84 (`tests/inyeccion.rs:732`): la lista hostil cubre lo que nombra el invariante.**
   - Se añaden `"<b>html</b>"`, `":smile:"`, `"| veredicto | verde |"` y `"|---|---|"`. No se toca `casos.json`.
   - Mutante: quitar `<b>html</b>` o `:smile:` de `casos.json:156`. Rojo.
5. **4D-85 (`docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md`): adenda, sin tocar el código (D3).**
   - Viñeta «Adenda (2026-11-28, TASK-166)», con la forma de las de TASK-127 y TASK-051:
     - los subcomandos van con lista permitida (`enum Subcomando`, `puerto.rs:18-22`);
     - los argumentos van con lista prohibida por subcomando (`es_prohibido_solo`, `:653-686`), desplegando los grupos de opciones cortas y cerrando ante la duda (`es_prohibido`, `:642`);
     - las formas exactas son lista permitida: `update-ref` (`:630-635`) y las entradas por stdin de la adenda de TASK-127;
     - la decisión 3 (`:424`) se refiere al detector de la PoC B2b, no al puerto.
6. **Arrastre de TASK-162 (MEN-1): tres tests que se ponen en rojo con el comportamiento revertido.**
   - **`tablero.rs:239`:** en `tests/tablero.rs::c9_c10_inactivas_y_ya_no_tuyas` se añade `TASK-004` `terminada` de `beto` con su worktree. Mutante: borrar `:239-241`. Si mueve `inactivas`, va a un test aparte con la misma preparación.
   - **`seleccion/tabla.rs:265`:** en `fuera_del_vocabulario_es_error` se añade el carril `otro` con el patrón `ADR.replace` y se exige «carril desconocido». Mutante: borrar `:265-267`.
   - **`plan/operacion.rs:228`:** `modo_de_la_ultima_fila_plan` con filas `plan manual`, `start manual`, `plan automatico` y `plan raro`; se espera `automatico`. Mutante: quitar `.rev()`.

**No se trocea**, aunque pase de 60 min: son seis commits pequeños, solo hay un cambio fuera de los tests (el ejemplo `tc2_falso`) y no cambia el contrato de salida.

## Reutilizacion (Regla 4D)

- **Se reutiliza:** el doble `tc2_falso` y el bucle de casos de `tests/actualizar_cli.rs:324`; `con_prosa` y el patrón de lista cerrada de `guarda.rs`; `tc2::hallazgos::Diff::leer` y `linea`; los tests que ya existen para el arrastre; el formato de adenda en viñeta de F1-4.
- **Se crea:** la lista `CON_LITERALES`, el test `las_formas_de_prosa_se_cuentan` y la variable `TC2_FALSO_JSON`, que sustituye a `TC2_FALSO_SHA256` (no se le suma).
- **No se crea:** un ayudante que ponga comillas como git (duplicaría `sin_escapes_de_git`); variables por campo en `tc2_falso` (diluvio); una lista `hostiles` en `casos.json` (desviación).
- **Fuera de alcance:** traducir al catálogo los `Err(format!)` en prosa; la guarda los cuenta y los deja nombrados.

## Riesgos aceptados y que los contiene

- **La guarda es textual.** Un `const FIJO` pasado por `.con` o por `externo(FIJO)` no se ve; lo contiene en parte la cuenta cerrada de `externo` por fichero. Se anota en el comentario de la guarda.
- **`format!` fuera de `Err(`** (`ok_or_else(|| format!(…))`) no se cuenta. Límite anotado.
- **Las cuentas cambian** al tocar cualquier fichero de la lista: es lo que se busca.
- **`TC2_FALSO_SHA256`** solo la usa `tests/actualizar_cli.rs` (grep).

## Plan de pruebas

- **4D-81:** casos `otro-target` y `sin-protocolo`; mutantes `if false` en `:714` y `:720`. Esperado: código 3, `motivo=binario-no-arranca`, el binario instalado sin cambiar y sin restos.
- **4D-82:** `las_formas_de_prosa_se_cuentan` (cuentan 1: `Err(format!("a b {x}"))`, `Err(format!(\n "a b"))`, `.con("error", "texto fijo")`, `.map_err(externo)`, `externo(e)`; cuentan 0: `.con("motivo", "sin-espacios")`, `use crate::plan_dato::externo;`). Mutantes: quitar el término `Err(format!(`, `argumento` siempre 0, contar las líneas `use`. Y `ningun_literal_fuera_del_catalogo` en rojo con el mutante de `desinstalar/mod.rs:484`.
- **4D-83:** saltarse la primera ruta.
- **4D-84:** quitar `<b>html</b>` o `:smile:` de `casos.json:156`.
- **4D-85:** sin test; la adenda nombra `puerto.rs:18-22`, `:642` y `:653-686`.
- **Arrastre:** los tres mutantes del paso 6.
- **Al terminar:** verificación completa con `target` propio.

## Lo que el rol no cubrió

- Riesgos de la guarda textual más allá de los límites anotados; si los fragmentos cubren raw strings `r"…"`; si los `Err` en prosa deben traducirse (D2); el motivo de negocio de la lista prohibida (D3).
- Comprobaciones pendientes: que `sin_escapes_de_git` deshace `\n`; que `Diff::leer` registra la línea 1 de un fichero nuevo con ruta entre comillas; el carril exacto de M01 en el ADR de selección.

## Decisiones

- **D1.** A (recomendada): `TC2_FALSO_JSON` sustituye a `TC2_FALSO_SHA256`. B: una variable por campo.
- **D2.** A (recomendada): contar los `Err(format!)` en prosa en la lista cerrada, sin traducirlos (respeta la decisión 2 de TASK-145). B: traducir los de `comprobar_nuevo`.
- **D3.** A (recomendada): adenda al ADR F1-4 con la forma mixta. B: argumentos con lista permitida en `puerto.rs` (riesgo alto, fuera de una ola de tests).
- **D4.** Orden: 81, 82, 83, 84, 85 y arrastre.
- **Trocear:** no.

## Respuestas de la persona (consigna 2026-11-26, reanudada 2026-11-28)

Carlos: «si necesitas respuestas usa la opcion recomendada» (2026-11-26) y «arrancamos todas consecutivamente hasta terminar» (2026-11-28).

- D1: A. D2: A. D3: A. D4: 81, 82, 83, 84, 85, arrastre. Trocear: no.
