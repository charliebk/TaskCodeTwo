> Nota (TASK-249, parte b de TASK-247): salida reutilizada del brainstorm de la TASK-247, ya troceada. Solo aplica lo de los criterios C2 y C3 (aviso del hook y adenda F1-8); C1 ya esta hecho en la TASK-248.

## Modos de fallo, ordenados por gravedad
- **1. La puerta en `tc2 confiar` no impide que el agente vuelva a confiar: solo le estorba (disfraz).** El almacen es un JSON sin firmar en el perfil de la persona (`<almacen>/<repo.id>.json`), escrito por `escritura::atomica` (`crates/tc2/src/confianza/mod.rs:147-170`), y el agente corre con el mismo usuario. Salidas sin la persona: (a) `cargo run -- confiar verificacion.comando` desde el worktree; (b) un `tc2.exe` anterior; (c) escribir el JSON a mano (la huella es un sha256 publico, `cierre::huella`). No hay puerta de plataforma que respalde nada. Mitigacion: el ADR lo llama «freno al reflejo, no garantia frente a un agente hostil» y lo liga al riesgo abierto A5/RN-06.
- **2. Reutilizar `identidad::resolver` sin mirar que devuelve deja pasar al agente.** Sin terminal, `resolver` devuelve `Ok(Quien::Agente)` (`identidad.rs:635-684`). `approve` se protege porque `Aprobar::nueva` da `None` si no es persona (`plan/mod.rs:323-334`). Mitigacion: exigir `Quien::Persona` y un caso que pruebe el `Ok(Agente)`.
- **3. Hacer visible `cambiado` bloqueando la parada crea un bucle.** El hook cuelga del evento `Stop` de Claude Code, no de un commit (`verificacion/ejecutar.rs:12-18`): «sin bloquear el commit» esta mal nombrado. Mitigacion: mantener el 0 en todo lo que no sea rojo; la visibilidad por otro canal.
- **4. El criterio 2 puede darse por cumplido sin cambiar nada.** Hoy `como_hook` sale con 0 y escribe en stderr `HOOK_NO_SE_EJECUTA` con el motivo `CAMBIADA` (`ejecutar.rs:365-372`; `i18n/catalogo/verificacion.rs:69-87`). El problema es quien lee ese stderr (supuesto: Claude Code no lo ensena fuera del modo detallado). Ademas `CAMBIADA`/`NUNCA_CONFIADA` ordena al agente «ejecuta `tc2 confiar {clave}`». Mitigacion: el mensaje dice «pideselo a la persona»; verificar en una sesion real donde aparece.
- **5. Las confianzas ya escritas por el agente siguen valiendo.** `Entrada` solo guarda huella y ficheros (`mod.rs:315-320`). Mitigacion: decidir en el ADR si se sube `VERSION_ALMACEN` para forzar una reconfianza de persona o se acepta como residuo.
- **6. El vigilante temporal salta la puerta, y no hay que romperlo.** `vigilante.ps1` pone `TC2_TOKEN_PERSONA=(gh auth token)` en una consola con terminal; el log tiene `approve ok` y `confiar ok`. Con una puerta igual que la de `approve` (token, terminal, identidad) sigue funcionando; si pide algo interactivo o firma, `verificar` deja de correr hasta que Carlos vuelva. Mitigacion: citarlo en el ADR como excepcion temporal conocida; nada interactivo mientras dure.
- **7. Pedir identidad hace que `confiar` dependa de red y plataforma.** Con terminal, `resolver` hace fetch de la base y llama a la API; exige `origin` y `personas.yml` (`identidad.rs:643-666`). Hoy `confiar` no necesita red. Un repo sin `origin`, sin personas o sin plataforma no podra confiar nunca y `verificar` morira en silencio. Mitigacion: el ADR decide que pasa sin plataforma; no vale fallar en abierto.

## Estados intermedios y fallos parciales
- Comprobar la identidad antes de calcular el cierre: el rechazo no escribe nada (criterio 1).
- El fetch de `resolver` modifica las referencias remotas aunque `confiar` acabe en rojo.
- Sin red: `sinred`; la persona tampoco puede confiar sin conexion.
- `confiar` del vigilante a la vez que `verificar --hook`: escritura atomica, gana la ultima (no es nuevo).

## Compatibilidad hacia atras
- Consumidores de `confiar` sin terminal: `crates/tc2/tests/comun/verificacion.rs:189-193`, ~18 usos en `tests/verificar.rs` y 2 en `tests/seguridad.rs` (SEG-10/SEG-12). La costura de test debe ser un doble inyectado en el proceso, como en `approve`, nunca algo que el binario de produccion lea del entorno.
- La linea de contrato pasa a `rechazada motivo=identidad rol=persona` (forma de `approve`).
- La CI no usa `confiar` (comprobado en TASK-197).

## Vuelta atras
Codigo y ADR reversibles; el almacen no cambia salvo que se suba `VERSION_ALMACEN`. Sin retorno: lo ya ejecutado confiado por un agente.

## El riesgo que mas me preocupa
El modo 1: el criterio 1 se cumplira y el riesgo 1 de TASK-197 seguira abierto (`cargo run`, el JSON del almacen, la cola del vigilante). Si el ADR dice «solo la persona puede volver a confiar» sin escribir ese limite, la garantia es falsa.

Sin verificar: donde muestra Claude Code el stderr de un hook `Stop` con salida 0; que `is_terminal()` sea verdadero para el vigilante; que no queden `tc2.exe` antiguos en el PATH.

Rutas: `crates/tc2/src/confianza/mod.rs`, `crates/tc2/src/identidad.rs`, `crates/tc2/src/plan/mod.rs`, `crates/tc2/src/plataforma/credenciales.rs`, `crates/tc2/src/verificacion/ejecutar.rs`, `crates/tc2/src/i18n/catalogo/verificacion.rs`, `crates/tc2/tests/comun/verificacion.rs`, `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` (432-463 y 1015-1017).
