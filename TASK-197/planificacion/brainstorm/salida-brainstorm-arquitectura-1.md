## Enfoque propuesto, con rutas y nombres concretos

- El «valor por defecto» como **regla implicita del cierre**, no como glob literal en `Config`. Cada token de la orden sin forma de ruta (`chequeo`; `-m` no casa) se resuelve contra los **scripts versionados de la raiz cuyo nombre sin extension coincide** (`chequeo` → `chequeo.py`, `chequeo.sh`, `chequeo`). Los que casan entran en el cierre siempre, tambien cuando hay `confianza_incluye`.
- `python -m chequeo tools/otro.bat` da el cierre `{tools/otro.bat, chequeo.py}`: si `chequeo.py` cambia, `confianza=cambiado`. Sale de `cierre::calcular` (`crates/tc2/src/confianza/cierre.rs:297-388`), que hoy solo siembra `pendientes` con `candidatos(orden, "")` (tokens con `.` o `/`, linea 226) y `por_nombre`.
- Criterio 2: un PR que solo toca `src/**` no casa con ningun token de la orden; se sigue verificando sin volver a confiar.
- Se descartan las dos opciones de la tarea:
  - «Todo el arbol» contradice F1-11 (`Regla::GlobAcotado`/`todo_el_arbol` en `crates/tc2/src/config/validar.rs:304-315`, F1-11 linea 572, F1-8 decision 5 linea 457) y rompe el criterio 2.
  - «Directorios de la orden» da `tools/**` para `tools/otro.bat` y no cubre `chequeo.py`; si la orden nombra un fichero de la raiz equivale a todo el arbol.

## Que se extiende y que se crea

- **Se extiende** `cierre::Indice` (`cierre.rs:52-126`) con un campo privado `modulos: HashMap<clave, Vec<ruta>>` (scripts de la raiz por nombre sin extension, con `clave_busqueda`), construido en `de_ls_files` en la misma pasada que `raros`. O(n) al abrir, O(1) por token.
- **Se crea** `Indice::por_modulo(&self, orden: &str) -> Vec<String>`, hermano de `por_nombre`. Tokeniza con el mismo `split(|c| !es_de_token(c))` de `candidatos` (lineas 242-244), sacado a una funcion comun (regla 4D).
- **Se extiende** `calcular`: `pendientes.extend(indice.por_modulo(orden))` junto a `por_nombre` (linea 316). **Solo sobre la orden**, no sobre el texto de los scripts.
- **No cambia** `nombra_ejecutable` (linea 135) ni `insuficiente` (`mod.rs:256`): un casamiento por modulo suma al cierre pero no basta para confiar. El contrato de TASK-190 y SEG-10 (`sh chequeo` / `.\chequeo` → `sin-ejecutable`) siguen intactos.
- **No cambian** `Config::confianza_incluye` (`Vec::new()` por defecto, `config/mod.rs:394`), `crates/tc2/esquemas/config.schema.json`, `huella()` ni `VERSION_ALMACEN`. Las confianzas cuyo cierre crezca pasan a `cambiado` por la huella.
- **Se extiende** la documentacion:
  - `docs/ci/verificacion-reutilizable.md`: «Como se forma el cierre» (568-585) y el primer limite (589-595), que hoy pone este ejemplo como aceptado.
  - `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`: adenda TASK-190 (961-966) y la vineta «Limite» de la decision 5 (452-457).
  - Comentarios de `cierre.rs:1-16` y `:128-134`.
- **Se crea** un caso SEG-12 en `crates/tc2/tests/fixtures/inyeccion/casos.json` (la ruta real; `fixtures/inyeccion/casos.json` en la raiz no existe).

## Limites que cruza

- Dentro de `confianza`, `mod.rs` no se toca; `cierre` sigue siendo la unica pieza que sabe que entra.
- Sin contrato publico nuevo: misma linea de contrato de `confiar`/`verificar` (`ficheros=` crece), sin clave de configuracion nueva, mismo formato de almacen.
- Cambia la semantica de F1-8 decision 5 («solo sigue tokens con forma de ruta»): se amplia con un nombre desnudo resuelto a un script de la raiz; se escribe en la adenda.
- Escala: como mucho un fichero por token de la orden; el presupuesto de 1 s (D1a) no se mueve.

## La decision de diseno que mas me preocupa

- **Alcance de la resolucion por nombre desnudo: solo ficheros de la raiz, no carpetas ni paquetes.** Ampliar a carpetas (`chequeo/**`, `xtask/**`) cubre `python -m paquete` y `cargo xtask`, pero palabras habituales (`test`, `src`, `build`, `docs`) meterian carpetas de codigo bajo prueba en la huella y romperian el criterio 2. Posicion: ficheros de la raiz y residuo documentado (`python -m pkg.sub`, `chequeo/__main__.py`).
- Alternativa descartada: endurecer `nombra_ejecutable` con una lista de interpretes o formas `-m` (analisis de la orden, que F1-8 descarta: `verificacion-reutilizable.md:595`).

Suposiciones no verificadas:
- Que la orden se ejecuta con la raiz como carpeta actual (mirar `current_dir` en `crates/tc2/src/verificacion/ejecutar.rs`).
- Que la verificacion de PR del criterio 2 es la local (`ejecutar.rs:195-232`).
