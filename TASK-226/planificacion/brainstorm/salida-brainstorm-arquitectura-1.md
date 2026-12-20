# Brainstorm de arquitectura — TASK-226 (ronda 1)

Parte a de la TASK-065 (F9-3): registro de pasos, `config::FORMATO_ACTUAL` y planificación de la cadena 2.x con `--simular`, sin escribir. Parto del plan-final de la TASK-065 (sección «Parte a») y lo he contrastado con `develop` (dfa8b4df); donde las líneas del plan original se han desplazado, cito las de hoy.

## Enfoque propuesto, con rutas y nombres concretos

El número de versión de los datos ya existe: la clave `formato` de `.taskcode/config.yml` (`config::RUTA`, `config/mod.rs:39`), leída en `config::leer` (`config/mod.rs:491-538`), que acepta solo `2` (l. 518), da `FormatoNuevo` si es mayor (l. 519-525) y `Formato` (proyecto 0.16) en otro caso (l. 527-537). La planificación de `actualizar` decide en `migrar::planificar_sobre` (`migrar.rs:836`): con `config::leer` en `Ok` el plan sale vacío con `ya_migrado` (l. 853-857); con otro motivo que no sea `Formato`, rechazo (l. 858-867); con `Formato`, la ruta 0.16→2.0 (l. 870 en adelante).

La parte a mete un cuarto camino en ese mismo punto, sin tocar los otros tres:

1. **`config::FORMATO_ACTUAL: u8 = 2`** en `config/mod.rs`, junto a `RUTA` (l. 39). `u8` porque `Config::formato` es `u8` (l. 49).
2. **`config::formato_de(texto) -> Result<u8, Invalida>`**: se extrae de `leer` la parte que ya hace (primera línea `---`, YAML, raíz mapa, clave `formato` entera; l. 492-516 y 536) y `leer` pasa a llamarla. No se duplica: `leer` y la cadena usan la misma lectura del número.
3. **`migrar/cadena.rs`** (nuevo), sin E/S y sin importar nada de `aplicar`:
   - `Paso { desde: u8, hasta: u8, config: fn(&str) -> Result<String, Mensaje> }`.
   - `Cadena<'a> { pasos: &'a [Paso], actual: u8 }` y `cadena::REAL: Cadena<'static> = Cadena { pasos: &[], actual: config::FORMATO_ACTUAL }`. La tabla real queda vacía hasta que exista una 2.1 real.
   - `Cadena::ruta(desde) -> Result<Vec<&Paso>, Hueco>`: los pasos `desde→desde+1→…→actual` en orden; si falta uno, `Hueco { falta: n }`. Un paso con `hasta != desde + 1` también es `Hueco` (la tabla se valida al pedir la ruta, no se confía en el orden en que se escribió).
   - `Cadena::convertir(desde, texto) -> Result<String, Fallo>`: compone los pasos en memoria y comprueba que el resultado tiene `formato_de == actual`.
4. **`planificar_sobre` recibe `&Cadena`**; `planificar` (pública, `migrar.rs:817`) pasa `&cadena::REAL`. Antes del `match` de la l. 853, si `formato_de` da `n`:
   - `n < cadena.actual` → plan de cadena (nuevo `fn plan_cadena`);
   - `n == cadena.actual` → el comportamiento de hoy (con `actual == FORMATO_ACTUAL`, `config::leer` completo y, si vale, `ya_migrado`; si no, el rechazo de la l. 858);
   - `n > cadena.actual` → `rechazada motivo=formato-nuevo` (el mismo `Invalida` que da `leer`);
   - `Err(Formato)` → la ruta 0.16 de hoy, intacta (C7).
5. **Acciones del plan de cadena** (en `Plan::acciones`, dentro del hash): una por paso, `accion ruta=.taskcode/config.yml clase=paso-formato dueno=… decision=aplicar desde=2 hasta=3`, y una final `clase=config-formato decision=escribir formato=3 hash=<sha256 del texto resultante>`, la misma idea que el `hash=` de cada tarea en la ruta 0.16 (`formato2.rs`, `historia.rs:263`). Las precondiciones del árbol se reutilizan de `precondiciones_del_arbol` (`migrar.rs:895`), solo `arbol-sucio` y `head-desacoplado` (los `sueltos_en_tareas` son de la 0.16).
6. **`Plan`** gana `formato: u8` (el formato en el que queda el proyecto, para la línea final) y `cadena: Option<PlanCadena { desde, hasta, config: String }>`, fuera del hash como `config_2` (l. 159): lo que aplicará la parte b sin volver a leerlo.
7. **Salida** (`simulado`, `migrar.rs:1131`): el literal `.con("formato", "2")` de la l. 1136 pasa a `plan.formato`; el plan de cadena sale `ok simulado=si desde=2 hasta=3 pasos=1 precondiciones=0 plan=<hash>`. En `orden_plan` (`migrar.rs:1255`) el literal de la l. 1267 igual, y un plan de cadena con `--plan` sale `rechazada motivo=cadena-sin-aplicar` sin escribir: la aplicación es la parte b.
8. **`orden`** (`migrar.rs:1047`) se queda como envoltorio de `orden_con(…, &cadena::REAL)`, para que las pruebas y la parte b inyecten una cadena sintética bajo `cfg(test)`.

Orden de construcción: (1) `FORMATO_ACTUAL` y `formato_de` con las pruebas de `config` en verde; (2) `cadena.rs` puro con sus pruebas; (3) el despacho en `planificar_sobre` y la salida; (4) `orden_con`.

## Qué se extiende y qué se crea

Se extiende:
- `config/mod.rs`: `FORMATO_ACTUAL`, `formato_de` extraída de `leer`; los literales `2` de `suelo()` (l. 352) y del `match` (l. 517-518) pasan a la constante. `texto_minimo()` (l. 487-489) devuelve `&'static str` y no puede construirse con la constante: se deja el literal y una prueba fija `leer(texto_minimo())?.formato == FORMATO_ACTUAL`.
- `config/claves.rs:395-396`: `entero(2, 2)` → `entero(2, FORMATO_ACTUAL)` (la firma es `entero(min: u64, max: u64)`, l. 207).
- `migrar.rs`: `Plan` (l. 137), `planificar`/`planificar_sobre` (l. 817, 836), `simulado` (l. 1131), `orden_plan` (l. 1255), `orden` (l. 1047).
- `i18n/catalogo/actualizar.rs`: texto del diagnóstico de `salto-no-soportado` y de `cadena-sin-aplicar`.

Se crea:
- `migrar/cadena.rs`. `formato2.rs` y `historia.rs` son el salto único 0.16→2.0 con su historia de `git subtree`; no son pasos parametrizables, así que no sirven de registro.

No se tocan (verificado con `rg formato`): los `formato` de `tarea/modelo.rs` (l. 836, 935) son el formato del `tarea.md`, otro número con su propio lector; `alta.rs:828` es una prueba que lista claves del frontmatter de la tarea; `ciclo/mod.rs:1033,1044` son pruebas que escriben una config de formato 2 y siguen valiendo con `FORMATO_ACTUAL = 2`; `doctor/entorno.rs:99` compara el nombre de motivo `"formato"`, no el número.

## Límites que cruza

- **Contrato de salida de `actualizar`** (`docs/referencia.md`): clases nuevas `paso-formato` y `config-formato`, claves `desde`/`hasta`/`pasos` en la línea final y los motivos `salto-no-soportado` y `cadena-sin-aplicar`. La línea `sin-cambios simulado=si formato=2 plan=…` no cambia con la tabla real (la fija `tests/actualizar_proyecto.rs:227`).
- **API interna de `config`**: `formato_de` es nueva y pública en el crate; `leer` conserva firma y resultados.
- **Esquema de la config**: el rango de `formato` en `claves::tabla()` pasa a depender de la constante; con 2 no cambia nada.
- No cruza: rama de estado, marcador (`migrar/marcador.rs`), formato del `tarea.md`, rutas de escritura. La parte a no escribe.

Precedente interno más cercano: el `hash=` por tarea del plan 0.16→2.0 (TASK-064a) y la separación `planificar` puro / `aplicar` que escribe (F9-1/F9-2). Se sigue igual: el plan lleva el hash de lo que se escribirá y la parte b aplica solo ese plan.

## La decisión de diseño que más me preocupa

**Cómo se prueba la cadena si la tabla real está vacía y `FORMATO_ACTUAL` es 2.** Con la tabla vacía, en producción el camino `n < actual` es inalcanzable; las pruebas de `tests/` lanzan el binario, que se compila sin `cfg(test)`, así que no ven ningún paso sintético. Por eso propongo inyectar la `Cadena` (`orden_con`, `planificar_sobre(…, &Cadena)`) y que el paso de prueba 2→3 viva en `cadena.rs` bajo `#[cfg(test)]`, probado dentro del crate con repos reales (`crate::git::prueba`, precedente `historia_en_un_repo_real`, `historia.rs:617`). La alternativa (`FORMATO_ACTUAL = 3` bajo `cfg(test)`) haría que todas las pruebas unitarias corrieran con otro esquema de config que el del binario. Lo que queda abierto es que el camino de producción y el de prueba difieren en un punto: con `actual != FORMATO_ACTUAL` la config resultante solo se comprueba por su `formato` y no con `config::leer` completo, porque el esquema del binario no admite 3.
