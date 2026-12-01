# Plan — TASK-087b: Apartar en cascada (parte b de TASK-087)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 55 min

Senales: lo estimado en la «### Parte b» del troceo de TASK-087; 4 ficheros de `src` (`lote/{paso,planificar,diario,mod}.rs`) y una linea de `progreso/lote.rs`; sin modulo nuevo; dos tests de `tests/lote.rs` cambian de expectativa. Aplica el punto 1 del Enfoque y la D6 del plan de TASK-087 (`tareas/04-terminadas/TASK-087a/planificacion/plan-final.md`); se mantiene la D1a de TASK-086 (un paso por llamada, decision en `paso` pura).

1. **`planificar.rs`: extraer `arrastrar`.** El bucle de `planificar.rs:83-97` pasa a `pub(crate) fn arrastrar(pedidas: &[&Tarea], semilla: &BTreeSet<String>) -> Vec<String>` (dependientes transitivos en el orden de `pedidas`, sin la semilla). `planificar` lo usa con `"depende-de-fuera"`; sin cambio de comportamiento (`solo_entra_lo_admitido` lo vigila).
2. **`paso.rs`: tabla y hechos.** `pub enum Efecto { Apartar(&'static str), Parar }` y `pub fn efecto(motivo) -> Efecto`, lista cerrada con la D6 (`sin-verde`→`verificacion-en-rojo`, `tope-de-rondas`→`tope-con-bloqueantes`, `subida-de-carril`→`carril-subio`, `vuelve-a-plan`→`decide-durante-el-lote`, `interferida-rama` e `interferida-cas` igual; lo demas o desconocido → `Parar`). `Hechos` (`paso.rs:31-43`) gana `apartadas`; `siguiente_paso` (`paso.rs:53`) salta integradas y apartadas y, sin ninguna integrada, devuelve `Paso::NadaQueIntegrar` en vez de `Final`. Se actualizan los comentarios de `paso.rs:8-10` y `mod.rs:21-22` que citan la D3a.
3. **`diario.rs`: evento y escritura en bloque.** `APARTADA = "apartada"` (con `id` y `motivo`: esquema sin cambios); `Diario::apartadas()` e `ids_apartadas()` con un filtro privado compartido con `integradas`/`ids_integradas` (`diario.rs:118-133`). `Anotar` (`diario.rs:246-299`) pasa a `eventos: Vec<Evento>`, en una sola transaccion con la reserva `EMPEZADA` y la deduplicacion por evento.
4. **`mod.rs`: un punto unico de decision.** La rama `Paso::Tarea(id)` (`mod.rs:377`) pasa la linea por `apartar_o_parar(&self, id, linea)`: con `etapa=parar` y `efecto` = `Apartar(m)`, anota en una transaccion `apartada{id, m}` y `apartada{dep, "depende-de-apartada"}` por cada dependiente de `arrastrar`; linea `ok etapa=apartar accion=continuar tarea= motivo=m apartadas=[...]`. Con `Parar`, anota `parada` (sale de `tarea()`, `mod.rs:517-521`, y cubre tambien los `parar` de `integrar()`). Cubre `tras_auto` (`mod.rs:505`) e `integrar()` (`interferida-rama` `mod.rs:541-544`, `interferida-cas` `mod.rs:549-553`). Lo de todo el lote (`nada-que-integrar`, `manifiesto-cambiado`, `lote-con-commits-ajenos`, `rama-de-lote-ajena` en `mod.rs:329-355`, y los `Err` de plataforma) sigue parando. `Paso::NadaQueIntegrar` → `self.parar("nada-que-integrar", ...)`. `final_` (`mod.rs:576-602`) enumera solo las integradas.
5. **Progreso.** `fuera_con_apartadas(fuera, diario) -> Vec<(String, &str)>`, pura, en `mod.rs`; `escribir_progreso` (`mod.rs:408-431`) se la pasa a `progreso::lote::calcular` (firma y formato sin cambios) junto con `Hechos.apartadas`. En `calcular` (`progreso/lote.rs:125-129`), `pendientes` excluye tambien las apartadas.

Coste: `arrastrar` O(N²) con N ≤ 100, como hoy; un apartado = una transaccion; el diario se lee una vez por llamada.

## Reutilizacion (Regla 4D)

- Cierre transitivo: el bucle de `planificar.rs:83-97` extraido a `arrastrar` y compartido (buscado `fn (dependientes|cierre|arrastr)`: no hay otro; un segundo bucle en `mod.rs` seria Duplicacion).
- `paso::tras_auto` (`paso.rs:80-98`) sin cambios; `efecto` clasifica su `TrasAuto::Parar(motivo)` y los motivos de `integrar()`.
- Diario: `Evento::nuevo(..).de(id)` y `motivo`; `apartadas` comparte filtro privado con `integradas`.
- `Anotar` se extiende a varios eventos (sin operacion nueva), por el punto unico `Lote::escribir` (`transaccion_con_roadmap`).
- `Lote::parar`, `progreso::lote::calcular` con su firma actual (`fuera: &[(String, &str)]`, campo `apartadas` y «apartadas N» ya existen).
- Fixtures `tests/lote.rs::{repo, bucle, pedido, trailers}` y `Ci.interferir` (`tests/lote.rs:97-106`) para provocar `interferida-rama`.

Nuevo: `paso::Efecto`/`efecto` (no hay tabla motivo → efecto), `Paso::NadaQueIntegrar` (la comprobacion de `mod.rs:329` es anterior a los hechos y no ve las apartadas) y `fuera_con_apartadas` (nada une `fuera` con las apartadas del diario).

## Lo que el rol no cubrio

- C1: que cada motivo de la D6 sea de tarea y no de entorno es la regla de dominio ya fijada por Carlos en la D6.
- C2: no se enumeran todos los motivos que puede devolver `auto`; cualquiera fuera de la tabla para (lo seguro).
- C3: reanudar un lote parado con apartadas (parte c) e informe con dependientes (parte e) quedan fuera.
- C4: cubierto en la siguiente `reservar`, no en la propia linea `apartar` (ver riesgos).
- Sin roles de riesgos, testing ni dominio.

## Riesgos aceptados y que los contiene

- **Cambio de comportamiento de TASK-086** (arquitectura): `tope-de-rondas` e `interferida-rama` ya no paran el lote; lo contienen la D6 aprobada y la adaptacion de `tests/lote.rs::nunca_integra_en_rojo_ni_sobre_ajeno` (una tarea en rojo → `apartar` y luego `nada-que-integrar`; el bloque del commit ajeno va antes del de `interferida-rama`).
- **Progreso desfasado una llamada tras `apartar`** (arquitectura): la linea dice `accion=continuar` y la llamada siguiente lo reescribe o lo borra (Dc4).
- **`parada` anotada tambien en los `parar` de `integrar()`** (arquitectura): deduplicacion de `Anotar`; la parte c centraliza en `con_parada`.
- **Cascada parcial** (arquitectura): evitada escribiendo todos los eventos en una transaccion (Dc1).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- **C1**: `paso::tests::efecto_de_cada_motivo` (los 6 motivos de la D6 dan `Apartar` con su nombre; mut.: `tope-de-rondas` → Parar o nombre cambiado); `tests/lote.rs::rojo_aparta_con_dependientes_y_sigue` (Uno, Dos que depende de TASK-001, Tres, con `interferir`: `apartada` de TASK-001 con `interferida-rama` y de TASK-002 con `depende-de-apartada`, TASK-003 integrada; mut.: `arrastrar` solo la semilla, o `apartar_o_parar` sin aplicar en `integrar()`).
- **C2**: `paso::tests::lo_del_lote_para` (`entorno-no-responde`, `sin-sha-revisado`, `integrar-en-lote`, `lote-con-commits-ajenos`, `manifiesto-cambiado`, `plataforma` y uno inventado → Parar; mut.: brazo por defecto a Apartar). Adaptacion del bloque de commit ajeno de `nunca_integra...`.
- **C3**: `paso::tests::siguiente_paso_salta_apartadas` (TASK-001 apartada → `Reservar(TASK-002)`; todas apartadas → `NadaQueIntegrar`; una integrada y el resto apartado → `Final`; mut.: `find` sin filtrar, o `None` siempre `Final`); `rojo_aparta_con_dependientes_y_sigue` comprueba un unico PR contra `develop` e `integradas == ["TASK-003"]`; bloque en rojo adaptado: `apartar` y `parar motivo=nada-que-integrar` sin PR (mut.: `NadaQueIntegrar` → `final_`).
- **C4**: `mod.rs::tests::progreso_con_apartadas` (`fuera_con_apartadas` une `fuera` y apartadas con su motivo; mut.: solo `plan.fuera`); `progreso::lote::tests::faltan_sin_apartadas` (una apartada no cuenta en `faltan` ni es `actual`; mut.: `pendientes` filtra solo integradas).

Adaptacion mecanica: `paso::tests::tabla_siguiente_paso` gana `apartadas: &[]`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

D6 ya decidida por Carlos en TASK-087. Decididas con la opcion recomendada (consigna de Carlos para la cadena):
- Dc1 (a): `Anotar` con `eventos: Vec<Evento>`, la cascada en una sola transaccion.
- Dc2 (a): la escritura de `parada` pasa al punto unico `apartar_o_parar` (cubre tambien `integrar()`).
- Dc3 (a): el cuerpo provisional del PR final enumera solo las integradas.
- Dc4 (a): se acepta que el progreso tarde una llamada en reflejar una apartada.
