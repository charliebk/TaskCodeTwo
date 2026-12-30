# Plan final: TASK-292 (N2 del ADR F11-2, parte c). `--confirmar so` en `confiar`, `init` y `actualizar --plan`

Ronda 1. Arquitectura, riesgos y unificacion en una sola pasada.

## Base verificada (develop e9cd9ad9, con TASK-265 parte a y TASK-291)

- `presencia::Verbo` (`presencia.rs:104-167`) ya trae `Confiar`, `Init` y `Actualizar`, y `de_repo()`. `Desafio::texto()` ya escribe `objeto=<id> version=<v>` en los verbos de repo. `cada_verbo_firma_su_nombre` ya compara sus nombres con `confianza::NOMBRE`, `init::NOMBRE` y `actualizar_cli::NOMBRE`.
- Piezas disponibles: `presencia::previo_confirmado(c, (op, verbo, ids), sin_persona, leer, traer, vistas)` (cerrojo, leer, traer, leer, compara, desafio, `quien_confirmado`); `ciclo::previo_de_tarea` (`ciclo/mod.rs:505`), su envoltorio de tarea; `presencia::sacar_confirmar` y `uso`; `con_confirmacion(e: &toma::Entorno, f)` (`lib.rs:873`), que solo usa `e.dir`, `e.git` y `e.ahora`.
- Hoy:
  - `confiar` (`lib.rs:435-444`, `confianza/mod.rs:342-380`): `--confirmar so` da `uso motivo=argumentos`. Exige persona por terminal. La huella sale de `Calculo::nuevo(.., cache=false)`. `confiar_clave` es pub y la usa el arnes de tests.
  - `init` (`lib.rs:301`, `init/mod.rs:68`): `--confirmar` es opcion desconocida. No exige persona. El inventario es de solo lectura pero consulta el remoto en vivo (`ls-remote`). `init --simular` no imprime hash.
  - `actualizar --plan <h>` (`lib.rs:293-298`, `migrar.rs:1227`): no exige persona. `preparar_aplicacion` (cerrojo del clon), `planificar_orden`, `orden_plan`; `aplicar::validar` da `plan-distinto`, `precondicion` o `hueco-bloqueante`; despues `con_remoto` y la comprobacion del plan reanudable.
- Personas: `identidad::personas_de_base` lee `.taskcode/personas.yml` de `origin/develop` sin red; sin fichero, `motivo=sin-personas`. `resolver` no admite la lista ausente (solo `tc2 identidad`, `admite_sin_lista`). El camino confirmado ya falla cerrado sin lista, pero tras el gesto.
- Textos a corregir: `CONFIRMAR_INVALIDO` (habla de `{op} TASK-NNN --confirmar so`), `CONFIAR_SIN_PERSONA` y `QUE_CONFIAR` (solo terminal), `USO_CONFIAR`, `USO_INIT`, `MIGRACION_USO_ACTUALIZAR`; la referencia se genera de `QUE_*` y `USO_*`.

## Enfoque

### 1. Nucleo comun de repo (`presencia.rs` e `identidad.rs`)

1. Nueva `pub fn previo_de_repo(c, (op, verbo, objeto), sin_persona, (g, dir), version: &str) -> Paso<Previo>`, hermana de `ciclo::previo_de_tarea`: `debug_assert!(verbo.de_repo())`; D7 antes del cerrojo y del gesto con `identidad::exigir_lista`; despues `previo_confirmado(c, (op, verbo, &[objeto]), sin_persona, &|_| Ok(vec![Ok(version.to_owned())]), &|| Ok(()), &[])`, quitando el id del `Rechazo`. Sin `fetch` (D5). La version llega ya calculada y comprobada por la orden (D2); lo que aporta es lo comun: cerrojo, desafio con `objeto=`, `quien_confirmado` y `Previo` vivo hasta el final.
2. Nueva `pub(crate) fn identidad::exigir_lista(op, sin_persona, g, dir) -> Paso<()>`: `personas_de_base` en `Err` con `motivo=sin-personas` da `sin_persona(op, mensaje, Some(i))` (`rechazada motivo=identidad rol=persona`); otro `Err` se propaga renombrado a `op`. Solo evita gastar un gesto; la puerta de verdad sigue siendo `resolver` tras el gesto.
3. Nueva `pub fn presencia::exigir_misma(op, objeto, confirmada, actual, mensaje) -> Paso<()>` para la comprobacion tras el gesto de `confiar`: `rechazada motivo=version-cambiada`.
4. `presencia::uso(op, motivo)`: verbo de repo con `confirmar-invalido` usa `CONFIRMAR_INVALIDO_REPO`; nuevo motivo `confirmar-solo-plan` con `CONFIRMAR_SOLO_PLAN`. Los textos de tarea no cambian.
5. `lib.rs`: `con_confirmacion` se parte en `con_confirmacion_en((dir, git, ahora), f)`; `con_confirmacion(e, f)` le delega sin cambio de comportamiento.

### 2. `confiar <clave> --confirmar so`

- Despacho (`lib.rs:435`) con `sacar_confirmar`: `Err` da `uso`; `false` deja el camino de hoy; `true` hace `tablero::carpeta_actual`, `Git::nuevo`, `con_confirmacion_en` y `confianza::orden_confirmada(&resto, &dir, c)`. Se mantiene `aviso_globs`.
- `confianza/mod.rs`:
  - Se extrae `clave_de(args) -> Result<&str, Informe>` de `orden_con`; la usan los dos caminos.
  - Nueva `pub fn confiar_confirmado(dir, almacen, clave, c) -> Informe`. Antes del gesto: `abrir`, config, `orden_configurada` (`sin-orden`), `Calculo::nuevo(.., cache=false)`; si `insuficiente`, `cierre-vacio` o `sin-ejecutable` sin gesto; si no, `huella`. Despues `previo_de_repo(c, (NOMBRE, Verbo::Confiar, clave), &t::CONFIAR_SIN_PERSONA, (g, dir), &huella)`. Tras el gesto, `confiar_clave_con(dir, almacen, clave, Some(&huella))`.
  - `confiar` gana `confirmada: Option<&str>`: entre `Calculo::nuevo` y `guardar`, `exigir_misma` con `CONFIANZA_CAMBIADA`; si no coincide, no se guarda.
  - `confiar_clave` mantiene su firma y delega con `None`.
- `orden_confirmada(args, dir, c)` llama a `clave_de`, `almacen_del_proceso` y `confiar_confirmado`.

### 3. `init --plan <hash> --confirmar so`

- `init --simular` anade `plan=<hash>` al final de su linea final (y al JSON) con resultado `ok` o `sin-cambios`. El hash es el del inventario recien calculado, antes de `rechazar` o aplicar, con `init::hash_del_plan(&[Accion])`: sha256 de las lineas `json()` unidas por `\n`, misma formula que `migrar::Plan::hash`.
- Despacho (`lib.rs:301`): `sacar_confirmar`; con `true`, `con_confirmacion_en` sobre la carpeta actual y `init::orden_confirmada(&resto, &dir, &g, c)`. Sin `--confirmar so` nada cambia (`--plan` sigue siendo `uso motivo=argumentos`).
- `init/mod.rs`:
  - `leer_plan_confirmado(args)` acepta exactamente `--plan <64 hex>` (`migrar::es_hash`); cualquier otra cosa da `init uso motivo=confirmar-solo-plan`.
  - `init()` se parte en `inventario::plan` y `ejecutar(op, c, acciones, conexion) -> Hecho`; `init()` sigue siendo la suma, sin cambio.
  - Nueva `pub fn init_confirmado(esperado, c, conf) -> Hecho`. Antes del gesto: (1) inventario y `hash_del_plan`; si no coincide, `init rechazada motivo=plan-distinto plan=<h> esperado=<e>` (`INIT_PLAN_DISTINTO`); (2) alguna accion `Rechaza`: `ejecutar` tal cual; (3) ninguna `Crea`: `ejecutar` (`sin-cambios`); (4) `previo_de_repo(conf, (NOMBRE, Verbo::Init, "repo"), &txt::INIT_SIN_PERSONA, (c.git, c.dir), &hash)`. Tras el gesto: inventario otra vez; si el hash difiere, `plan-distinto` sin escribir; si no, `ejecutar(Opciones::default(), ..)`. El `Previo` vive hasta el final.

### 4. `actualizar --plan <hash> --confirmar so`

- Despacho (`lib.rs:293`): solo en la rama `es_de_proyecto` se aplica `sacar_confirmar`; con `--cli`, `--confirmar` sigue cayendo en el `uso` de `actualizar_cli`. Con `true`: `con_confirmacion_en` y `migrar::orden_confirmada(&resto, &g, &dir, json, idioma, c)`.
- `migrar.rs`:
  - `orden_confirmada` aplica `leer_opciones` y exige `Modo::Plan(h)` sin `--desde`; si no, `actualizar uso motivo=confirmar-solo-plan`.
  - Se extrae de `planificar_orden` `plan_de(g, dir, &o, aplicacion, cadena) -> Result<Plan>`; `planificar_orden` llama a `preparar_aplicacion` y a `plan_de`, sin cambio.
  - Se extrae de `orden_plan` `comprobar(g, a, plan, esperado) -> Result<(), Informe>` (`aplicar::validar`, `con_remoto` si no es de cadena, y `m.plan != esperado` al reanudar).
- Flujo confirmado: (1) `preparar_aplicacion`, cerrojo del clon hasta el final; (2) `plan_de`; (3) `ya_migrado`: la salida de `orden_plan` (`sin-cambios`, sin gesto); (4) `comprobar` antes del gesto, con `aplicar::causas` delante como hoy; (5) `previo_de_repo(c, (NOMBRE, Verbo::Actualizar, "repo"), &txt::ACTUALIZAR_SIN_PERSONA, (g, &a.principal), &h)`; (6) tras el gesto, `plan_de` otra vez sin volver a tomar el cerrojo (R3) y `orden_plan(g, &a, &plan2, &h, ..)`, que vuelve a validar y ejecuta. Sin `fetch`.

### 5. Textos (es/en, `crates/tc2/src/i18n/catalogo/`)

- `presencia.rs`: `CONFIRMAR_INVALIDO_REPO`, `CONFIRMAR_SOLO_PLAN`.
- `verificacion.rs`: `USO_CONFIAR` a `confiar [--json] <clave> [--confirmar so]`; `QUE_CONFIAR` y `CONFIAR_SIN_PERSONA`: "por terminal o con `--confirmar so`; sin `personas.yml` en la base no se confirma"; nuevo `CONFIANZA_CAMBIADA`.
- `init.rs`: `USO_INIT` con `| init --plan <hash> --confirmar so`; `QUE_INIT` cuenta `plan=` y el camino confirmado; nuevos `INIT_PLAN_DISTINTO` e `INIT_SIN_PERSONA` (cita D7).
- `actualizar.rs`: `MIGRACION_USO_ACTUALIZAR` con `--plan <hash> [--confirmar so]`; `QUE_ACTUALIZAR`; nuevo `ACTUALIZAR_SIN_PERSONA` (cita D7).
- Regenerar `docs/referencia.md` y `docs/referencia.en.md` y actualizar `el_uso_de_confiar_nombra_las_claves`.

### 6. Documentacion

Adenda TASK-292 en F11-2 (6-10 lineas): las tres ordenes, sus versiones y su `objeto=`; `init --simular` con `plan=` y `init --plan <hash> --confirmar so` (corregir las menciones `tc2 init [--simular] --confirmar so` de la Pieza 9 y de los recorridos (a) y (b)); sin `fetch`; D7 por defecto y su consecuencia en los recorridos (a), (b) y (c) (R1).

Orden de trabajo: nucleo; `confiar`; `init`; `actualizar`; despacho; textos y referencia; tests; ADR.

## Decisiones

- **D1. Version y objeto firmados por orden.** `confiar`: objeto la clave, version la huella completa del cierre (64 hex, sin cache). `init`: objeto `repo`, version `hash_del_plan`. `actualizar`: objeto `repo`, version `Plan::hash`.
- **D2. La vista explicita es el hash que pinto `--simular`**, pasado con `--plan <hash>`; si no coincide, `plan-distinto` antes del gesto. En `confiar` la vista es el arbol al lanzar y la protege D4. Descartada la vista implicita en `init` (el inventario ya lee el remoto en vivo).
- **D3. Antes del gesto, todo lo previsible**: `uso`, `sin-orden`, `cierre-vacio`/`sin-ejecutable`, `plan-distinto`, `precondicion`, `sin-remoto`, `Rechaza`, la lista de D7 y el cerrojo; `sin-cambios` sin gesto. Tras el gesto solo `identidad` y la segunda comprobacion.
- **D4. Segunda comprobacion antes de escribir, en las tres**: `confiar` recalcula la huella antes de `guardar` (`version-cambiada`); `init` rehace el inventario (`plan-distinto`); `actualizar` replanifica y `orden_plan` revalida.
- **D5. Sin `fetch` en ninguna** (D8 de la 265, extendido a `init`: un `fetch` daria `plan-distinto` falso respecto a `--simular`).
- **D6. El camino de terminal no cambia.** `confiar` sigue exigiendo persona; `init` y `actualizar` siguen sin exigirla; `init --plan` sin `--confirmar so` sigue siendo `uso`. El panel lo conecta N14.
- **D7 (por defecto; Carlos no ha respondido).** `init` y `actualizar` confirmados no admiten la cuenta verificada sin `personas.yml`: fallan cerrado (igual que `confiar`). Se comprueba antes del gesto con `exigir_lista`, sin token, y tras el gesto en `resolver`. Consecuencia: repo nuevo y proyecto 0.16 siguen por terminal (R1).
- **D8. Un solo objeto por orden**, sin lote ni `--vistas`. `actualizar` confirmado no admite `--desde`, `--deshacer`, `--informe` ni `--simular`; `init` confirmado no admite `--aplicar-puertas` ni `--simular`.
- **D9. Mensajes por motivo**: `plan-distinto` en `init`/`actualizar`, `version-cambiada` en `confiar`; cada orden con su `*_SIN_PERSONA`.
- **D10. Textos en el catalogo es/en y referencia regenerada.**
- **D11. Firmas publicas estables**: `confiar_clave` e `init()` conservan su firma.
- **D12. No se trocea** (ver Troceo).

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel |
|---|---|---|
| `Verbo` (`Confiar`, `Init`, `Actualizar`, `de_repo`), `Desafio::texto` con `objeto=` | `presencia.rs` | tal cual |
| `previo_confirmado`, `Previo`, `quien_confirmado`, `tomar_confirmacion` | `presencia.rs` | nucleo via `previo_de_repo` |
| `ciclo::previo_de_tarea` | `ciclo/mod.rs:505` | modelo de `previo_de_repo` |
| `sacar_confirmar`, `uso` | `presencia.rs` | despacho como `lib.rs:340-375` |
| `con_confirmacion` | `lib.rs:873` | se parte en `con_confirmacion_en`, sin copiarla |
| `identidad::personas_de_base`, `sin_persona` | `identidad.rs` | D7 antes del gesto |
| `confianza::Calculo::nuevo`, `insuficiente`, `confiar`, `confiar_clave` | `confianza/mod.rs` | version y comprobacion antes de `guardar` |
| `init::inventario::plan`, cuerpo de `init()` | `init/mod.rs` | se parte en plan + `ejecutar` |
| `migrar::Plan::hash`, `es_hash`, `plan_distinto`, `aplicar::validar`, `aplicar::causas`, `preparar_aplicacion`, `orden_plan` | `migrar.rs`, `migrar/aplicar.rs` | version y comprobaciones; `es_hash` a `pub(crate)` |
| `distribucion::sha256::hex` | `Plan::hash` | se extrae `plan_dato::hash_de_lineas` y `Plan::hash` delega (mismo valor) |
| Dobles (`Fijo` con `durante`, `Registro`, `Tokens`, `resolver`, `no_conceden`, `concedida`, `FirmaDesechable`) | `tests/comun/presencia.rs` | tests nuevos |
| `firmado_aislado`, `motivo_del_canario`, `huella_repo`, `instantanea`, `hash_simulado`, `legado_cambiado_tras_simular_es_plan_distinto` | `tests/aprobar.rs`, `tests/init.rs`, `tests/actualizar_proyecto.rs` | fixtures y patrones |

Nuevo: `previo_de_repo` (evita una tercera copia de cerrojo, desafio y quien), `exigir_lista`, `exigir_misma`, `con_confirmacion_en`, `clave_de`, `confiar_confirmado`, `confiar_clave_con`, `hash_del_plan`, `ejecutar`, `init_confirmado`, `leer_plan_confirmado`, `plan_de`, `comprobar`; ocho textos nuevos y cinco actualizados.

## Zonas

- `crates/tc2/src/presencia.rs`, `crates/tc2/src/identidad.rs`, `crates/tc2/src/lib.rs`
- `crates/tc2/src/confianza/mod.rs`, `crates/tc2/src/init/mod.rs`, `crates/tc2/src/migrar.rs` (y `migrar/aplicar.rs` solo si hace falta visibilidad), `crates/tc2/src/plan_dato.rs`
- `crates/tc2/src/i18n/catalogo/{presencia,verificacion,init,actualizar}.rs`
- `docs/referencia.md`, `docs/referencia.en.md`, `docs/adr/F11-2-panel-puesto-de-trabajo.md`
- Tests: `crates/tc2/tests/{verificar,init,actualizar_proyecto,aprobar,presencia}.rs` y unitarios de `presencia`, `confianza`, `init` y `migrar`

## Plan de pruebas

Biblioteca con los dobles de `tests/comun/presencia.rs`, salvo los marcados "binario". Las fixtures que llegan al gesto publican `.taskcode/personas.yml` en `origin/develop` (D7).

### Criterio 1: cada orden rechaza sin firma valida sin escribir (3 tests + 1 de D7 + 1 binario)

- `tests/verificar.rs::t292_confiar_sin_firma_no_guarda`, `tests/init.rs::t292_init_sin_firma_no_escribe`, `tests/actualizar_proyecto.rs::t292_actualizar_sin_firma_no_escribe`: con cada caso de `no_conceden()`, linea exacta `<orden> rechazada motivo=<m>`, almacen/huella/instantanea intactos, un solo `confirmar <verbo> <objeto> <version>`, ni `token` ni `resolver`; con `Tokens` de agente, `rechazada motivo=identidad rol=persona` sin escribir.
- D7: `t292_init_y_actualizar_sin_personas_no_piden_el_gesto`: `rechazada motivo=identidad rol=persona` con 0 `confirmar` y 0 `token`.
- Binario: `tests/aprobar.rs::t292_confirmar_so_por_el_binario_en_las_de_repo` con `firmado_aislado` y `motivo_del_canario()`: las tres acaban en `rechazada motivo=<canario>` con codigo 3 y huella intacta; `--confirmar=so` da `confirmar-invalido` con texto de repo; `init --simular --confirmar so` y `actualizar --simular --confirmar so` dan `confirmar-solo-plan`; `actualizar --cli --confirmar so` sigue dando su `uso`.
- Mutantes: el despacho ignora `--confirmar so`; `confiar_confirmado` usa la persona del entorno; sin `exigir_lista`; `orden_confirmada` llama a `init()`.

### Criterio 2: el desafio nombra verbo y objeto (1 dorado + 2)

- Unitario dorado `presencia::tests::el_texto_de_los_verbos_de_repo`: `tc2-confirmacion\nverbo=init\nobjeto=repo version=<h>\nnonce=<n>\n`, y lo mismo para `confiar` (`objeto=verificacion.comando`) y `actualizar`.
- En los tests concedidos, el registro lleva `confirmar confiar verificacion.comando <huella completa>`, `confirmar init repo <hash>`, `confirmar actualizar repo <hash>`. `t292_confiar_confirmado_firma_y_guarda` con `FirmaDesechable`: `confiar ok`, almacen escrito y `estado` da `confiado`.
- Ampliar `tests/presencia.rs::una_firma_de_un_verbo_no_vale_para_otro` con `Init` frente a `Actualizar`.
- Mutantes: `Verbo::Init` por `Verbo::Actualizar`; objeto `repo` en `confiar`; huella corta; `de_repo()` a `false`.

### Criterio 3: un cambio entre la vista y el gesto da `version-cambiada` o `plan-distinto` antes del gesto (2 + 3 con `durante` + 2 unitarios)

- `tests/actualizar_proyecto.rs::t292_plan_cambiado_tras_simular_no_pide_el_gesto`: hash viejo da `plan-distinto` con causas, 0 `confirmar`, instantanea intacta; control positivo con el hash nuevo llega al gesto.
- `tests/init.rs::t292_init_plan_cambiado_tras_simular_no_pide_el_gesto`: `init rechazada motivo=plan-distinto plan=.. esperado=..`, 0 `confirmar`.
- Con `Fijo.durante`: `t292_init_cambiado_durante_el_gesto_no_escribe`, `t292_actualizar_cambiado_durante_el_gesto_no_escribe` (`plan-distinto` sin escribir) y `t292_confiar_cierre_cambiado_durante_el_gesto_no_guarda` (`version-cambiada`, almacen sin la entrada).
- Unitarios: `init::tests::simular_lleva_el_hash_del_plan` (estable entre dos `--simular`); dorado de `Plan::hash` tras `hash_de_lineas`. `sin-cambios` sin gesto con `init` ya hecho.
- Mutantes: quitar la comprobacion previa; comparar el hash consigo mismo; no replanificar tras el gesto; quitar `exigir_misma`; llamar dos veces a `preparar_aplicacion`.

### Regresiones y verificacion

Siguen verdes `el_uso_de_confiar_nombra_las_claves` (texto nuevo), `el_agente_no_confia_y_no_se_toca_el_almacen`, `la_persona_confia`, todo `tests/init.rs`, `plan_distinto_y_plan_valido_sin_escribir`, `t1_*`, `t265_*`, `t291_*`, `cada_verbo_firma_su_nombre`, `el_texto_de_approve_y_finish_no_cambia`, `referencia_publicada_es_la_generada`. `tc2 verificar --perfil rapida`, clippy y fmt; mutantes del implementador y del revisor.

## Riesgos

| # | Riesgo | Contencion |
|---|---|---|
| R1 (alta) | Con D7 por defecto, los recorridos (a) proyecto nuevo, (b) repo sin tc2 y (c) migracion 0.16 no pueden usar `init`/`actualizar` confirmados. | Por terminal sigue igual (D6); se anota en la adenda; el cambio estaria en un solo sitio si Carlos decide otra cosa. |
| R2 (alta) | El camino confirmado no impide el de terminal. | Fuera de N2 (D6); se anota en la adenda. |
| R3 | Replanificar `actualizar` llamando otra vez a `preparar_aplicacion` daria `cerrojo`. | `plan_de` sin cerrojo; test concedido de punta a punta. |
| R4 | `plan-distinto` falso en `init` por algo volatil. | Sin `fetch`; test de dos `--simular` seguidos. |
| R5 | `plan=` en `init --simular` rompe consumidores. | Clave al final, solo en `ok`/`sin-cambios`; el test usa `starts_with`. |
| R6 | Gesto gastado en rechazos previsibles. | D3. |
| R7 | TOCTOU entre la segunda comprobacion y la escritura. | Ventana minima; nada que el agente no pueda hacer ya por terminal. Residual aceptado. |
| R8 | Coste de calcular dos veces. | Aceptado: ordenes raras. |
| R9 | Textos desfasados o referencia sin regenerar. | Textos de repo propios; `referencia_publicada_es_la_generada`. |
| R10 | Cambio de valor de `Plan::hash`. | Misma formula; test dorado. |

Vuelta atras: revertir los commits. Sin formatos nuevos; el texto firmado de los verbos de tarea no cambia.

Duracion estimada: 145 min

(Implementacion ~70, verificacion completa ~50, revision y cierre ~25. Historico 99-153.)

## Troceo

Pasa de 60 min por la verificacion y el cierre, fijos por entrega.

### Parte a: nucleo de repo y `confiar`

`previo_de_repo`, `exigir_lista`, `exigir_misma`, `uso` de repo, `con_confirmacion_en`, `confiar --confirmar so` con textos, tests y referencia (~95 min).

### Parte b: `init` y `actualizar`

`hash_del_plan` y `plan=`, `init_confirmado`, `plan_de` y `comprobar`, `actualizar` confirmado, textos, tests y adenda (~120 min).

**Recomendacion: no trocear.** Partir costaria ~70 min mas (otra verificacion y otro cierre), dejaria `USO_*`, `QUE_*` y la referencia a medias y la adenda en dos veces. Decision de la cadena autonoma: lo recomendado, sin trocear.
