# Informe de revision — TASK-212d (ronda 1)

- Commit revisado: 90cba37b452baef9ec9b396b6a5645ef62132e50
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio en a8f0991c; codigo de 90cba37b)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | aceptado | crates/tc2/src/estado/transaccion.rs:369 | implementacion |
| H2 | MENOR | aceptado | crates/tc2/src/migrar/recuperar.rs:333 | implementacion |
| H3 | MENOR | aceptado | crates/tc2/src/migrar/recuperar.rs:286 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Comprobado: nada fuera de `legado:` cambia, no se pisan claves existentes, la ref movida aborta y la base equivocada no escribe.

### H1 — El aborto estricto del reintento no tiene test

Mutacion `&& n == 1 && base.as_deref() != Some(esperada.as_str())` en la guarda `exacta` de `intento`: `cargo test -p tc2 --test actualizar_proyecto recuperar` da 3 de 3 en verde. El test de dos clones aborta en el primer intento; ninguno provoca un push rechazado con `exacta`. Riesgo bajo (mismo codigo en todos los intentos). Declarado en «Pendiente». Cierre sugerido: hook `pre-push` en el bare que mueva la ref una vez, o dejarlo anotado.

### H2 — `--simular --desde` con el remoto inalcanzable sale `ok` sobre la punta obsoleta

Test temporal (retirado) con `sin_legado_publicado` y `git remote set-url origin C:/no/existe/nada.git`: `actualizar --simular --desde <base>` sale 0 con `actualizar ok recuperacion=si ... simulado=si plan=...`, sin `remoto=` ni stderr. `estado::leer_fresco` degrada a la lectura obsoleta y `evaluar` descarta la `Frescura` (`.map(|(v, _)| v)`). `--plan` con ese hash sale `denegada motivo=remoto-no-existe` (codigo 8) y no escribe. Cierre sugerido: propagar `remoto=`/frescura o rechazar la simulacion si el fetch falla.

### H3 — `es_base` sin test del caso segundo padre

Mutacion `padres.split(' ').next() == Some(base)` a `.any(|p| p == base)`: los 3 tests de recuperacion siguen en verde. El codigo actual (solo primer padre) es correcto; falta la asercion negativa.

Observaciones sin hallazgo: la parada no UTF-8 por U+FFFD (falso positivo seguro); `INFORME_SIN_MIGRACION` solo nombra el trailer aunque para la recuperacion tambien vale el padre del commit de formato 2; `--simular --desde` escribe `refs/remotes` aunque `docs/referencia*.md` dice «sin tocar nada» (desviacion declarada).

### Reproduccion

- `cargo test -p tc2 --test actualizar_proyecto recuperar`: 3 de 3 en verde.
- `cargo test -p tc2 --lib -- recuperar anadir_legado deshacer_excluyente estado::transaccion`: 10 de 10 en verde.
- Sin suite entera ni clippy.

Resolucion: H1, H2 y H3 aceptados (ciclo corto, ninguno trivial). H1: mismo codigo en todos los intentos, declarado en «Pendiente» del Resultado. H2: `--plan` con ese hash se deniega con `remoto-no-existe` y no escribe; propagar la frescura a `--simular` se anota para TASK-215, que ensaya en una copia con remoto local. H3: el codigo actual (solo primer padre) cumple la decision 3; falta solo la asercion negativa.

## Regla 4D

- Duplicacion: cumple (`Origen`/`origen`, `claves`, `plan_distinto` y `al_legado` son falsas alarmas; `origen()` y `plan_distinto` ya unificados; `DESDE_NO_ES_COMMIT` con un solo uso)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `migrar/recuperar.rs`, `migrar.rs`, `estado/transaccion.rs`, `estado/lectura.rs`, `migrar/informe.rs`, `historia.rs`, `aplicar.rs`, `tarea/modelo.rs`, `i18n/catalogo/{actualizar,estado}.rs` y `tests/actualizar_proyecto.rs`: contraste con criterios y reutilizacion 4D.
