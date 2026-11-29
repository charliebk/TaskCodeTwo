# Plan — TASK-168: Regla 4D: Menores de codigo

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 180 min

Senales: 10 MENOR sin trocear (consigna), unos 11 ficheros del crate `tc2` (`lib.rs`, `main.rs`, `hallazgos/mod.rs`, `hallazgos/orden.rs`, `esquemas/hallazgos.schema.json`, `alta.rs`, `importar/mod.rs`, `recursos.rs`, `solape.rs`, `inventario.rs`, `tests/hallazgos.rs`) y una linea de adenda en el ADR F1-4 (D2). Casi todo mecanico; el unico cambio de comportamiento visible es 4D-103. Sin modulos ni dependencias nuevas; no sube protocolo ni esquema. Lineas de hoy (se movieron desde la auditoria):

- **4D-95** (`hallazgos/mod.rs:11`, `:17-18`, `orden.rs:27`), solo documentacion: «version 2» pasa a enlace a [`VERSION`]; «eso es de F6-6» → «no la ejecuta nadie (F1-8 decision 3, revisada el 2026-11-22)»; en `orden.rs:27`, `veredicto=<rojo|verde|incompleta|tope>`.
- **4D-96** (`validar_con`, `mod.rs:946-956`, frente a `hallazgos.schema.json:37-48`): el esquema se ajusta al codigo (D3a): se quita `"required": ["hallazgos"]` de la variante objeto de `$defs/respuesta`. El comportamiento del codigo es deliberado (MEN-4 de TASK-052, test `mod.rs:2454-2458`). `version` sigue en 3.
- **4D-97** (`hallazgos/orden.rs:249-269`): tabla `const SUBORDENES: [(&str, fn(&[String]) -> Result<Informe, Informe>); 7]` y un unico brazo `[s, resto @ ..]` que la busca; `instrucciones`, `[]` y `suborden-desconocida` no cambian.
- **4D-98** (`alta::leidas`, `alta.rs:536`): se borra el envoltorio; `alta.rs:419` e `importar/mod.rs:123` llaman a `crate::estado::tareas`; la parte util del comentario va a la llamada de `alta.rs:419` y el de `de_formato2` deja de nombrar `leidas`.
- **4D-99** (`recursos.rs:13-14`, `:40`), solo documentacion: hoy solo lo llama `doctor --recursos`; `Init` y `Start` son los momentos de F1-14 punto 8 aun sin conectar (adenda F4-6 de F1-15). `Momento::Init` no se borra (A5-05: la firma la impone F1-14, no es Diluvio).
- **4D-100** (tests de `inventario.rs`): los cuatro `format!("{} {}", i.id, i.motivo)` de `:1095`, `:1132`, `:1148` y `:1258` usan el ayudante `incidencias` (`:1303`); el de `:1456` lleva `ruta` y se queda.
- **4D-101** (`solape.rs:405`): se borra `fn sanear` y se usa `use crate::tablero::sanear;` (cinco llamadas).
- **4D-102** (`lib.rs`): los siete `match std::env::current_dir()` (`orden_git`, `orden_identidad`, `de_una_tarea`, `orden_revisoras`, `orden_seleccion`, `orden_estimar`, `orden_new`) usan `tablero::carpeta_actual(nombre)`, como ya `orden_tablero` y `orden_doctor` (informe, `Resultado::Error` y `CARPETA_ACTUAL` identicos, `tablero.rs:802-806`). Alcance en D4.
- **4D-103** (`ejecutar_en`), con D1a: tras los brazos exactos (`estado --stdin`, `--version`) y `[]`, `let Some((orden, resto)) = args.split_first()` y `let (json, resto) = con_json(resto);` una sola vez, y `match orden.as_str()` con un brazo por orden. `guardar`, `actualizar-rama` y `new` entran por el mismo camino (desaparecen los dos `match` en linea de `:130-145`). El comentario de `con_json` deja escrito el contrato.
- **4D-104** (`main.rs:34`, `:75`): `ExitCode::from(Resultado::Uso.codigo())` y `ExitCode::from(Resultado::Error.codigo())`; igual en `lib.rs:276` y `:287` (`codigo: 2` es uso, regla de `contrato.rs:8-10`). Los `codigo: 0` de la linea de estado y salidas de texto plano no son un `Resultado`.

Orden, un commit por criterio: 95 y 99; 98, 100 y 101; 96 y 97; 102, 103 y 104 (102 antes que 103 para que el diff de `ejecutar_en` se lea solo).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- Se usan: `tablero::carpeta_actual` (`tablero.rs:802`, ya en `lib.rs:670`, `:691`, `init/mod.rs:433`, `desinstalar/mod.rs:488`); `tablero::sanear` (`tablero.rs:276`); `estado::tareas`; `Resultado::codigo` (`contrato.rs:59`); `con_json` (`lib.rs:344`); el ayudante de tests `incidencias` (`inventario.rs:1303`); `VERSION` de `hallazgos`; `validar_esquema` (`tests/hallazgos.rs:776`).
- Nuevo: solo la tabla `SUBORDENES`, local de `hallazgos/orden.rs` (no hay otra tabla de subordenes: busquedas de `SUBORDENES` y `[(&str, fn(` vacias).
- Duplicaciones que quedan con nombre: el bloque `current_dir` → `CARPETA_ACTUAL` fuera de `lib.rs` en `importar/mod.rs:261`, `roadmap/mod.rs:265`, `confianza/mod.rs:323`, `siguiente.rs:43`, `verificacion/ejecutar.rs:68` (D4; `roadmap` → `tablero` cerraria un ciclo, `tablero.rs:435`). `hallazgos/orden.rs:450` tiene otro `carpeta_actual()` con otro mensaje (`NO_SE_LEE`): otro comportamiento. `plataforma/errores.rs:38` tiene otro `sanear` con firma y reglas distintas.

## Lo que el rol no cubrio

- 4D-103: no se ha revisado que valores de texto libre (titulo y `--criterio` de `new`, mensaje y rutas de `guardar`, `--motivo`) podrian ser literalmente `--json`, ni si el plugin o scripts de la 0.16 llaman a `guardar`/`new` con `--json` detras.
- 4D-96: no validado con dominio que aceptar `{"cierres": [...]}` sin `hallazgos` (y `{}`) sea lo querido; se toma MEN-4 de TASK-052 como decision ya tomada.
- 4D-99: no comprobado si alguien espera que `init` o `start` paren por recursos; solo se corrige la documentacion.
- 4D-102 y 4D-104: no disenado como provocar un fallo de `current_dir` ni un argumento no UTF-8 en Windows y Unix.
- Plan de pruebas sin rol de testing que lo contraste.

## Riesgos aceptados y que los contiene

- 4D-103 cambia `guardar`, `new` y `actualizar-rama` con `--json` no primero (hoy uso o ruta invalida en texto; pasaran a JSON): D1 explicita, test nuevo y los tests actuales con `--json` delante (`tests/alta.rs:147`, `:462`, `tests/git_binario.rs:56`, `lib.rs:1213`).
- Un valor literal `--json` deja de poder pasarse en esas tres ordenes (ya pasa en las otras 25): lo dicen `con_json` y la adenda de D2; una ruta asi se pasa como `./--json`.
- Protocolo (F1-14 punto 5): aceptar `--json` en mas posiciones es aditivo y todos los `USO_*` ponen `[--json]` tras la orden; no sube `PROTOCOLO`.
- Al reordenar `ejecutar_en` puede perderse un brazo exacto o el codigo 2 de «falta la orden»/«orden desconocida»: `version_corta_y_larga`, los de uso y el test 3 de 4D-103.
- Relajar `$defs/respuesta` abre el esquema a `{}`: el codigo ya lo acepta y el esquema solo lo usan los tests (A2-08).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- 4D-95: `cabecera_nombra_todos_los_dictamenes` (`hallazgos/orden.rs`): lee `veredicto=<...>` de `include_str!("orden.rs")` y exige el `texto()` de cada `Dictamen` (si no hay lista de variantes, enumera los cuatro). Mutante: quitar `|tope`.
- 4D-96: en `tests/hallazgos.rs`, `{"cierres":[cierre valido]}` cumple `$defs/respuesta` con `validar_esquema` y `validar_con` la acepta (un cierre, cero rechazos). Mutante: volver a poner `required`.
- 4D-97: `cada_suborden_despacha_a_la_suya`: cada una de las 7 subordenes sin argumentos da su motivo de uso, nunca `suborden-desconocida`. Mutante: quitar una entrada o cruzar dos.
- 4D-98: 0 tests (se borra un reenvio; compilador y tests de `alta`/`importar`); grep `fn leidas` vacio.
- 4D-99: 0 tests (documentacion); grep de la cabecera.
- 4D-100: 0 tests nuevos (refactor de tests); mutante de control: cambiar el `format!` de `incidencias` hace caer los cuatro asertos.
- 4D-101: 0 tests (reenvio borrado; cubren los tests de avisos de solape); grep `fn sanear` en `solape.rs` vacio.
- 4D-102: 0 tests; `grep -c "current_dir()" crates/tc2/src/lib.rs` = 0.
- 4D-103: 3 tests en `lib.rs` (tres contratos): (1) `["guardar","mensaje","--json"]`, `["new","--json"]` y `["new","x","y","--json"]` salen en JSON (mutante: el `match` de solo-primero); (2) `["version","x","--json"]` da `uso` en JSON (mutante: `con_json` solo primera posicion); (3) `[]` y `["nada"]` siguen con `Resultado::Uso.codigo()` y su mensaje (mutante: perder el brazo `[]`).
- 4D-104: 1 test en `tests/cli.rs`: argumento no UTF-8 sale con `Resultado::Uso.codigo()` (`OsStrExt` en Unix, UTF-16 invalido en Windows). Mutante: `ExitCode::from(1)`. `:75` (stdout cerrado) lo mira la revision.

## Lo que necesita decision de una persona

- D1 (4D-103, contrato de `--json`): A) en cualquier posicion para las 28 ordenes, extraido una vez (recomendada; F1-4 D5a no fija posicion y `con_json` lo documenta asi desde TASK-027); B) excepcion de solo-primero con nombre para `guardar`, `actualizar-rama`, `new`; C) solo-primero para todas (descartada: rompe 25 ordenes).
- D2: A) adenda de una linea en F1-4 decision 4: «`--json` se acepta en cualquier posicion y un valor literal `--json` no se puede pasar» (recomendada); B) solo el comentario de `con_json`.
- D3 (4D-96): A) el esquema se ajusta al codigo (recomendada); B) el codigo rechaza el objeto sin `hallazgos` (deshace MEN-4 de TASK-052).
- D4 (4D-102): A) solo los siete sitios de `lib.rs`; los cinco de fuera quedan documentados en el Resultado (recomendada); B) mover `carpeta_actual` a un modulo neutro y sustituir los 14 sitios.
- Trocear (10 criterios): no.

## Respuestas de la persona (consigna 2026-11-26, reanudada 2026-11-28)

Carlos: «si necesitas respuestas usa la opcion recomendada» (2026-11-26), «arrancamos todas consecutivamente hasta terminar» (2026-11-28) y «terminando todas las tareas de ajuste 4d, terminamos todas las de H0» (2026-11-28).

- D1: A. D2: A. D3: A. D4: A. Trocear: no.
