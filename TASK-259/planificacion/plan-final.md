# Plan final: TASK-259. Trailers Origen y Lote en los commits del lote de approve

Ronda 1. Arquitectura, riesgos y unificador en una sola pasada del mismo agente (las skills brainstorm-* no estan instaladas): la coincidencia cuenta menos que si fueran independientes; los desacuerdos de abajo son reales.

## Enfoque

Hoy `aprobar_lote_confirmado` (`plan/mod.rs:476-545`) hace un commit firmado por tarea via `paso_aprobar_version` -> `Aprobar` -> `transaccion` -> `construir_commit_sellado`; el mensaje (`estado/transaccion.rs:301-309`) es `estado: approve` + `Operacion: <anotacion>`, y `construir_commit_sellado` (`git/estado.rs:715-731`) anade `Plan-Blob: <blob>` antes de `commit-tree -S`. Nada dice de que lote viene ni quien lo lanzo.

1. Escritura (criterio 1): cada commit de `aprobar_lote_confirmado` (N >= 1) lleva tras `Plan-Blob`, dentro del mensaje firmado, `Origen: panel|cli` y `Lote: <nonce del desafio, 32 hex> <k>/<N>`. El id del lote es el `nonce` del `Desafio` (`presencia.rs:90-119`), el que firmo la persona con el gesto.
2. Lectura (criterio 2): lector en `git/estado.rs` de commits con `Lote:` de las ultimas 72 h; funcion pura que agrupa por lote; `tc2 board` avisa por stderr y anade `lotes-recientes=`; `tc2 doctor` da el hallazgo `estado lotes`.
3. Comprobacion previa: el primer test, `lectores_ignoran_trailers_desconocidos`, se escribe y pasa en verde sobre develop antes de tocar la escritura.

### Inventario de lectores (ignoran trailers desconocidos)

| Lector | Donde | Como lee | Ignora Origen/Lote |
|---|---|---|---|
| `anotaciones_de` / `anotacion_de` | `estado/pendientes.rs:62-75` | solo lineas `Operacion: ` | si |
| `AnotacionConDueno::leer` | `estado/dueno.rs` | la anotacion ya extraida | si |
| `aprobacion_vigente` | `git/estado.rs:300-362` | `--grep=Plan-Blob: <blob>` y linea entera | si |
| `metricas::fuente::cierres` | `metricas/fuente.rs:179-212` | `anotaciones_de` | si |
| `migrar::informe` | `migrar/informe.rs:317` | `anotacion_de` | si |
| pendientes | `estado/pendientes.rs:84-90` | `anotacion_de` | no aplica (un commit firmado nunca queda pendiente) |
| firma de la plataforma | `plataforma/mod.rs:124`, `github.rs:343`, `gitlab.rs:1132` | firma de todo el commit | si (trailers antes de firmar) |
| `lote/primer_padre.rs:50`, `git/notas.rs:97` | merges de develop y lote/* | otra rama | no aplica |
| F8-7 | `ciclo/operacion.rs:373` | develop | no aplica |
| confianza | `confianza/mod.rs` | no lee mensajes | no aplica |
| binario `v0.1.0-rc.1` | tag | solo `anotacion_de` | si |

## Que se extiende y que se crea

Se extiende:
- `Sello::Firmado` (`git/estado.rs:641-644`): `fijos: Vec<(&'static str, String)>` tras los de blob; `construir_commit_sellado` los valida antes de firmar (clave `[A-Za-z-]+`, valor ASCII imprimible sin `\r`/`\n`, no vacio); si no, `error motivo=trailer-invalido` sin `commit-tree`. `fijos: vec![]` en los constructores existentes (`plan/aprobar.rs`, `ciclo/criterios.rs`, `tests/estado_casos.rs`, test de `git/estado.rs`).
- `Aprobar::con_lote(MarcaLote)` (gemelo de `con_version`); `sello()` anade `marca.trailers()`.
- `paso_aprobar_version`: parametro `Option<&MarcaLote>`.
- `aprobar_lote_confirmado`: la clausura `previo` devuelve tambien `d.nonce`; el bucle pasa `MarcaLote { id, k, n, origen }`.
- `orden_approve_confirmado`: acepta `--origen panel` solo en el camino confirmado; la parte generica de `sacar_vistas` se extrae a `sacar_valor(args, opcion)` y la usan `--vistas` y `--origen`.
- `panel::accion::ejecutar`: en `Verbo::Approve` anade `--origen panel`.
- `tablero::Leido`: `sha: Option<String>`; `board_en` llama al lector y anade clave y aviso con el patron de `ya_no_tuyas`.
- `doctor::estado`: `lotes(g, dir) -> Hallazgo` (patron de `worktree`), anadido en `doctor::comprobar` tras `estado::worktree`.
- `trailer_de` (`migrar/cadena_aplicar.rs:52`) se mueve a `git/estado.rs` como `pub(crate)`.

Se crea:
- En `plan/aprobar.rs`: constantes `ORIGEN` y `LOTE`; `enum OrigenLote { Panel, Cli }` con `texto()`/`desde()`; `struct MarcaLote { id, k, n, origen }` con `trailers()` y `leer(mensaje)`: una sola definicion del formato.
- En `git/estado.rs`: `lotes_desde(git, dir, commit, desde)` (`git log --fixed-strings --grep="Lote: " --since=@<desde> --max-count=100 --format=%H%x1f%ct%x1f%B%x1e`); funcion pura `lotes_a_avisar(&[CommitDeLote], ahora)` (agrupa por id: N, hechas, IDs, origen, login, instante; filtra N >= 2 y ventana); `VENTANA_LOTES: u64 = 72 * 3600`.
- `AVISO_LOTES_RECIENTES` en `i18n/catalogo/tablero.rs` (es: «aviso: aprobacion por lote {lote} ({origen}, {hechas} de {n}) el {cuando} por {quien}: {ids}; si no la lanzaste tu, guarda un plan nuevo de cada tarea (tc2 plan guardar) para anularla»; en: equivalente).
- Adenda TASK-259 en `docs/adr/F11-1-panel-web.md` (seguimiento de TASK-246 hecho, formato de los trailers, Origen declarativo y no prueba, D8).

Orden: T0 en verde sobre develop; mover `trailer_de` y crear `MarcaLote`; `Sello.fijos` con validacion; `con_lote`, `paso_aprobar_version`, bucle y `--origen`; panel; lector y funcion pura; board; doctor; ADR; verificacion completa.

## Reutilizacion (Regla 4D)

| Existe | Donde | Reutilizacion |
|---|---|---|
| `Sello::Firmado`, `construir_commit_sellado` | `git/estado.rs:633-740` | se extiende; unico punto que firma |
| `Aprobar::con_version` | `plan/aprobar.rs:94` | patron de `con_lote` |
| `aprobar_lote_confirmado`, `paso_aprobar_version` | `plan/mod.rs` | unico bucle del lote |
| `Desafio::nonce` | `presencia.rs:90-119` | id del lote, sin identificador nuevo |
| `sacar_vistas` | `plan/mod.rs:354-383` | se extrae `sacar_valor` para `--vistas` y `--origen` |
| `trailer_de` | `migrar/cadena_aplicar.rs:52` | se mueve y lo usan migrar y `MarcaLote::leer` |
| escaneo `%H%x1f%B%x1e` | `aprobacion_vigente` | mismo formato en `lotes_desde` |
| `anotacion_de`, `AnotacionConDueno::leer` | estado | ID y login de cada commit |
| avisos de board y politica de fallo | `tablero.rs:736-742`, `:486-495` | mismo patron |
| `tablero::sanear` | `tablero.rs:278` | login e IDs leidos |
| hallazgo de doctor | `doctor/estado.rs:93-107` | patron ok/aviso/no-comprobado |
| `contrato::corto`, `fecha::instante` | crate | id de 12 y fecha |
| fixtures del lote | `tests/aprobar.rs:904-1026` | T1 y T2 extienden P2.1 |
| test de sello real | `git/estado.rs:1032-1092` | base de T0 y T1c |

Lo nuevo (`MarcaLote`, `OrigenLote`, `lotes_desde`, `lotes_a_avisar`, el aviso y el hallazgo) no tiene equivalente.

## Zonas

- `crates/tc2/src/git/estado.rs`
- `crates/tc2/src/plan/aprobar.rs`
- `crates/tc2/src/plan/mod.rs`
- `crates/tc2/src/panel/accion.rs`
- `crates/tc2/src/tablero.rs`, `crates/tc2/src/i18n/catalogo/tablero.rs`
- `crates/tc2/src/doctor/estado.rs`, `crates/tc2/src/doctor/mod.rs`
- Mecanico: `crates/tc2/src/ciclo/criterios.rs`, `crates/tc2/src/migrar/cadena_aplicar.rs`, `crates/tc2/tests/estado_casos.rs`
- `crates/tc2/tests/aprobar.rs`
- `docs/adr/F11-1-panel-web.md`

## Desacuerdos entre roles

1. Donde van los trailers: en `Sello::Firmado` validados en el punto de firma (riesgos) frente a un metodo del trait `Operacion` (arquitectura). Gana riesgos: impide colar un `Plan-Blob:` falso en un commit firmado.
2. Id del lote: el `nonce` del desafio (riesgos) frente al id del trabajo del panel. Gana riesgos: el nonce esta firmado y existe tambien desde terminal.
3. Origen: `--origen panel` explicito y `cli` por defecto (riesgos) frente a `panel` siempre que haya `--vistas`. Gana riesgos. Origen es declarativo, no prueba.
4. Ventana: constante de 72 h (riesgos) frente a `dias_sin_actividad`. Gana riesgos (config invalida la apagaria en silencio; otra semantica).
5. Fallo de lectura en board: silencio, como `fechas_de_ramas`, y `no-comprobado` en doctor (arquitectura). Gana arquitectura.

## Riesgos y contencion

| # | Riesgo | Contencion |
|---|---|---|
| R1 | inyeccion de trailers en un commit firmado (`\n` + `Plan-Blob:` falso) | validacion de `fijos` antes de `commit-tree -S`; valores de fuentes cerradas; T1c |
| R2 | un lector rompe con el trailer nuevo | inventario y T0 en verde antes de escribir; trailer tras `Plan-Blob` en el mismo parrafo |
| R3 | git no lo reconoce como trailer | T1 con `%(trailers:key=Lote,valueonly)` |
| R4 | lote a medias | el aviso dice «{hechas} de {n}» |
| R5 | aviso falso por commit sin firmar con `Lote:` | aceptado: solo ruido, no da permisos |
| R6 | falsos negativos (binarios previos, `git commit -S` suelto) | aceptado (TASK-257, A5) |
| R7 | texto ajeno en el aviso | `sanear` en login e IDs; id validado como 32 hex |
| R8 | coste de board | `--since` y `--max-count=100` |
| R9 | reloj adelantado | cuenta como reciente (falla hacia avisar) |
| R10 | confusion con `lote/*` de release | tipo `MarcaLote`, texto «aprobacion por lote» |

Estados intermedios: la transaccion recalcula el sello en cada reintento con los mismos `fijos`; `sin-cambios` no deja commit; si el hijo muere quedan k commits coherentes. Compatibilidad: los commits viejos siguen valiendo. Vuelta atras: revertir el codigo; los trailers publicados son inocuos (T0).

## Decisiones por defecto (lo recomendado, lo mas seguro)

- D1. Llevan Origen y Lote todos los commits de `aprobar_lote_confirmado`, tambien N=1 (`1/1`); `approve` de terminal sin `--confirmar so` y `approve --hito` no cambian.
- D2. Id del lote: nonce completo (32 hex); board y doctor muestran 12.
- D3. Origen de conjunto cerrado: `panel` solo con `--origen panel` (lo pasa el panel), `cli` en los demas casos; `--origen` con otro valor: `uso motivo=origen-invalido` sin escribir. Declarativo, no prueba.
- D4. Trailers literales en `Sello::Firmado { fijos }`, validados antes de firmar.
- D5. Reciente = 72 h por `%ct` frente a ahora; constante sin configuracion.
- D6. Board avisa de lotes con N declarado >= 2 en la ventana: un aviso por lote en stderr y `lotes-recientes=<id12>:<hechas>/<n>,...`; si la lectura falla, no avisa ni rompe. `status` y `espejo` no cambian.
- D7. Doctor: hallazgo `estado lotes` (`ok`, `aviso motivo=aprobaciones-por-lote lotes=...`, `no-comprobado`), mismo lector, sin fetch.
- D8. Una linea `Lote:` ilegible se ignora; documentado.
- D9. No se trocea.

## Plan de pruebas

Comprobacion previa:
- T0 `git::estado::tests::lectores_ignoran_trailers_desconocidos` (primero, verde sobre develop): commit sin firmar con `Operacion`, `Plan-Blob` real, `Origen: panel`, `Lote: <32hex> 1/2` y `Trailer-Futuro: x`; `aprobacion_vigente` da ese sha, `anotacion_de` y `AnotacionConDueno::leer` dan approve TASK-001, `%(trailers:key=Plan-Blob,valueonly)` da el blob. Mutantes: exigir `Plan-Blob` como ultima linea; `anotacion_de` por la ultima linea.

Criterio 1 (cada commit del lote lleva Origen y Lote):
- T1 extiende `tests/aprobar.rs::lote_de_tres_pide_un_desafio_y_deja_tres_commits`: cada commit con `Origen` = `cli` y `Lote` = `<id> k/3` (mismo id, k=1,2,3), firma verificada.
- T1b `panel::accion::tests::un_lote_lanza_un_solo_hijo_con_las_vistas` comprueba `--origen panel`; por binario, `--origen panel` llega a `Origen: panel` y `--origen otro` da `uso motivo=origen-invalido` sin escribir.
- T1c `git::estado::tests::fijo_con_salto_de_linea_no_se_firma`: `error motivo=trailer-invalido` y sin `commit-tree`.
- Mutantes: sin bucle de `fijos` o sin `con_lote`; `N/k`; k reiniciado; Origen fijo panel; sin `--origen` en el panel; sin validacion.

Criterio 2 (board avisa de lotes recientes):
- T2 en `tests/aprobar.rs`: tras el lote de 3, `board_en(.., Modo::SinPlataforma, Idioma::Es)` da `lotes-recientes=<id12>:3/3` y un aviso con TASK-001, TASK-002, TASK-003; antes del lote, nada.
- T2b `git::estado::tests::lotes_a_avisar_por_ventana_y_tamano` (pura): N=1 no avisa; 72 h + 1 s no, justo en el limite si; `1/3` avisa «1 de 3»; dos lotes por separado.
- T3 hallazgo de doctor: `aviso` con un lote, `ok` sin ninguno.
- Mutantes: `n >= 1`; ventana invertida o desplazada; agrupar por tarea; board sin llamar al lector; doctor sin el push del hallazgo.

Verificacion completa: fmt, clippy, `tc2 verificar --perfil rapida`; textos en el catalogo es/en. Ningun test abre Windows Hello (dobles de TASK-245/246 y claves SSH desechables).

Duracion estimada: 165 min

## Troceo

No se trocea: los dos criterios comparten el contrato `Lote: <id> k/N` definido solo en `MarcaLote`; una parte solo con la escritura publicaria un formato sin lector que lo fije con un test de ida y vuelta, y una solo con la lectura no tendria datos. El nucleo son ~75 min; partir duplicaria la verificacion completa (~50 min) sin bajar el riesgo. Corte limpio si la revision lo pidiera: 259a (T0, `Sello.fijos`, `MarcaLote`, `--origen`, T1/T1b/T1c) y 259b (lector, board, doctor, T2/T2b/T3). Decision por defecto de la cadena autonoma: lo recomendado.
