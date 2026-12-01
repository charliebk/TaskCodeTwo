## Enfoque

`Pausar` lleva un `Option<Coste>` con lo medido como **cifra acumulada absoluta por fuente** (`sesion:<id>`, fase y desglose). En `aplicar`, sobre el estado fresco, se resta lo que ya suman en `## Coste` las filas de esa fuente y fase y solo se anade la diferencia (fila `dif:` si ya habia, como TASK-065 de la 0.16), junto con `tokens_<fase>`. Diferencia ≤0: no se escribe nada. Repetir la pausa o re-ejecutar la pendiente es idempotente sin clave nueva. La cifra sale de la transcripcion (`--sesion <id>`), no de `--tokens`.

## Piezas y limites

- `tarea/cuerpo.rs` — se extiende: se saca de `anadir_transicion` (`cuerpo.rs:187`) un `anadir_fila(titulo, cabecera, fila)` privado para que Transiciones y Coste usen el mismo algoritmo (como `anadirFilaATabla` de TASK-160c en la 0.16). `Cuerpo::costes()` como lector unico y se migra `estimacion/real.rs:142` a el (precedente 4D-59).
- `tarea/coste.rs` — nuevo, puro: `FilaCoste`, la cabecera de 11 columnas de la 0.16 (`coste-registro.ts:77`, misma tabla en taskctl y tc2) y `Coste::aplicar_a(&mut Tarea, &mut Cuerpo) -> bool` (resta lo anotado, escribe la fila y suma `tokens_<fase>`). Hoy no la escribe nadie (grep).
- `transcripcion.rs` (raiz del crate) — nuevo: tc2 no lee transcripciones (grep `jsonl|transcripci|input_tokens` en `src/`: 0). Port minimo de `sumarUsoTranscripcion` (`coste-transcripcion.ts:137`): `usage` por `message.id` (gana la ultima aparicion) con filtro `incluir` inyectado. `lecturas` va como `-` (sin portar `esComandoBashDeLectura`). TASK-059 la reutilizara.
- `ciclo/operacion.rs` `Pausar` — se extiende con `con_coste(Coste)`, igual que `con_retomada`. Los campos medidos viajan en la anotacion (`pausa|…|<instante>|<commit>|<nota>|<fuente>|<fase>|<e>|<cw>|<cr>|<s>`): la re-ejecucion no relee el disco. La rama «ya en pausa» (`operacion.rs:262`) tambien aplica la diferencia, con `reescribir` y sin fila de transicion.
- `ciclo/mod.rs` — se extiende: `orden_pausa` acepta `--sesion <id>` opcional (sin el, como hasta ahora); `paso_pausa` lee la transcripcion antes de la transaccion, como `guardar_trabajo`; `paso_reanudar` anade `coste=` (suma de `tokens_*`) junto a `fase=` y `nota=` (`mod.rs:529`). `Entorno` necesita una costura con el directorio de configuracion de Claude para los tests.
- Frontera con TASK-059 (F8-2): 172b no toca columnas ni fases (diseno, implementacion, revision), no anade carril, verificacion ni Git y no escribe presupuesto; solo deja el escritor y el lector de transcripcion que 059 necesita. Efecto a anotar: `lote --presupuesto-tokens` (`lote/mod.rs:57-63`) empieza a ver cifras.

## Orden de construccion

1. Extraer `anadir_fila` de `anadir_transicion` (sin cambio de comportamiento), `Cuerpo::costes()` y migrar `real.rs:142`.
2. `tarea/coste.rs` con la resta (`aplicar_a`), pura.
3. `transcripcion.rs`: parse puro y localizacion del `.jsonl` de la sesion.
4. `Pausar::con_coste`, anotacion ampliada y `desde_anotacion`.
5. `--sesion` en `orden_pausa`/`paso_pausa` y `coste=` en `paso_reanudar`.

## Alternativa descartada

- `RegistrarCoste` como `impl Operacion` propia compuesta con `Pausar`: `transaccion` admite una sola `&dyn Operacion` (`estado/transaccion.rs:94`); exigiria dos transacciones (sin atomicidad) o un compositor generico para un solo uso (Diluvio). El ADR F1-17 punto 9 pide la escritura dentro de la transaccion y lo cumple un valor que aplica `Pausar`.
- `--tokens N` como fuente: una fila `manual` no tiene id con el que restar (la 0.16 no la deduplica, `coste-registro.ts:339`) y es una cifra estimada, contraria al ADR de fidelidad. Posible ampliacion futura con `fuente: manual`.

## Desacuerdos previstos

- Dominio: el objetivo dice «operacion `RegistrarCoste`» y no se crea un `impl Operacion`; lo que exige el ADR es la escritura dentro de la transaccion.
- Riesgos: si piden `--tokens` de reserva sin transcripcion, la pausa no se bloquea; sin transcripcion falla solo el coste, con `motivo` y sin cifra inventada.
- Dominio: que fase recibe el coste y que lineas cuentan (en la 0.16, ventanas start→review, `gitBranch` y `cwd`, `coste-automatico.ts:6-18`); el filtro se inyecta.

## Suposiciones no verificadas

- La fase sale del estado de la tarea (en-diseno→diseno, en-curso→implementacion, en-revision→revision).
- Que quien llama conoce el id de sesion (¿variable de entorno de Claude Code?).
- Que la transcripcion esta en `<config>/projects/*/<sesion>.jsonl` (mirar `fs/coste-automatico.ts` del plugin).
- Que una fila con `lecturas` = `-` no rompe la lectura de la 0.16 (`leerNumero` admite `-`, `coste-registro.ts:110`; `conDesglose` exige los 4 campos de `usage`, `:264`): leido, no ejecutado.
- Que cabe en 60 min con el port minimo del lector; si no, separar `transcripcion.rs`.

Base (leido, no ejecutado): `crates/tc2/src/tarea/cuerpo.rs`, `ciclo/{operacion,mod}.rs`, `estado/transaccion.rs`, `estimacion/real.rs`, `lote/mod.rs`, `docs/adr/F1-17-progreso-y-estimacion.md`; plugin `src/core/{coste-registro,coste-automatico,coste-transcripcion}.ts`, `src/commands/registrar-coste.ts`.
