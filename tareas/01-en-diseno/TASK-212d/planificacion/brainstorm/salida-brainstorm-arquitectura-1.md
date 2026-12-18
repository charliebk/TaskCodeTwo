# Brainstorm — TASK-212d, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a0329ab84b3a6a926

## Enfoque
Nuevo `migrar/recuperar.rs` con una `Operacion RecuperarLegado` que pasa por `estado::transaccion` (precedente: `toma/operacion.rs`). Calcula lo que falta con la misma regla que la conversión (`legado::de_v1`) y lo fusiona en el `Tarea.legado` leído. Lo despacha `orden` cuando lleva `--desde` con `--simular`/`--plan` sobre un proyecto `ya_migrado`, y lo hace antes de `planificar_orden`/`preparar_aplicacion`. El origen se lee una vez fuera de la transacción. El destino se relee en cada intento y se aborta si ya no es lo planificado.

## Piezas y limites
- `migrar/recuperar.rs` — se crea nueva. Lo más parecido es `aplicar::ejecutar`, que no vale porque escribe la historia de migración y el ADR F1-12 prohíbe volver a ejecutarla. `informe::campos` tampoco vale: compara contra el commit de formato 2 y no la punta, y solo verifica, no genera. Contiene una función pura `por_anadir(origen: &[(id, estado, Vec<(clave, crudo)>)], estado: &dyn Estado) -> Vec<Adicion>` y la op.
- `RecuperarLegado: Operacion` (`estado/transaccion.rs:94`) — se implementa el trait que ya existe. `exige_red()=true`, así que nunca queda pendiente y el catálogo devuelve `None` para su anotación; `roadmap: None`. `aplicar` vuelve a calcular `por_anadir` sobre el estado recibido (el trait obliga a «decidir solo a partir del estado que recibe») y devuelve `Fallo::rechazada("ref-cambiada")` si el resultado no es igual a lo planificado. Así el reintento de F1-2 se convierte en aborto sin tocar `transaccion`.
- `Tarea` (`tarea/modelo.rs:447`, `legado` hoy es privado con solo el getter `:787`) — se extiende con un único método de fusión, `anadir_legado(&mut self, &[(String,String)]) -> usize`, que añade solo las claves ausentes. Después `escribir(&cuerpo)` y `Tarea::leer` como relectura. La fusión vive en el dueño del campo, no en `migrar/`.
- `legado::de_v1` (`migrar/legado.rs:390`, «el único sitio que lo decide») y `tareas_016` (`migrar.rs:293`) — se reutilizan para el origen. No se escribe una lista nueva de claves recuperables.
- `informe::evaluar` (`informe.rs:268-285`) — se extiende extrayendo su prefijo a `origen(g, principal, desde) -> (base, Vec<Tarea016>, Option<String>)`: resolver `--desde` (`DESDE_NO_ES_COMMIT`), `Vista` y `tareas_016`. Así informe y recuperación no duplican esa lectura. Cada uno conserva su propia parada.
- `migrar.rs` `leer_opciones`/`orden` (`:861`, `:937`) — se extienden: `--desde` pasa a aceptarse con `Simular` y `Plan` (sigue prohibido con `Deshacer`, `--inventario` y `--config`), con uso es/en y `docs/referencia*.md`. Tiene un hash propio, `Recuperacion::hash()` sobre (base, punta leída, adiciones ordenadas), sin meterlo en `Plan` (`:134`), porque el hash de `Plan` es el del marcador de migración y mezclarlos rompería `plan-distinto`.

## Orden de construccion
1. Extraer `origen(...)` de `informe::evaluar` sin cambiar su comportamiento, y añadir `Tarea::anadir_legado` con escribir y releer.
2. La función pura `por_anadir` y `Recuperacion` con su hash.
3. `--simular --desde` sobre un proyecto `ya_migrado`: línea `simulado=si recuperar=si tareas=N claves-anadidas=M plan=<hash>`, y parada `sin-origen` si no hay tareas 0.16. Solo lee.
4. `--plan <hash> --desde`: `RecuperarLegado` por `transaccion` (un commit, push fast-forward, aborto `ref-cambiada`), con la segunda ejecución en 0.
5. El ensayo de Topoplanet (`80a9f67^1`), que no lleva código: cifras en el Resultado.

## Alternativa descartada
- Escribir con `historia::construir` o `aplicar::ejecutar`, añadiendo un commit al modo de migración — no vale: `sin_ramas_previas` lo rechaza, el ADR F1-12 no permite volver a migrar, y ese camino tiene su propio cerrojo (espera 0, `migrar.rs:1109`) además del marcador.
- Comprobar en `aplicar` la ref exacta, añadiendo `fn commit()` al trait `Estado` (`estado/lectura.rs:17`) — no vale: ensancha un trait público que usan todas las operaciones solo para un consumidor. Comparar el contenido leído hace lo mismo con los ficheros que se tocan, sin cambiar la frontera.

## Desacuerdos previstos
- Riesgos — «aborto si la ref cambió». Riesgos querrá la igualdad estricta del SHA guardado (como el `19050dc` de 212a). Mi propuesta es doble. A nivel de plan, el hash incluye la punta, así que si la punta se movió entre `--simular` y `--plan` sale `plan-distinto`. Dentro de la transacción, se aborta si cambian las adiciones o el texto de las tareas que se tocan. Un commit ajeno que no toca esas tareas no aborta. Lo defiendo porque así no hay que cambiar el trait.
- Riesgos — relectura con `Tarea::escribir`. Sostengo la decisión de 212a (fusión en el modelo, escribir y releer), no un injerto de texto en el bloque crudo. Que el cuerpo y las claves desconocidas salgan byte a byte lo tiene que demostrar riesgos o testing.
- Informe (212c) frente a recuperación, en qué cuenta como parada. El informe para solo si faltan tareas y config a la vez; la recuperación para solo con «sin tareas 0.16», como dice el criterio literal. Son dos paradas distintas sobre el mismo `origen()`, no una compartida.

## Suposiciones no verificadas
- Que `Cerrojo::tomar` no es reentrante, y por eso la recuperación no debe pasar por `preparar_aplicacion` antes de `transaccion` (si no, saldría `agotada motivo=cerrojo`). Hay que mirar `estado/cerrojo*`.
- Que, si hay pendientes de otras órdenes, `transaccion` las mete en el mismo commit (`transaccion.rs:364-388`). Eso rompe «un commit solo de recuperación» salvo que se acepte. Hay que confirmarlo con dominio o con Carlos.
- Que en Topoplanet las 2400 claves salen todas de `de_v1` (`revision_codex` y `ultimo_commit_revisado`) y que ninguna tarea trae ya un `legado:`. Hay que mirar la copia en `80a9f67^1`.
- Que `construir_commit_sellado` aguanta 1200 `Cambio` sin lanzar un proceso por blob (es la escalabilidad de la única escritura). Hay que mirar `git/estado.rs`.
- Qué punta lee `--simular`: la local o `refs/remotes/origin` sin fetch. Tiene que ser la misma que usa `transaccion` (la remota tras el fetch), porque si no el hash sale distinto siempre. Hay que mirar `transaccion.rs:342` y `informe::migracion:190`.

Ficheros consultados: `crates/tc2/src/migrar.rs`, `migrar/informe.rs`, `migrar/legado.rs`, `estado/transaccion.rs`, `toma/operacion.rs`, `tarea/modelo.rs`, y los `plan-final.md` y `tarea.md` de TASK-212a y TASK-212c.
