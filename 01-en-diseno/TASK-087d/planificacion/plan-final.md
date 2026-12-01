# Plan — TASK-087d: Presupuesto (parte d de TASK-087)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min

Senales: 3 criterios en `crates/tc2/src/lote/{mod,diario,paso}.rs` y `i18n/catalogo/lote.rs`; sin modulo nuevo; el trait de plataforma y `Hechos` no cambian; el diario gana 2 campos opcionales. TASK-087c estimo 60 y tardo 81. En el tope: si se pasa, se recorta la segunda mitad del test de integracion (la reanudacion ampliada), que C1 cubre en unitario. Se mantiene la D1a de TASK-086.

1. **Diario** (`diario.rs`): `Evento` (`diario.rs:29-51`) gana `tokens: Option<u64>` y `minutos: Option<u64>` con `#[serde(default, skip_serializing_if = "Option::is_none")]` (dos campos planos: serde no admite `flatten` con `deny_unknown_fields`, `diario.rs:30`); `Evento::nuevo` los deja en `None`. `clave()` (`diario.rs:73-81`) los incluye (si no, la deduplicacion de `Anotar`, `diario.rs:337-349`, tiraria una ampliacion). `PRESUPUESTO` junto a las constantes (`diario.rs:187-200`). `pub struct Presupuesto { tokens, minutos }` (`Default`, `Copy`); `Diario::presupuesto()` (por campo, el ultimo no nulo entre `lanzado` y los `presupuesto`); `Diario::lanzado_en()` con `fecha::segundos_de` (`fecha.rs:20`); `Lanzar::con_presupuesto(self, p)` encadenado (la firma de `Lanzar::nuevo` y sus 6 llamadas no cambian).
2. **Pedido** (`mod.rs`): `Pedido.presupuesto`; `pedido_de` lee `--presupuesto-tokens N` y `--presupuesto-tiempo MIN` (enteros > 0; si no, `uso motivo=presupuesto-invalido`); literales de `Pedido` en `mod.rs:137`, `mod.rs:795`, `tests/lote.rs:327`; `USO_LOTE` y mensaje `PRESUPUESTO`.
3. **Lanzar y ampliar** (`mod.rs`): `crear_rama` usa `Lanzar::nuevo(..).con_presupuesto(..)`. En el bloque de reanudar (`mod.rs:388-399`): con `--reanudar` y cifras distintas de `Diario::presupuesto()`, se anota `presupuesto` (en el mismo `Anotar` que `reanudado` si hay parada pendiente). Sin `--reanudar` y con cifras distintas: `parar("presupuesto-sin-reanudar")` (D-d1); con las mismas, nada. Se decide con el presupuesto vigente combinado con lo recien anotado (patron de `integradas_con`, `mod.rs:253`).
4. **Puerta** (`paso.rs`, `mod.rs`): `paso::sobre_presupuesto(limite: Presupuesto, gastado: Gasto, tipica: Gasto) -> Option<&'static str>` pura (`"tokens"` o `"tiempo"` si `gastado + tipica > limite`; `None` sin limite); `Gasto { tokens, minutos }` en `paso.rs`. Solo en el brazo `Paso::Reservar(id)` (`mod.rs:470-475`), antes de anotar `empezada`. Si para: `self.parar("presupuesto-de-lote", …)` con `tarea= excede= gastado= tipica= presupuesto=`, sin `apartar_o_parar` (ni aparta ni anota `parada`, D-d5); `que_progreso` borra el progreso. Una tarea reservada no se corta (D2).
5. **Lo gastado** (`mod.rs`): `gasto_del_lote(tareas, diario, integradas, ahora) -> (Gasto, Gasto)` pura (estilo `fuera_con_apartadas`, `mod.rs:263`). Tokens: suma de las 3 fases de `metricas::fila` (`metricas/fila.rs:93`) sobre las tareas de `Diario::tareas` (`Documento::Formato2`, `informes = &[]`). Minutos: `(ahora - lanzado_en) / 60`. Tipica: mediana (`estimacion::mediana`) de los tokens de las integradas con dato y de `integrada - empezada` en el diario; sin integradas, 0 (D-d2). Sumas con `saturating_add`.
6. Documentacion del modulo (`mod.rs:1-56`, la linea 24 cita «presupuesto e informe son de otras partes») con las divergencias D3 y D-d3, y comentario de `Evento.evento` (`diario.rs:32`).

Orden: 1; 2 y 3; 4 y 5; 6. Coste: `fila` solo en `reservar` (≤100 filas en memoria), sin lecturas nuevas de Git ni de estado; nunca `metricas::fuente::filas`.

Divergencia con el esbozo de TASK-087a: ni `Hechos.sin_presupuesto` ni `Paso::Presupuesto` (`Hechos` se construye en 7 sitios y lo recibe `progreso::lote::calcular`); la decision sigue pura en `sobre_presupuesto`.

## Reutilizacion (Regla 4D)

- `metricas::{fila, Fila}` para los tokens del frontmatter (D3); `fuente::filas` no aplica.
- No se extrae aun la lista de `revision/` de `fuente::filas` (`fuente.rs:164-169`): esta parte no usa rondas; toca en la parte e.
- `estimacion::mediana` (`estimar.rs:107`); no hay otra mediana en `lote/` ni `progreso/`.
- `fecha::segundos_de`, `Lote::parar` (`mod.rs:367`), `Lote::anotar` (`mod.rs:554`), `Anotar`, `que_progreso` sin cambios.
- `Diario::pr_final`/`parada_pendiente` (`diario.rs:160-177`) como patron de `presupuesto()`.
- Tests: `bucle`, `pedido`, `Fixture::publicado`, `Ci.integradas` y el patron de operacion de prueba `SinIntegrada` (`tests/lote.rs:768-786`) para `ConTokens(id, n)`.
- Nuevo: `Presupuesto`, `Gasto`, `sobre_presupuesto`, `gasto_del_lote` (no hay tipos de limite/gasto ni comparacion; `metricas::agregado` agrupa por version).

## Lo que el rol no cubrio

- C1: `presupuesto` corrupto o cifras enormes (se propone `saturating_add`, no revisado como riesgo).
- C2: «tarea tipica» por tarea o por ronda es regla de dominio; aqui por tarea (D2) y 0 sin integradas (D-d2).
- C3: si el tiempo desde `lanzado` descuenta paradas (hoy calendario).
- Solo arquitectura; sin roles de riesgos, testing ni dominio.

## Riesgos aceptados y que los contiene

- **Los tokens del frontmatter casi nunca estan** (arquitectura): ningun codigo de `tc2` escribe `tokens_*` (grep: solo se leen en `metricas/fila.rs`); `--presupuesto-tokens` solo para con lo anotado. Lo contiene `--presupuesto-tiempo` y queda dicho en la doc y en el Resultado.
- **Divergencia con la decision 9 del ADR F1-16** (arquitectura, D3): anotada (D-d4).
- **Compatibilidad hacia delante** (arquitectura): un `tc2` anterior falla cerrado (`diario-ilegible`); sin presupuesto el diario es identico al de hoy (`presupuesto_en_lanzado_y_compat`).
- **Ampliacion que no se ve en la misma llamada** (arquitectura): combinacion del paso 3 y la mitad reanudada del test de integracion.
- **Presupuesto por tarea, no por ronda** (arquitectura, D2).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- **C1** (2 nuevos y 1 ampliado): `diario::tests::presupuesto_en_lanzado_y_compat` (ida y vuelta, diario sin presupuesto sin claves `tokens`/`minutos`, diario viejo literal se lee, `presupuesto()` toma el ultimo de cada campo; mut.: sin `skip_serializing_if`, primer evento, `tokens: u64`); `diario::tests::anotar_presupuesto_ampliado` (2000 y 3000 dejan dos eventos, repetir converge; mut.: `clave()` sin `tokens`/`minutos`); ampliar `pedido_y_guarda_de_persona` con los flags y `presupuesto-invalido` (mut.: cruzar tokens y tiempo, aceptar 0 o no numerico).
- **C2** (2): `paso::tests::sobre_presupuesto` (mas que el limite para, igual no, sin limite no, dimension correcta; mut.: `>=`, sin sumar la tipica, solo tokens); `tests/lote.rs::presupuesto_para_y_reanuda_ampliado` (`--presupuesto-tokens 1500`, TASK-001 integrada y `ConTokens("TASK-001", 1000)` → `presupuesto-de-lote tarea=TASK-002 excede=tokens`, sin `apartada`/`parada`/`empezada` de TASK-002 ni `base:`; con `--reanudar --presupuesto-tokens 3000` un solo `presupuesto` y llega a `final`; mut.: puerta en `Paso::Tarea` o tras `empezada`, parar por `apartar_o_parar`, decidir sin lo recien anotado) — la segunda mitad es recortable.
- **C3** (1): `mod.rs::tests::gasto_del_lote` (suma las 3 fases de las tareas del lote e ignora una que no entro; 10 minutos con `lanzado` 600 s antes; tipica = mediana de las integradas; mut.: solo `tokens_implementacion`, contar una de fuera, tiempo desde la primera `empezada`).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas con la opcion recomendada (consigna de Carlos para la cadena):
- D-d1: `--presupuesto-*` sin `--reanudar` con cifras distintas para con `presupuesto-sin-reanudar`; mismas cifras, nada; se acepta subir o bajar.
- D-d2: sin integradas, la tarea tipica es 0.
- D-d3: `--presupuesto-tiempo` en minutos (divergencia con `H` del ADR F1-16:508-509, anotada).
- D-d4: las divergencias D3 y D-d3 se anotan en la doc de `lote/mod.rs` y en el Resultado, sin editar el ADR.
- D-d5: `presupuesto-de-lote` no anota `parada` (se vuelve a detectar en cada llamada); el informe de la parte e no la lista entre las paradas.
