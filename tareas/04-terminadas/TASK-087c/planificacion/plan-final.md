# Plan — TASK-087c: --reanudar y reconciliacion (parte c de TASK-087)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min

Senales: 3 criterios en `crates/tc2/src/lote/{mod,diario,primer_padre}.rs`; sin modulo nuevo ni cambio de esquema (`reanudado` es un evento nuevo y `motivo` ya existe, `diario.rs:46`); el trait de plataforma no se toca; cambian dos firmas internas (`primer_padre::integradas`, `que_progreso`); TASK-087b estimo 55 y tardo 64. En el tope: si se pasa, se recorta primero el test de integracion de C3. Sigue la D1a de TASK-086 (un paso por llamada, sin estado propio).

1. **Diario** (`diario.rs`): `REANUDADO`; `Diario::parada_pendiente() -> Option<&str>` (motivo de la ultima `parada` sin `reanudado` detras; patron `rev().find` de `pr_final`, `diario.rs:157`). Se corrige `Anotar::aplicar` (`diario.rs:313-318`): hoy descarta un evento igual al ultimo de su clase (la fecha no cuenta en `clave()`, `diario.rs:70`), y con `parada(X)` → `reanudado` → `parada(X)` se perderia la segunda `parada`. Para `parada` y `reanudado` se compara con el ultimo de cualquiera de las dos clases.
2. **Pedido y guarda** (`mod.rs`): `Pedido.reanudar` y `--reanudar` en `pedido_de` (`USO_LOTE` en `i18n/catalogo/lote.rs:4`, `txt::PARADO`, literales de `Pedido` en `mod.rs:710` y `tests/lote.rs:318`). La guarda del manifiesto sale del `match` (`mod.rs:357`) a un `if` previo, y detras la puerta de parada, antes de `primer_padre::integradas` (`mod.rs:363`). Con `parada_pendiente()` y sin `--reanudar`: `self.parar("parado", …)` con `parada=<motivo>`; como la etapa es `parar`, `que_progreso` (`mod.rs:215`) ya borra el progreso huerfano, y `parar` no anota nada. Con `--reanudar`: se anota `reanudado` y el paso sigue en la misma llamada (integradas del primer padre, apartadas del diario: no se repite ninguna); la linea lleva `reanudado=si` y `que_progreso` gana `reanudado: bool` (con el y resultado en marcha, `Escribir`). `--reanudar` sin parada pendiente: paso normal, sin anotar.
3. **Reconciliacion** (`primer_padre.rs`, `mod.rs`): `integradas` gana `punta_de: &dyn Fn(&str) -> Result<Option<String>, Informe>`, llamada solo si el trailer es de una tarea del lote, no hecha y sin `integrada` en el diario; se acepta si el segundo padre es esa punta (la guarda `merge-tree`, `primer_padre.rs:63-72`, se mantiene). Devuelve `(hechas, reconciliadas: Vec<(String, String)>)`; `paso()` anota cada reconciliada en una transaccion como `integrada` con `sha` y `motivo: reconciliada` y la linea lleva `reconciliadas=`. Cualquier otro merge sigue en `ajeno()` → `lote-con-commits-ajenos`.
4. Documentacion del modulo (`mod.rs:23`, `mod.rs:35-37`) y comentario de `Evento.evento` (`diario.rs:32`).

Coste: el camino normal no anade llamadas a Git; la punta en `origin` se pide como mucho una vez por merge ausente del diario; la puerta de parada va antes del recorrido del primer padre.

## Reutilizacion (Regla 4D)

- `Lote::parar` (`mod.rs:338`) y `que_progreso` (rama `parar` → `Borrar`, `mod.rs:215`): sin ruta de borrado nueva.
- `Lote::anotar` (`mod.rs:480`) y `Anotar` para `reanudado` y reconciliadas; `Evento::nuevo(...).de(...)` y `motivo` sin cambiar el esquema.
- La busqueda de la punta en `origin` de la rama de una tarea, hoy en linea en `integrar()` (`mod.rs:622-628`), se extrae a `Lote::punta_de(&self, id)` y la comparten `integrar` y la reconciliacion (buscados `en_origin(&rama)` y `t.rama.clone()` en `lote/`: no hay otro).
- `Diario::pr_final` (`diario.rs:157`) como patron de `parada_pendiente` (`de_clase` filtra eventos con id y `reanudado` no lleva).
- `primer_padre::tests::{repo, merge, diario}` (`primer_padre.rs:91-132`) y en `tests/lote.rs` `bucle`, `pedido`, `trailers`, `Ci`, `f.publicado`, `tc2::progreso::linea_en`.
- Nuevo solo el campo de prueba `Ci.fallar_integrar: RefCell<Option<&'static str>>` (ningun doble provoca hoy un `Efecto::Parar` por el camino de la tarea).
- Sin fichero de estado, sin campo en `Diario`, sin `con_parada` aparte: el punto unico sigue siendo `apartar_o_parar` (`mod.rs:495-541`).

## Lo que el rol no cubrio

- C1: que paradas exigen `--reanudar` es regla de dominio (D-c1).
- C2: no se enumeran los cortes entre anotar `reanudado` y el paso siguiente; el progreso no cuenta las reconciliadas en la misma llamada (`integradas_con`, `mod.rs:224`, usa el diario leido al empezar).
- C3: no se revisa si una reconciliada deja estados de `auto` a medias.
- Solo arquitectura; sin roles de riesgos, testing ni dominio.

## Riesgos aceptados y que los contiene

- **Deduplicacion de `Anotar`** (arquitectura): sin el arreglo del paso 1, una parada repetida con el mismo motivo se pierde; lo contiene `anotar_parada_tras_reanudado`.
- **Cambio de comportamiento de TASK-086** (arquitectura, D1): relanzar tras una parada ya no basta; ningun test actual de `tests/lote.rs` se rompe (las paradas de `paso()` no anotan `parada`; `rojo_aparta…` comprueba que no hay `parada`, `tests/lote.rs:609`), comprobado leyendo el codigo.
- **Reconciliacion por la punta en `origin`** (arquitectura): si alguien empuja tras el merge, para con `lote-con-commits-ajenos` (falla cerrado).
- **Progreso sin la reconciliada hasta la llamada siguiente** (arquitectura): corto en uno durante un paso.
- **Fallo al escribir `parada`** (arquitectura): `diario=no-escrito` (`mod.rs:537`); la llamada siguiente decide sin puerta (falla abierto un paso, como en la parte b).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- **C1**: `tests/lote.rs::parado_no_avanza_sin_reanudar` (`Ci.fallar_integrar` → parar con `integrar-en-lote`; el diario tiene `parada` — cierra el MEN-1 de TASK-087b; con progreso escrito a mano y relanzado sin `--reanudar`: `motivo=parado` con `parada=`, `ci.integradas` y el diario sin cambios, `progreso::hay_lote` falso; mut.: `parada_pendiente` siempre `None`, quitar `anotar(PARADA)` de `apartar_o_parar`, o puerta con otra etapa que no borre); `diario::tests::parada_pendiente` (None, Some tras `parada`, None tras `reanudado`; mut.: el primer evento en vez del ultimo).
- **C2** (3, contando la ampliacion de la tabla): `tests/lote.rs::reanudar_sin_repetir` (desde el lote parado, `--reanudar` anota un `reanudado` y llega al PR final; cada tarea una vez en `ci.integradas` y `trailers`; `linea_en` muestra `lote noche` tras el primer paso; mut.: no anotar `reanudado`, reservar una integrada, o no escribir el progreso); `diario::tests::anotar_parada_tras_reanudado` (`parada(X)` → `reanudado` → `parada(X)` deja tres eventos y `parada_pendiente` Some; mut.: deduplicar por clase); ampliar `que_progreso_tras_cada_paso` (`mod.rs:758`) con `reanudado=true` y fichero presente → `Escribir` (mut.: ignorar el parametro) y `pedido_y_guarda_de_persona` con `--reanudar`.
- **C3**: `primer_padre::tests::merge_sin_diario_se_reconcilia` (mut.: no llamar a `punta_de`); `primer_padre::tests::segundo_padre_distinto_de_origin_sigue_ajeno` (mut.: aceptar cualquier segundo padre); `tests/lote.rs::corte_tras_merge_se_reconcilia` (quita la `integrada` del diario tras `integrar` y relanza: `integrada` con `motivo: reconciliada`, sin reintegrar; mut.: no anotar reconciliadas en `paso()`) — recortable si no da el tiempo.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas con la opcion recomendada (consigna de Carlos para la cadena):
- D-c1: solo las paradas `Efecto::Parar` por el camino de la tarea exigen `--reanudar`; las de `paso()` (manifiesto, commits ajenos, rama ajena, `nada-que-integrar`) se vuelven a detectar en cada llamada.
- D-c2: `--reanudar` sin parada pendiente da el paso normal sin anotar.
- D-c3: el arreglo de la deduplicacion de `Anotar` entra en esta parte.
