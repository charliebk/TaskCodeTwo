# Plan — TASK-066b: recorrido, fases de altas, toma y tablero (parte b de TASK-066)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 45 min (de la rama abierta al cierre con merge; senales: 1 fichero nuevo `crates/tc2/tests/equipo.rs` y 3 tocados poco (`comun/remoto.rs`, `comun/mod.rs`, `tablero.rs`); 1 capa (tests); 3 criterios; 0 codigo de produccion)

- **Se crea** `crates/tc2/tests/equipo.rs` con un unico `#[test] fn recorrido_de_tres_personas()` (recorrido acumulado, decision del plan de TASK-066a; la parte c lo extiende). Estructura local `Equipo { f, bare, personas: [(login, PathBuf); 3] }` con `fase_altas()`, `fase_toma(id)` y `tablero_igual(fase)` (tras cada fase; el nombre de la fase va en cada mensaje de fallo).
- Arranque: `Fixture::en_target("equipo")` + `f.equipo(&Preparar { personas: PERSONAS, ..Default::default() }, [(1002, "beto"), (1003, "carla")])` con `PERSONAS` local (ana 1001, beto 1002, carla 1003). El arnes no hace `fetch` nunca.
- **Fase altas**: `a_la_vez`, ana, beto y carla lanzan `tc2 new` a la vez; dos con «Mismo titulo», la tercera con un titulo que no se parezca; `agotada` (5) se relanza como en `alta.rs`.
- **Fase toma**: `a_la_vez`, los tres lanzan `tc2 start <id>` sobre la tarea del titulo unico.
- **Senal de CAS** (verificado en codigo): `new ok` ya trae `intentos=N` (`estado/transaccion.rs:540`, `lib.rs:895-937`); `agotada` sale con 5. `start` no da ninguna senal (`toma/mod.rs:128-131`, `210`, `309-327`). Por eso el ssh falso apunta cada `receive-pack` en un registro y espera 1 s antes de servirlo, para que los pushes se solapen y quien llega tarde vea la ref movida y reintente. Evidencia: en altas, mas de 3 pushes y algun `intentos>=2` o algun 5; en toma, 2 o mas pushes en la fase.
- **Se extiende** `comun/remoto.rs`: el guion de `entorno_ssh` se saca a un constructor privado `guion_ssh(antes_de_publicar: &str)`; sobre el, `entorno_ssh()` (sin cambio) y `pub fn entorno_ssh_con_registro(&self, registro: &Path)`.
- **Se mueve** `sin_hora` de `tests/tablero.rs` a `tests/comun/mod.rs`, junto a `es_hora`; `tablero.rs` usa `comun::sin_hora`.
- **`tablero_igual(fase)`**: por persona, `board --json --sin-plataforma`, `status --json` y `roadmap --json`; codigo 0, `sin_hora(stdout)` igual en los tres clones y `claves.commit == f.punta(&bare)[..12]`.
- **Orden**: 1) mover `sin_hora` (`--test tablero` verde); 2) `guion_ssh` + `entorno_ssh_con_registro` (`--test toma --test frescura` verde); 3) `equipo.rs`: altas, tablero, toma, tablero.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- **Tal cual**: `comun::a_la_vez`, `Fixture::equipo`, `Preparar`, `Fixture::clon_de`, `identificar`, `Fixture::en_target`, `Fixture::punta`, `Fixture::publicado`, `Fixture::ficheros_estado`, `comun::{lanzar, correr, texto, valor, volcado}`.
- **Se extiende**: `Fixture::entorno_ssh` (extraer `guion_ssh` para no copiar el guion `sh -c` del transporte falso).
- **Se mueve**: `sin_hora` (`tablero.rs`, privada) a `comun/mod.rs`; `equipo.rs` es su segundo usuario.
- **Nuevo**: `entorno_ssh_con_registro` (nada observa hoy los intentos de publicar; `hook_que_deniega` es un hook del bare y el non-fast-forward lo rechaza el cliente antes); `PERSONAS` local de tres (se sube a `comun` si la parte c o d la necesitan fuera); `Equipo` y `tablero_igual` locales (`tablero::dos_clones_dan_lo_mismo` compara 2 clones sobre estado fijo y en parte por biblioteca).
- **No se duplica**: `toma.rs` C1 (rama y worktree solo en el ganador), `alta.rs` (IDs consecutivos, historia lineal, ROADMAP, `parecidas=`), `frescura.rs` C1 (ver lo publicado sin `fetch` clave por clave). `equipo.rs` solo aserta el criterio.

## Lo que el rol no cubrio

- Criterio 1: si «Mismo titulo» y el titulo distinto pueden dar un `parecidas=` falso con la tercera; que pasa si las tres agotan los reintentos.
- Criterio 2: «rechazo de CAS» se lee como «push rechazado porque la ref del remoto se movio»; un `rechazada motivo=tomada` del sondeo previo no cuenta. Si 1 s basta en la CI de Windows y macOS.
- Criterio 3: que `board --sin-plataforma` cuente como `board`; claves legitimamente propias de cada persona (`ya-no-tuyas`, que aparece en la parte c).
- General: un fallo en altas tapa las fases siguientes.

## Riesgos aceptados y que los contiene

- Rojo sin fallo de producto si en una ejecucion no se solapan los pushes: lo contiene la espera de 1 s en `receive-pack`; el mensaje de fallo da el registro y las lineas de las tres personas. Sin reintentos automaticos ni `#[ignore]` (decision de Carlos).
- La espera del ssh falso cambia tiempos frente a la plataforma real: solo retrasa al servidor; el CAS lo hace el binario. La parte d lo contrasta en real.
- `sleep 1` y `echo >>` en el `sh` de Git for Windows: lo contiene el paso 2 del orden.
- Recorrido acumulado: cada fase lleva su nombre en los mensajes.
- Sin verificar: que `start` con identidad en cache exija la persona en `personas.yml` (por eso tres personas); que el `start` ganador haga exactamente un `receive-pack` (comprobar con un `start` suelto con registro antes de la fase).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

1 `#[test]` nuevo, `equipo::recorrido_de_tres_personas`, **PESADO** (unos 24 procesos `tc2` y esperas, del orden de 30 s); cubre los tres criterios como fases asertadas por separado. `cargo test -p tc2 --test equipo`.

- **C1 → fase altas** (1, dentro del recorrido): 3 IDs distintos en las carpetas `TASK-*` del bare y 3 `rama:` distintas (la `rama=` de cada `new`); una sola linea con `parecidas=` y su stderr con `(duplicado)`; mas de 3 `receive-pack` y algun `intentos>=2` o algun 5. Mutaciones: tratar el `Rechazada` del push como `Hecho` (`transaccion.rs:451`); no recalcular `parecidas` en el reintento; lanzar con `entorno_ssh()` (0 pushes registrados).
- **C2 → fase toma** (1): exactamente 1 `start ok` y 2 `start rechazada` con `motivo=tomada` y `asignado=<ganador>`; `asignado_a` del bare del ganador; 2 o mas `receive-pack` en la fase. Mutaciones: `Tomar::aplicar` no rechaza una tarea ajena (dos `ok`); `rechazo_de_toma` sin `asignado`; quitar el `sleep` o usar `entorno_ssh()` (la guarda de evidencia lo detecta).
- **C3 → `tablero_igual` tras altas y tras toma** (1 comparador, 2 llamadas): `board --json --sin-plataforma`, `status --json` y `roadmap --json` con codigo 0 y `sin_hora(stdout)` igual en ana, beto y carla; `claves.commit == f.punta(&bare)[..12]`; ningun `fetch` del arnes. Mutaciones: leer la rama de estado local sin traer `origin`; quitar `sin_hora` de la comparacion.

## Lo que necesita decision de una persona

Decisiones tomadas por Carlos el 2026-12-12 (fase de diseno):
- Senal de CAS para `start`: **desde el arnes**. El ssh falso registra cada `receive-pack` y espera 1 s antes de servirlo; mas `intentos=` de `new`. No se cambia el contrato de `start` (anadir `intentos=` seria tarea aparte).
- Decididas por quien orquesta, en linea con lo anterior: no se repite la fase hasta ver CAS (disfrazaria un rojo); `board` = `board --json --sin-plataforma`, como en `tablero.rs` y `frescura.rs`.
- Aviso para la parte c: `tablero_igual` compara el stdout entero; tras abandono y reasignacion, `ya-no-tuyas` sera distinto en el clon de ana; la parte c decide si lo excluye.
