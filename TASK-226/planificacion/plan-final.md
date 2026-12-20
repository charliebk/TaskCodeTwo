# Plan — TASK-226: F9-3 parte a: registro de pasos, FORMATO_ACTUAL y planificacion de la cadena 2.x (troceo de TASK-065)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian. Plan de referencia: el plan-final de la TASK-065, sección «Parte a», verificado contra `develop` dfa8b4df; las líneas citadas son las de hoy.)

## Enfoque propuesto

Duracion estimada: 60 min

La parte a no escribe nada: añade la versión de datos actual como constante, un registro puro de pasos `N → N+1` y un cuarto camino en la planificación de `tc2 actualizar --simular` para proyectos 2.x anteriores al actual. Orden de construcción (arquitectura):

1. **`config::FORMATO_ACTUAL: u8 = 2`** (`config/mod.rs`, junto a `RUTA`, l. 39; `u8` como `Config::formato`, l. 49) y **`config::formato_de(texto) -> Result<u8, Invalida>`**, extraída de `leer` (primera línea, YAML, raíz mapa y clave `formato`, l. 492-516 y 536); `leer` pasa a llamarla. La clasificación del número va en una función pura `clasificar(n, actual)` que `leer` usa con `FORMATO_ACTUAL`:
   - `n == actual` → sigue la validación de hoy;
   - `n > actual` → `Motivo::FormatoNuevo` (como hoy);
   - `2 <= n < actual` → **`Motivo::FormatoAnterior`** (`formato-anterior`, arreglo `tc2 actualizar --simular`) — propuesta de riesgos, ver desacuerdos;
   - resto → `Motivo::Formato` (0.16), como hoy.
   Los cinco consumidores de los motivos de formato se revisan para que un formato anterior cuente como proyecto de `tc2`: `migrar.rs:858`, `progreso/mod.rs:222`, `init/inventario.rs:93`, `desinstalar/proyecto.rs:268` y `doctor/entorno.rs:99`. Con la constante en 2 el brazo nuevo no sale nunca en producción.
2. **`migrar/cadena.rs`** (nuevo, sin E/S, no importa nada de `aplicar`): `Paso { desde, hasta, config: fn(&str) -> Result<String, Mensaje> }`, `Cadena<'a> { pasos: &'a [Paso], actual: u8 }`, `cadena::REAL` con la tabla vacía y `actual = FORMATO_ACTUAL`. `Cadena::ruta(desde)` encadena `hasta == siguiente.desde` hasta `actual`; una falta, un duplicado o un `hasta != desde + 1` es `Hueco`. `Cadena::convertir(desde, texto)` compone los pasos en memoria y exige que el resultado tenga `formato_de == actual`; con `actual == FORMATO_ACTUAL`, además `config::leer` completo. El paso sintético 2→3 (la «2.1 de prueba») vive aquí bajo `#[cfg(test)]`.
3. **Planificación**: `planificar_sobre` (`migrar.rs:836`) recibe `&Cadena`; `planificar` (l. 817) pasa `&cadena::REAL`. Antes del `match` de la l. 853, con `formato_de = n`: `n < actual` → plan de cadena; `n == actual` → lo de hoy (`config::leer` y `ya_migrado`, o el rechazo de la l. 858); `n > actual` → `formato-nuevo`; `Err(Formato)` → ruta 0.16 intacta. El plan de cadena lleva una acción `clase=paso-formato decision=aplicar desde=k hasta=k+1` por paso y una final `clase=config-formato decision=escribir formato=<actual> hash=<sha256 del texto resultante>` (dentro del hash del plan, como el `hash=` por tarea de la ruta 0.16), más las precondiciones `arbol-sucio` y `head-desacoplado` de `precondiciones_del_arbol` (l. 895). Un hueco sale `rechazada motivo=salto-no-soportado desde=n falta=k`; un paso que falla, `rechazada motivo=paso-fallido desde=k` (riesgos), en ambos casos sin acciones.
4. **`Plan`** (l. 137) gana `formato: u8` (en el que queda el proyecto) y `cadena: Option<PlanCadena { desde, hasta, config }>`, fuera del hash como `config_2` (l. 159), para que la parte b aplique sin releer.
5. **Salida**: en `simulado` (l. 1131) y `orden_plan` (l. 1255) el literal `"2"` de `formato=` (l. 1136 y 1267) pasa a `plan.formato`; el plan de cadena sale `ok simulado=si desde=2 hasta=3 pasos=1 precondiciones=0 plan=<hash>`. Con `--plan`, un plan de cadena sale `rechazada motivo=cadena-sin-aplicar` antes de `aplicar::validar` y sin escribir (la aplicación es la TASK-227).
6. **`orden`** (l. 1047) queda como envoltorio de `orden_con(…, &cadena::REAL)`: las pruebas y la parte b inyectan la cadena sintética.

## Reutilizacion (Regla 4D)

Se reutiliza:
- `config::leer` (`config/mod.rs:491`): su lectura de `formato` se extrae a `formato_de` y la usan `leer` y la cadena; no hay un segundo lector del número. `config::Invalida`/`Motivo` (l. 375-398) para los rechazos; `Motivo::nombre` da el `motivo=` como hoy.
- `config/claves.rs:395`: `entero(2, 2)` → `entero(2, FORMATO_ACTUAL)` (firma `entero(min, max)`, l. 207).
- `migrar::Accion` y `Plan` (`migrar.rs:86`, `137`), `Plan::hash` (l. 173, sin cambios), `precondiciones_del_arbol` (l. 895), `simulado`/`con_acciones` (l. 1131, 1162), `plan_distinto` (l. 1290): el plan de cadena es un plan más de la misma orden, con la misma línea `accion` y el mismo hash.
- `distribucion::sha256::hex` para el `hash=` de la config resultante, como `historia.rs:263`.
- `crate::git::prueba` (`carpeta`, `aislar`, `sh`, `git/prueba.rs:37-67`) y el patrón de repos reales en pruebas del crate (`historia_en_un_repo_real`, `historia.rs:617`).
- `i18n/catalogo/actualizar.rs` y `i18n/catalogo/config.rs` para los textos nuevos.

Se crea nuevo, con motivo:
- `migrar/cadena.rs`: `formato2.rs` y `historia.rs` son el salto único 0.16→2.0 con `git subtree`; no son pasos encadenables ni puros.
- `config::FORMATO_ACTUAL` y `Motivo::FormatoAnterior`: no hay hoy ni una constante (el `2` está repetido en `config/mod.rs:352, 488, 518` y `claves.rs:395`) ni un motivo que distinga un 2.x anterior de un 0.16.

Literales que NO pasan a la constante (verificado con `rg formato`): el formato del `tarea.md` (`tarea/modelo.rs:836, 935`), que es otro número; `alta.rs:828` (prueba de claves de la tarea); `ciclo/mod.rs:1033, 1044` (pruebas con config de formato 2, que siguen valiendo). `texto_minimo()` (`config/mod.rs:487-489`) devuelve `&'static str`: conserva el literal y una prueba fija `leer(texto_minimo())?.formato == FORMATO_ACTUAL`.

## Desacuerdos entre roles, y como se resuelven

1. **Cómo distingue `config::leer` un 2.x anterior.** Arquitectura propone que la cadena lea el número con `formato_de` y dejar los brazos de `leer` como están, sustituyendo solo `2` por la constante. Riesgos señala (su riesgo 1) que entonces, con `FORMATO_ACTUAL = 3`, un proyecto en `formato: 2` cae en `Motivo::Formato` y `migrar.rs:858`, `progreso/mod.rs:222`, `init/inventario.rs:93` y `doctor/entorno.rs:99` lo tratarían como 0.16. **Gana riesgos**: el coste es un brazo y un motivo, y el fallo sería invisible hasta el día de la 2.1. Se prueba con `clasificar(n, actual)` inyectando `actual = 3`.
2. **Qué pasa con `--plan` sobre un plan de cadena en esta parte.** Arquitectura propone `rechazada motivo=cadena-sin-aplicar` en `orden_plan`. Riesgos acepta el rechazo pero avisa (su riesgo 6) de que `preparar_aplicacion` (l. 1195) lee el marcador de la 0.16 y puede lanzar su vuelta atrás **antes** de planificar. **Se resuelve así**: en esta parte el camino de cadena es inalcanzable en producción (tabla real vacía) y el rechazo basta; el reorden de `preparar_aplicacion` para planes de cadena es de la TASK-227, donde queda escrito como requisito.
3. **Validación de la config resultante con la cadena sintética.** Arquitectura acepta que con `actual != FORMATO_ACTUAL` solo se compruebe el `formato`, porque el esquema del binario no admite 3. Riesgos exige `config::leer` completo con `n == FORMATO_ACTUAL` para no perder `config-invalida` (su riesgo 4). No se contradicen: se aplican las dos reglas; la diferencia entre la cadena real y la sintética queda como riesgo aceptado.

Los roles coinciden en que la parte a no escribe y en que el hash debe salir de pasos puros; no es una coincidencia sospechosa: es la frontera que ya fijó el troceo.

## Riesgos aceptados y que los contiene

- **El camino de cadena no se ejerce en producción** (tabla real vacía): lo contienen las pruebas del crate con la cadena inyectada y la prueba de que `REAL.ruta(2)` es válida y `REAL.actual == FORMATO_ACTUAL`, que falla si alguien sube la constante sin añadir el paso.
- **Con la cadena sintética la config final solo se valida por su `formato`**: el paso sintético solo cambia ese número; con la cadena real se valida entera.
- **El formato del `tarea.md` queda fuera** (`tarea/modelo.rs:836` sigue exigiendo 2): la cadena de F9-3 transforma la config; una 2.x que cambie el `tarea.md` tendrá que ampliar `Paso`. Escrito para que no se dé por cubierto.
- **Contrato de salida nuevo** (`paso-formato`, `config-formato`, `salto-no-soportado`, `paso-fallido`, `cadena-sin-aplicar`, `formato-anterior`): con la constante en 2 ninguno sale; se documentan en `docs/referencia.md` en la TASK-227, cuando la orden aplica.
- **Marcador de la 0.16 antes de planificar con `--plan`**: heredado a la TASK-227.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- **C1 — formato N planifica todos los pasos en orden hasta `FORMATO_ACTUAL`; un hueco es error.**
  1. `cadena::ruta_encadena_en_orden` (unitaria): tabla 2→3, 3→4 con `actual = 4`; desde 2 da los dos pasos en orden y `convertir` deja `formato: 4`.
  2. `cadena::hueco_y_paso_mal_formado_son_error`: tabla 2→3, 4→5 → `Hueco { falta: 3 }`; un paso 2→4 y dos pasos con el mismo `desde` → error.
  3. `cadena::tabla_real_cubre_formato_actual`: `REAL.actual == FORMATO_ACTUAL` y `REAL.ruta(2)` es `Ok`.
- **C2 — `--simular` informa sin escribir y da el mismo hash dos veces.**
  1. `migrar::simular_cadena_sin_escribir` (del crate, repo real con `crate::git::prueba`, config `formato: 2`, cadena sintética 2→3 por `orden_con`): dos `--simular` con la misma salida, línea `ok simulado=si desde=2 hasta=3 pasos=1 precondiciones=0`, y sin cambios en ficheros, `git status --porcelain`, índice ni refs; `--plan <hash>` sale `cadena-sin-aplicar` y tampoco escribe.
  2. `migrar::paso_fallido_no_da_plan`: un paso sintético que devuelve error sale `rechazada motivo=paso-fallido` sin acciones de escritura.
- **C3 — en la versión actual dice «nada que hacer» y no escribe.**
  1. Regresión `tests/actualizar_proyecto.rs::ya_migrado_uso_y_cli` (l. 219): misma línea `sin-cambios simulado=si formato=2 plan=…`.
  2. `migrar::cadena_al_dia_sin_cambios` (del crate): con la cadena sintética y config `formato: 3`, `sin-cambios simulado=si formato=3`, sin escribir.
- **C4 — formato mayor rechazado sin tocar nada; 0.16 sigue la ruta 0.16→2.0.**
  1. `config::clasificar_formatos` (unitaria): con `actual = 3`, `1` → `Formato`, `2` → `FormatoAnterior`, `3` → válido, `4` → `FormatoNuevo`; con `FORMATO_ACTUAL`, `texto_minimo()` vale.
  2. Regresión `tests/actualizar_proyecto.rs::ya_migrado_uso_y_cli` (`formato: 3` → `formato-nuevo`, `config-invalida`, `yaml`) y `simular_lista_el_plan_sin_tocar_nada` (l. 112, plan 0.16 sin cambios), más `plan_ya_migrado_no_mira_el_hash` (`migrar.rs:1522`, hash del plan vacío intacto).

Regresión general: las pruebas de `config` (`config/mod.rs:723` en adelante) y de `progreso` (`progreso/mod.rs:480-494`) en verde con la constante.

## Lo que necesita decision de una persona

Nada abierto: las decisiones están tomadas abajo y el resto se resolvió con la opción más segura (Carlos pidió seguir en automático con lo recomendado). El checkpoint humano sigue siendo `tc2 approve`.

## Troceo

No se trocea más: es ya la parte a de la TASK-065 y cabe en 60 min.

## Decisiones de la persona

- Carlos (2026-12-19): trocear la TASK-065 en dos partes, lo recomendado; la 2.1 de prueba es sintética bajo cfg(test) y un fallo a mitad de cadena es todo o nada.
- Resuelto con la opción más segura (automático, lo recomendado): se añade `Motivo::FormatoAnterior` ya en esta parte, aunque con `FORMATO_ACTUAL = 2` no salga, para que subir la constante no convierta los proyectos 2.x en «0.16».
- Resuelto con la opción más segura: en esta parte un plan de cadena con `--plan` se rechaza (`cadena-sin-aplicar`) sin escribir; aplicar es solo de la TASK-227.
