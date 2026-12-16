# Plan — TASK-207: el lote no integra con la verificacion en rojo

(Respuesta del unico rol de brainstorm, arquitectura, volcada por quien orquesta.)

## Enfoque propuesto

Duracion estimada: 45 min
(senales: 2 ficheros de produccion, `lote/mod.rs` y `revision/mod.rs`, y 1 de test, `tests/lote.rs`; una capa, la orquestacion del lote; 2 criterios)

**La puerta va en `Lote::integrar` (`lote/mod.rs:916`)**, entre la guarda `punta_de(id) == sha` y `p.integrar_en_lote(...)`, como hace `finish` (`terminar/mod.rs:319-323`: `estado_puertas` y despues `merge_pr`). `lote/*` no tiene puerta en `modelo()` (`puertas.rs:199-238`): GitHub mergea en el lote sin exigir checks. Descartadas: el adaptador (dos copias, y los dobles de `lote.rs` lo sustituyen entero) y `tras_review` de `auto` (cambiaria `merge-pr` fuera del lote, que ya cubre `finish`).

1. Extraer en `revision/mod.rs` `estado_de_check(p, pr, nombre, origen) -> ok|pendiente|fallo|sin-leer` del cuerpo de `revision_ia` (l.174-194); `revision_ia` la llama con `(REVISION_IA, id)` sin cambiar su comportamiento.
2. Origen de `verificacion` con `puertas::origenes(proveedor, revisor_id).de("verificacion")` desde la config que `Lote::nuevo` ya lee (GitHub: `ID_ACTIONS`; GitLab: `None`, D2).
3. En `Lote::integrar`: `ok` sigue; `fallo` da `parar motivo=sin-verde` -> `Apartar("verificacion-en-rojo")` y arrastre (`apartar_o_parar`); `pendiente` espera (D1); `sin-leer` para con `verificacion-sin-leer`.
4. El doble `Ci` de `tests/lote.rs` gana un mapa PR -> informe de `verificacion`.

## Reutilizacion (Regla 4D)

- Se reutiliza: `Plataforma::estado_puertas` (GitHub y GitLab), `puertas::evaluar`, `revision::revision_ia` (se generaliza), `puertas::origenes`/`Origenes::de`, `paso::efecto("sin-verde")`, `Lote::apartar_o_parar`, los dobles `Ci`, `Bucle`, `repo`, `bucle`, `pedido`, `CONFIG`.
- No se reutiliza el bucle de `verificacion_de_rama` (`github.rs:1003-1026`): recoge resumenes de checks verdes de todos los commits y solo existe en GitHub. Ni `modelo_de_base("lote/...")`: exigiria `carril`.
- Nuevo: solo `estado_de_check`, extraido de `revision_ia`.

## Lo que el rol no cubrio

- Casos limite del criterio 1 (head que se mueve, reintentos de `verificacion`): rol de riesgos.
- GitLab: si un lote llega hoy a `merge-pr` verde alli.

## Riesgos aceptados y que los contiene

- El check se lee en el head del PR, no en el sha revisado: lo contienen la guarda `punta_de(id) == sha` y el CAS de `integrar_en_lote` (`head-cambiado`).
- Una lectura mas (4 peticiones) por tarea integrada: aceptable.
- `neutral`/`skipped` cuentan como `Ok` en GitHub: el criterio vigente de `finish`.
- Esperar sin fin si `verificacion` nunca se publica en PR contra `lote/*`: la evidencia de TASK-091b muestra que si se publica.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1: `una_verificacion_en_rojo_aparta_y_arrastra` (`lote.rs`; 001 verificacion roja, 002 depende, 003 verde: 001 sin integrar, diario `verificacion-en-rojo` y `depende-de-apartada`, 003 integrada y PR final; mutacion: quitar la comprobacion). `una_verificacion_pendiente_no_integra` (espera con `verificacion-pendiente`; mutacion: pendiente como ok). Unitario en `revision/mod.rs`: `estado_de_check` usa nombre y origen dados (mutacion: `REVISION_IA` fijo).
- C2: los tests existentes de `lote.rs` sin cambios (el doble da `Ok` si el PR no esta en el mapa); mutacion: apartar con `ok`.
- Verificacion: `cargo test -p tc2 --test lote` y unitarios de `revision`, con target propio.

## Lo que necesita decision de una persona

- D1 verificacion pendiente o ausente: A esperar (recomendada) / B apartar.
- D2 GitLab sin origen: A fallar cerrado, `verificacion-sin-origen` (recomendada) / B confiar en el pipeline.
- D3 motivo: A reutilizar `sin-verde` (recomendada) / B motivo propio.

## Decidido (2026-12-16, modo automatico)

D1 A, D2 A, D3 A: las recomendadas, por la regla de la cadena. Carlos eligio arreglarlo ya, antes de cerrar TASK-091b. 45 min: no se trocea.
