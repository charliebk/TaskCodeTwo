# Plan — TASK-087: F4-8 Fallos, presupuesto, reanudacion e informe del lote

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 35 min (parte a del troceo; la tarea entera estimaba 245 min)

Senales: 4 frentes independientes en `crates/tc2/src/lote/` (apartar, reanudar, presupuesto, informe) y 2 arrastres que tocan el trait de plataforma y `lib.rs`; TASK-086, en este mismo modulo, llevo varias rondas. No cabe en 60 min: troceo en 5 partes (ver «## Troceo»).

Forma: se mantiene la D1a de TASK-086 («un paso por llamada, sin estado propio»). Todo lo nuevo sale de eventos nuevos del diario `lotes/<nombre>.yml` y de Git, y las decisiones viven en la funcion pura `paso::siguiente_paso`. Ni fichero de estado ni campo nuevo en `Diario`. Comprobado en `lote/{mod,paso,diario,planificar,primer_padre}.rs` y `docs/adr/F1-16-lotes-desatendidos.md` (decisiones 3, 4, 8, 9, 12, 13).

1. **Apartar en cascada** (`paso.rs`, `planificar.rs`, `mod.rs::tarea/integrar`): `paso::efecto(motivo) -> Efecto { Apartar(&'static str), Parar }` con lista cerrada (la tabla de paradas del ADR); lo desconocido para el lote. Evento `apartada` con `id` y `motivo` (esquema sin cambios). La cascada extrae el bucle «lo que no entra arrastra a sus dependientes» de `planificar::planificar` a `arrastrar(pedidas, semilla)`, compartido. `Hechos` gana `apartadas` y `siguiente_paso` las salta.
2. **`--reanudar` y reconciliacion** (`mod.rs`, `primer_padre.rs`, `que_progreso`): toda linea `etapa=parar` anota `parada` en un punto unico (`con_parada`, junto a `con_progreso`). Una `parada` sin `reanudado` detras no avanza (`motivo=parado`) y borra el progreso huerfano; `--reanudar` anota `reanudado` y fuerza `QueProgreso::Escribir`. `primer_padre::integradas` acepta un merge con trailer de una tarea del lote cuyo segundo padre es la punta en `origin` de su rama (corte entre merge y diario) y se anota `integrada` con `motivo: reconciliada`.
3. **Presupuesto** (`mod.rs::pedido_de`, `diario.rs`, `paso.rs`): `--presupuesto-tokens N` y `--presupuesto-tiempo MIN` en el evento `lanzado`; ampliarlos es un evento `presupuesto`. `Evento` gana `tokens` y `minutos` (`Option`, `serde(default)`: un diario viejo se lee). `Hechos.sin_presupuesto` y `Paso::Presupuesto` antes de `Reservar`. Lo gastado con `metricas::fila` sobre `Lote::tareas` y el tiempo desde `lanzado`; tarea tipica = mediana de las integradas (`estimacion::mediana`).
4. **Informe** (`lote/informe.rs`, unico modulo nuevo): `informe(diario, fuera, filas) -> String` pura; es el cuerpo del PR final (sustituye la lista de `final_`) y `tc2 lote --informe` lo imprime sin dar paso.
5. **Arrastres**: `integrar_en_lote` gana `base` (MEN-2 de TASK-086: exactamente `lote/<nombre>`, no el prefijo); `lib.rs::base_de_leidas` falla cerrado si el ID de la rama es de una tarea cuya `rama:` no coincide (rama editada a mano).

Dependencias: `lote` → `metricas` (pura); `progreso::lote` → `lote::paso::Hechos` como ya. Sin ciclos. Coste: `fila` solo para las ≤100 tareas del lote, nunca `metricas::fuente::filas`; el diario se lee una vez por llamada.

## Reutilizacion (Regla 4D)

- Cierre transitivo: el bucle de `lote/planificar.rs:83-97` se extrae a `arrastrar` (buscado `fn (dependientes|cierre|arrastr)`: no hay otro).
- Progreso: `lote::con_progreso`, `que_progreso`, `progreso::{hay_lote, quitar_lote, escribir_lote_en}`, `progreso::lote::calcular` (se le pasa `fuera` + apartadas, sin cambiar firma ni formato).
- Metricas: `metricas::{fila, Fila}` para tokens, rondas y minutos; `por_version`/`GrupoVersion` no aplican (agrupan por version de cierre, no por lote).
- `estimacion::estimar::mediana` (`estimar.rs:107`).
- Diario: `Evento`, `Anotar` (su `clave()` debe incluir `tokens` y `minutos`), `Lanzar`, `Diario::integradas`, `pr_final`; `apartada`, `reanudado`, `presupuesto` como constantes nuevas.
- `paso::tras_auto` sin cambios; `efecto()` clasifica su `TrasAuto::Parar(motivo)`.
- Lectura de `revision/` de `metricas::fuente` (`pub(crate)` si hace falta; no verificado).
- Fixtures de `tests/lote.rs` y `lote/primer_padre.rs::tests::{repo, diario}`.

Nuevo: `lote/informe.rs` (nada compone el informe del ADR; en `metricas` lo acoplaria al diario) y `paso::efecto` (no hay tabla motivo → efecto).

## Lo que el rol no cubrio

- «Un lote cortado se reanuda sin repetir»: la forma si; no se enumeran los cortes posibles (55 en la PoC B2 del ADR).
- «Una tarea en rojo se aparta con sus dependientes»: que cada motivo de `auto` sea de tarea y no de entorno es regla de dominio (D6).
- «Informe completo»: sin «hallazgos sin corregir» (depende de TASK-058b), «contra develop» (F2-6), «interferencias», `ajeno-aceptado` ni el hash del nucleo del manifiesto (D4).
- Sin roles de riesgos, testing ni dominio: riesgos y pruebas los redacta arquitectura.

## Riesgos aceptados y que los contiene

- **Compatibilidad del diario hacia delante** (arquitectura): un `tc2` anterior falla con `diario-ilegible` ante `tokens`/`minutos` (`deny_unknown_fields`); falla cerrado y un lote lo corre un unico binario.
- **Tokens del frontmatter** (arquitectura): divergencia con la decision 9 del ADR («medido por el proceso del CLI»), anotada (D3); la rama de estado solo la escribe la transaccion del CLI.
- **Reconciliacion por la punta en `origin`** (arquitectura): si alguien empuja a la rama tras el merge, no se reconcilia y para con `lote-con-commits-ajenos` (falla cerrado).
- **Cambio de comportamiento de TASK-086** (arquitectura): relanzar tras una parada exige `--reanudar`; puede tocar `tests/lote.rs` (D1).
- **Presupuesto por tarea, no por ronda** (arquitectura): una tarea puede pasarse en sus rondas; la ronda en curso nunca se corta (D2).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo): van por parte en «## Troceo»; aqui la lista con su mutacion.

- P1: `paso::tests::efecto_de_cada_motivo` (mut.: `tope-de-rondas` → Parar, o desconocido → Apartar); `tests/lote.rs::rojo_aparta_con_dependientes_y_sigue` (mut.: `arrastrar` solo la semilla); `tests/lote.rs::entorno_para_sin_apartar` (mut.: `entorno-no-responde` en apartar); `paso::tests::siguiente_paso_salta_apartadas` (mut.: `find` sin filtrar); `tests/lote.rs::todas_apartadas_no_abre_pr` (mut.: `Final` sin integradas); `mod.rs::tests::progreso_con_apartadas` (mut.: solo `plan.fuera`).
- P2: `tests/lote.rs::parado_no_avanza_sin_reanudar` (mut.: ignorar la ultima `parada`); `que_progreso` con `parado` → Borrar (mut.: Nada); `tests/lote.rs::reanudar_sin_repetir` (mut.: no anotar `reanudado` o reservar una integrada); `primer_padre::tests::merge_sin_diario_se_reconcilia` (mut.: no comparar con `origin`); `primer_padre::tests::segundo_padre_distinto_sigue_ajeno` (mut.: aceptar cualquier segundo padre).
- P3: `diario::tests::presupuesto_ida_y_vuelta_y_compat` (mut.: sin `serde(default)` o el primer evento manda); `paso::tests::sin_presupuesto_para_antes_de_reservar` (mut.: tras `Reservar`); `tests/lote.rs::presupuesto_para_y_reanuda_ampliado` (mut.: no sumar la tarea tipica); `mod.rs::tests::gastado_de_filas` (mut.: solo `tokens_revision`).
- P4: `informe::tests::secciones_y_cifras` (mut.: omitir dependientes o sumar mal); `tests/lote.rs::pr_final_lleva_informe` (mut.: cuerpo de `final_` como estaba); `informe::tests::puro_e_idempotente` (mut.: `ahora` en el texto).
- P5: `integrar_en_lote_solo_contra_su_lote` en GitHub y GitLab (mut.: solo el prefijo); `lib.rs::tests::base_de_leidas_rama_editada_falla_cerrado` (mut.: `Ok(None)`).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas con la opcion recomendada (consigna de Carlos para la cadena 088 → 058 → 087):
- D1 (a): tras una parada hace falta `--reanudar` (decisiones 8 y 9 del ADR).
- D2 (a): presupuesto comprobado antes de cada tarea.
- D3 (a): tokens del frontmatter con `metricas::fila`, anotando la divergencia con la decision 9 del ADR.
- D4: «hallazgos sin corregir», «contra develop», «interferencias» y `ajeno-aceptado` fuera del informe, con una linea «no disponible» que nombra la tarea de la que dependen.
- D5: `presupuesto-de-tarea` fuera (roza TASK-059).
- D6: `sin-verde` → `verificacion-en-rojo`, `tope-de-rondas` → `tope-con-bloqueantes`, `subida-de-carril` → `carril-subio`, `vuelve-a-plan` → `decide-durante-el-lote`, `interferida-rama` e `interferida-cas` se mantienen; lo demas para el lote.

Pendiente de la persona: D7, el troceo (abajo).

## Troceo

### Parte a: Arrastres de TASK-086 y TASK-039

Cierra los arrastres aceptados: `integrar_en_lote` comprueba la base exacta del lote y `base_de_leidas` falla cerrado ante una rama editada a mano.

Duracion estimada: 35 min

- [ ] `integrar_en_lote(pr, sha, tarea, base)` rechaza un PR cuya base no sea exactamente `lote/<nombre>`, en GitHub, GitLab, el valor por defecto del trait y los dobles
- [ ] `base_de_leidas` falla cerrado si el ID de la rama es de una tarea cuya `rama:` no coincide

### Parte b: Apartar en cascada

Una parada de tarea aparta la tarea y sus dependientes del lote y el lote sigue; lo que afecta a todo el lote sigue parando.

Duracion estimada: 55 min

- [ ] Una parada de tarea anota `apartada` para la tarea y sus dependientes del lote (`depende-de-apartada`) y el lote sigue con la siguiente
- [ ] Lo que afecta a todo el lote (entorno, commits ajenos, rama ajena, manifiesto, fallo de plataforma) sigue parando
- [ ] Nunca se integra una apartada; con el resto integrado o apartado se abre el PR final, y sin ninguna integrada para con `nada-que-integrar`
- [ ] El progreso lista las apartadas del diario junto a las de `fuera`

### Parte c: --reanudar y reconciliacion

Un lote parado solo sigue con `--reanudar`, sin repetir integradas ni apartadas, y un merge sin anotar en el diario se reconcilia.

Duracion estimada: 55 min

- [ ] Una `parada` sin `reanudado` detras no avanza sin `--reanudar` y borra el progreso huerfano
- [ ] `--reanudar` anota `reanudado`, sigue sin repetir integradas ni apartadas y reescribe el progreso
- [ ] Un merge con el trailer de una tarea del lote y segundo padre igual a la punta de su rama en `origin`, ausente del diario, se anota `integrada` con `motivo: reconciliada`; cualquier otro sigue siendo `lote-con-commits-ajenos`

### Parte d: Presupuesto

Presupuesto de tokens y de tiempo del lote, comprobado antes de reservar cada tarea con lo gastado segun `metricas::fila`.

Duracion estimada: 50 min

- [ ] `--presupuesto-tokens` y `--presupuesto-tiempo` quedan en `lanzado`; ampliarlos con `--reanudar` deja un evento `presupuesto`, y un diario viejo se sigue leyendo
- [ ] Antes de reservar, si lo gastado mas una tarea tipica pasa el presupuesto, el lote para con `presupuesto-de-lote` sin apartar nada
- [ ] Lo gastado sale de `metricas::fila` sobre las tareas del lote y del tiempo desde `lanzado`

### Parte e: Informe del lote

Informe puro del lote como cuerpo del PR final y con `tc2 lote --informe`.

Duracion estimada: 50 min

- [ ] `lote::informe::informe` es pura y trae cabecera con recuentos, terminadas (rondas, PR/sha, tokens), apartadas (motivo y dependientes), las que no entraron, paradas, reanudaciones y reconciliadas, y totales de tokens y tiempo
- [ ] Es el cuerpo del PR final y `tc2 lote --informe` lo imprime sin dar paso
- [ ] El mismo diario con las mismas filas da el mismo texto

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-01: TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e, todas en la misma rama. Este plan es el de TASK-087a; las demas partes se planifican al empezarlas.
