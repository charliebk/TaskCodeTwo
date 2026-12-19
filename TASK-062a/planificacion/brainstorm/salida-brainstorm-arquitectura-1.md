## Enfoque
Una sola fuente para la referencia: el catálogo i18n, que ya guarda el uso de cada orden (`USO_*`, 36 entradas, `crates/tc2/src/i18n/catalogo/*.rs`). Se le añade una descripción de una línea por orden. Una función pura de `tc2` genera con eso tanto `docs/referencia.md` (versionado y con prueba de deriva) como la ayuda en el terminal (`tc2 ayuda [orden]`, `--help`, `-h`).
La guía de una página (`docs/guia.md`) se escribe a mano: recorre el ciclo de la primera tarea y enlaza a la referencia generada. No va dentro del binario.

## Piezas y límites
- Catálogo i18n — se extiende: junto a cada `USO_X` va un `QUE_X` (qué hace la orden, en es y en), en el mismo módulo de su zona. `catalogo::usos()` (`i18n/catalogo/mod.rs:21`) ya filtra por prefijo, y la misma convención da `ques()`. No se crea un registro paralelo: así nombre, uso y descripción no pueden ir por caminos distintos.
- `tc2::referencia` — se crea nueva. Hoy lo único parecido es `uso_global` (`lib.rs:255`), que une los usos en una línea para stderr. La función nueva da el markdown (o el texto para el terminal) a partir de `usos()` + `ques()`, y `uso_global` pasa a ser un cliente más de ella para no tener dos formas de recorrer los usos. Firma propuesta: `pub fn markdown(idioma: Idioma) -> String` y `pub fn de_orden(nombre: &str, idioma: Idioma) -> Option<String>`.
- `docs/referencia.md` — se crea, generado y versionado (en español). Precedente: el fixture que se compara byte a byte en `xtask/src/main.rs` (`el_informe_es_el_fixture_de_tc2`). La comprobación vive en `tc2`, no en `xtask`, porque `xtask` no depende de `tc2` a propósito (comentario en `xtask/src/main.rs:340`).
- Orden `ayuda` — se crea, como un brazo más del `match` de `ejecutar_en` (`lib.rs:147`). `--help` y `-h` entran en el `match` temprano donde ya está `--version` (`lib.rs:133`). Hoy `tc2 --help` cae en `ORDEN_DESCONOCIDA` con código 2, y es lo primero que teclea una persona nueva. Sigue el precedente de `estimar` y `lote --informe`: línea de contrato y, después, el texto; con `--json`, la lista `{orden, uso, que}`.
- `docs/guia.md` — se crea a mano, una página: instalar, `tc2 init`, `new`, `plan`, `approve`, `start`, `review`, `finish`. Se enlaza desde `README.md`, que hoy solo apunta al plan. No se incrusta con `include_str!`: `ficheros_del_arbol` (`xtask/src/main.rs:510`) deja fuera de la copia reproducible todo `docs/` salvo `docs/adr/`, y meterla obligaría a tocar esa frontera.
- Despacho de órdenes (`lib.rs`) — no se toca más allá del brazo nuevo de `ayuda`. Sin reescribirlo como tabla (ver alternativa descartada).

## Orden de construcción
1. Añadir `QUE_*` al catálogo para cada `USO_*` existente, con la invariante de pareja junto a `usos_con_prefijo_y_sin_huecos` (`i18n/mod.rs:320`).
2. Crear `tc2::referencia` (función pura) y pasar `uso_global` a usarla.
3. Generar y versionar `docs/referencia.md`, con la prueba de deriva y una forma documentada de regenerarlo.
4. Añadir la orden `ayuda [orden]` y los alias `--help`/`-h` en `ejecutar_en`.
5. Escribir `docs/guia.md` y enlazarla desde `README.md` (y desde la skill del plugin si dominio lo pide).

## Alternativa descartada
- Registro central de órdenes (`nombre`, uso, descripción, función) que sustituya el `match` de `lib.rs`. Daría la referencia «gratis», pero hay que recablear unas 40 órdenes con entornos distintos (`de_una_tarea`, `con_plataforma`, `orden_tablero`…): es diluvio y desviación respecto a F8-5. El catálogo ya es la fuente de los usos.
- Generar la referencia desde `xtask` o con un script que lea el código fuente. `xtask` no depende de `tc2` por decisión expresa, y analizar los `.rs` como texto duplicaría el conocimiento del catálogo.

## Desacuerdos previstos
- Con riesgos — sobre si añadir una orden pública `ayuda` (más superficie de contrato). Mi posición: sí. El primer contacto es `tc2 --help`, que hoy falla con código 2, y la ayuda sale de la misma fuente que el documento, así que no añade un comportamiento nuevo que mantener.
- Con dominio — sobre dónde vive la guía (plugin o skill frente a `docs/`). Mi posición: `docs/guia.md` como fuente única; el plugin enlaza a ella, sin copia.
- Con testing — sobre el criterio «15 min». Esta estructura solo garantiza que la referencia no deriva del código; los 15 minutos son una prueba con una persona (F9-9a la repite en máquinas limpias) y no los fija la forma.

## Suposiciones no verificadas
- Que el nombre de la orden se saca sin ambigüedad del primer token del cuerpo de cada `USO_*` (p. ej. «status [--json] \| status --seguir»). Habría que revisar los 36 `USO_*`, sobre todo los de `ciclo.rs` (5), `actualizar.rs` (3) y `tablero.rs` (3).
- Que todas las órdenes del `match` de `lib.rs` tienen su `USO_*`. Vi `USO_ESPEJO` en `tablero.rs`, pero no comprobé, por ejemplo, `guardar`, `actualizar-rama`, `compatible` o `confianza` una a una.
- Que la referencia basta en español mientras la ayuda del terminal sigue el idioma del entorno. Lo decide dominio.
- Que F8-5 no cita ningún RF concreto: no encontré ninguno en `REQUISITOS-FUNCIONALES.md`, y la fila del plan (`PLAN-TASKCODE-2.md:418`) solo dice «F3-*, F7-*».
- Que ningún ADR de `docs/adr/` regula la documentación ni la ayuda: busqué «ayuda», «guía» y «referencia» sin resultados relevantes. Hay que mirar si la decisión 4 de F1-4 (salida humana de como mucho 5 líneas) choca con el texto de `ayuda`: `estimar` y `lote --informe` ya imprimen texto tras la línea de contrato.
