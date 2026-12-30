# Plan final: TASK-290. Trailers del lote: claves reservadas en el sello y tests del agrupado

Ronda 1, hecha en una sola pasada (arquitectura, riesgos y unificacion por un mismo agente: la falta de discrepancias de fondo no prueba nada). Sale de los hallazgos H1, H2 y H3 de la revision de la TASK-259 (`revision-ia-6d919f285fb5`).

## Enfoque propuesto

Base comprobada:

- `fijo_valido(clave, valor)` (`crates/tc2/src/git/estado.rs:804-809`) solo exige clave de letras ASCII y `-` y valor imprimible, no vacio y sin saltos de linea: `("Plan-Blob", "0123...")` y `("Operacion", "approve|TASK-002|1|ana")` pasan hoy (H3).
- Unica llamada en `construir_commit_sellado` (`estado.rs:854-860`), antes de `dir_comun`, `Temporal` y `commit-tree`; da `error motivo=trailer-invalido` con `TRAILER_INVALIDO` (`i18n/catalogo/git.rs:69`).
- `Sello::Firmado { trailers, fijos }` (`estado.rs:790-797`); los trailers de blob se escriben antes que los fijos (`:902-915`).
- Claves reservadas ya existentes: `PLAN_BLOB = "Plan-Blob"` (`plan/aprobar.rs:49`) y `ANOTACION = "Operacion: "` (`estado/pendientes.rs:19`, `pub(crate)` en modulo privado; `estado/mod.rs:46` solo reexporta `anotacion_de` y `anotaciones_de`).
- Ataque que el ADR dice impedir (`docs/adr/F11-1-panel-web.md:621`): `anotacion_de` toma la ultima linea `Operacion:` (`pendientes.rs:70-75`); un fijo `Operacion: approve|TASK-999|...` cambiaria la tarea leida como aprobada. Igual con un `Plan-Blob` de otra tarea (`aprobacion_vigente`, `estado.rs:315-335`). Hoy no es explotable porque los unicos fijos salen de `MarcaLote::trailers` (claves `&'static`), pero la promesa del ADR depende de eso y no de la validacion.
- `lotes_a_avisar` (`estado.rs:478-510`): instante con `l.instante.max(c.instante)` (`:502`) y deduplicacion con `if ks.get(pos) != Some(&c.marca.k)` (`:504`). En `lotes_a_avisar_por_ventana_y_tamano` los dos commits del lote `c` tienen el mismo instante: el mutante `min` sobrevive (H1). Ningun caso repite `k` (H2).
- `lotes_desde` (`estado.rs:421`) entrega los commits del mas nuevo al mas viejo.

Cambios:

1. **Criterio 1 (codigo).** `estado/mod.rs:46` reexporta `ANOTACION`. En `git/estado.rs`, `fijo_valido(clave, valor, trailers: &[(&str, String)])` suma que la clave no coincida, sin distinguir mayusculas (`eq_ignore_ascii_case`), con `PLAN_BLOB`, la clave de `ANOTACION` sin `": "` ni con ninguna clave de `trailers`. La llamada de `construir_commit_sellado` pasa `trailers`; salida (`error motivo=trailer-invalido clave=<c>`) y sitio (antes de `commit-tree`) no cambian. Se actualizan los docs de `fijo_valido` y `Sello::Firmado::fijos`.
2. **Criterio 1 (test).** Ajustar `fijo_con_salto_de_linea_no_se_firma` (`:1382-1383`) a la firma nueva; test nuevo T1.
3. **Criterios 2 y 3 (solo tests).** Dos tests en `mod tests_stdin` de `estado.rs` con `de_lote` y `AHORA_LOTES`. `lotes_a_avisar` no cambia.
4. **Documentacion.** `docs/adr/F11-1-panel-web.md:621` anade «y una clave que no sea reservada: `Plan-Blob`, `Operacion` ni la de un trailer de blob del mismo sello, sin distinguir mayusculas»; «Nota TASK-290» breve al final de la adenda TASK-259 con el porque y los tests `t290_*`.

Duracion estimada: 90 min

(Implementacion ~20 min: ~10 lineas de codigo y ~90 de tests. Verificacion rapida completa ~50 min. Revision y cierre ~20 min.)

### Decisiones

- **D1.** La comprobacion vive en `fijo_valido`, unico predicado del punto de firma; no se crea un segundo predicado.
- **D2.** Reservadas: `Plan-Blob`, `Operacion` y las claves de `trailers` del mismo sello (por parametro). Se reutilizan las constantes; ningun literal nuevo.
- **D3.** Comparacion sin distinguir mayusculas: git trata asi las claves de trailer.
- **D4.** `Operacion` sale de `ANOTACION` reexportada (Regla 4D); la dependencia `git::estado` -> `estado` ya existe.
- **D5.** Fuera de alcance: claves repetidas entre los propios fijos (hoy imposible; ningun criterio lo pide). Hallazgo no corregido para el Resultado.
- **D6.** `lotes_a_avisar` no cambia; criterios 2 y 3 son tests y mutantes.
- **D7.** Tests unitarios en `mod tests_stdin` de `git/estado.rs` (funciones privadas o `pub(crate)`), con precedente.
- **D8.** Sin cambios de catalogo: `TRAILER_INVALIDO` ya describe el rechazo.
- **D9.** No se trocea (ver `## Troceo`).

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel aqui |
|---|---|---|
| `fijo_valido` | `git/estado.rs:804` | se amplia; no se duplica |
| `construir_commit_sellado` y `trailer-invalido` | `git/estado.rs:838-860` | mismo punto y mismo informe |
| `PLAN_BLOB` | `plan/aprobar.rs:49` | clave reservada |
| `ANOTACION` | `estado/pendientes.rs:19` | se reexporta; de ella sale `Operacion` |
| `TRAILER_INVALIDO` | `i18n/catalogo/git.rs:69` | mismo diagnostico |
| `de_lote`, `AHORA_LOTES`, `LoteReciente::clave` | `estado.rs:1388-1402`, `:398` | fixtures de T2 y T3 |
| `repo`, `entorno`, `Git::registro` | `estado.rs:1030`, `git/prueba.rs:50`, `git/puerto.rs:450` | T1 |

## Desacuerdos entre roles, y como se resuelven

1. Donde se comprueba: gana arquitectura (D1), en `fijo_valido`.
2. Mayusculas: gana riesgos (D3), sin distinguir.
3. Claves repetidas entre fijos: gana arquitectura (D5), fuera de alcance y escrito como hallazgo.

## Riesgos aceptados y que los contiene

| # | Riesgo | Contencion |
|---|---|---|
| R1 | Lista de reservadas corta: un fijo suplanta anotacion o blob. | D2; T1 con un caso por fuente de reserva y su mutante. |
| R2 | Variante con otras mayusculas pasa. | D3; casos `plan-blob` y `OPERACION`, mutante `==`. |
| R3 | Se rechaza un sello legitimo (`Origen`, `Lote` con `Plan-Blob`). | Aserciones positivas en T1 y regresiones de lote en `tests/aprobar.rs`. |
| R4 | El rechazo se mueve tras `commit-tree`. | T1 comprueba en `git.registro()` que no hay `git commit-tree`. |
| R5 | T2 solo mata `min`. | Dos lotes con el mas nuevo primero y despues. |
| R6 | En T3 una `k` repetida que no cambia el total. | Lote de 3 con `k=1` dos veces y `k=2`: correcto `2/3`, mutante `3/3`. |
| R7 | Commits ya firmados con fijo reservado. | No los hay; solo se valida al firmar. |
| R8 | clippy/fmt por la firma nueva. | Pasar `trailers` como slice; clippy y fmt. |

Vuelta atras: revertir el commit; no cambia formato, texto firmado ni catalogo.

## Plan de pruebas

**Criterio 1** (1 nuevo, 1 ajustado):
- **T1** `tests_stdin::t290_fijo_con_clave_reservada_no_se_firma`: `construir_commit_sellado` es `Err` con `motivo=trailer-invalido` y `clave=<c>` para: `Plan-Blob` (trailers vacios), `Operacion`, `plan-blob`, `OPERACION`, y `Otro-Blob` con trailers `[("Otro-Blob","a.md")]`. Ninguna linea de `git.registro()` empieza por `git commit-tree`. Positivos: `fijo_valido("Origen", "panel", &[("Plan-Blob","p")])` y `fijo_valido("Lote", "<32 hex> 1/2", ...)` ciertos.
- Mutantes: (a) quitar la comprobacion de reservadas; (b) quitar `PLAN_BLOB`; (c) quitar `ANOTACION`; (d) no encadenar `trailers`; (e) `eq_ignore_ascii_case` -> `==`; (f) pasar `&[]` en `construir_commit_sellado`.
- Ajustado: `fijo_con_salto_de_linea_no_se_firma`.

**Criterio 2** (1 nuevo):
- **T2** `tests_stdin::t290_lotes_a_avisar_toma_el_instante_mas_nuevo`: lote `f` con el mas nuevo primero y lote `g` con el mas nuevo despues; `instante == AHORA_LOTES - 10` en los dos y `tareas` en orden de `k`.
- Mutantes: (a) `max` -> `min`; (b) quitar la linea `:502`; (c) `l.instante = c.instante`.

**Criterio 3** (1 nuevo):
- **T3** `tests_stdin::t290_lotes_a_avisar_no_cuenta_dos_veces_una_k_repetida`: lote `h` de `n=3` con `k=1` (TASK-010), `k=1` (TASK-011), `k=2` (TASK-012); `clave() == "<h x12>:2/3"` y `tareas == ["TASK-010","TASK-012"]`.
- Mutantes: (a) condicion `:504` a `true`; (b) `!=` -> `==`; (c) insertar la tarea sin guardar `k`.

Regresiones: `lotes_a_avisar_por_ventana_y_tamano`, `plan_blob_es_el_del_arbol_del_propio_commit`, `lectores_ignoran_trailers_desconocidos`, `marca_de_lote_ida_y_vuelta`, los de lote en `tests/aprobar.rs` y los de `board`/`doctor` con `lotes-recientes=`/`lotes=`.

Verificacion: `tc2 verificar --perfil rapida`, clippy y fmt. Mutantes a mano con `cargo test -p tc2 --lib t290_`, revertidos uno a uno.

## Lo que necesita decision de una persona

Nada abierto: D1-D9 toman lo recomendado. Solo el checkpoint de `tc2 approve TASK-290`.

## Troceo

### Parte a: criterio 1

Claves reservadas en `fijo_valido`, reexportar `ANOTACION`, T1, ajuste del test existente y nota del ADR.

### Parte b: criterios 2 y 3

T2 y T3 sobre `lotes_a_avisar`, sin codigo de produccion.

Motivo para no trocear: se pasa de 60 min solo por la verificacion completa (~50 min) y el cierre, fijos por entrega. Partir anadiria otra verificacion y otra revision sin reducir riesgo: las dos partes tocan el mismo fichero y modulo de tests y vienen de la misma revision (H1-H3 de la TASK-259). Se aplica lo recomendado (no trocear), segun la instruccion vigente de Carlos de seguir en automatico con lo recomendado.
