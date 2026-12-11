# Plan — TASK-064b: historia, transaccion y vuelta atras (parte b de TASK-064)

(Lo consolida el agente unificador a partir de 2 roles de brainstorm
lanzados en paralelo: arquitectura, riesgos. Se lanzan 2 porque la heuristica da complejidad media
(migracion +2, 1 dependencia +1, 6 criterios +1). Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 210 min (de la rama abierta al cierre con merge; senales: 2 ficheros nuevos y 5 extendidos, 3 capas git/estado/migrar, 6 criterios, 5 pruebas con git real; estimacion del unificador)
- Se extienden (arquitectura): `formato2::plana_016` a `Result`; el puerto con `Subtree`, `Switch` y `borrar_rama(RamaPropia)`; `transaccion::adelantar` a `pub(crate)`; `migrar.rs` con `--plan <hash>`.
- Se crean (arquitectura): `migrar/historia.rs` (split, aplanado y formato 2 con `commit-tree` sobre indice temporal, sin mover refs) y `migrar/aplicar.rs` (marcador, ramas, `switch`, montaje, diario de deshacer).
- Orden (arquitectura): plana_016, puerto, adelantar e historia, aplicar, despacho. Pasa de 60 min: troceo abajo.

## Troceo

### Parte a: config plana 0.16 y puerto estrecho (unos 50 min)
- Criterio 6 entero; `Subtree`, `Switch` y `borrar_rama(RamaPropia)` con sus formas rechazadas probadas; `desinstalar` pasa a `borrar_rama(Estado, ..)`.
### Parte b: historia de la rama de estado (unos 60 min)
- `historia.rs` y `adelantar` `pub(crate)`: split, aplanado con `Migrado-desde`, formato 2 y rama `actualizar/formato-2` en un repo real, sin `switch` ni montaje.
### Parte c: transaccion, vuelta atras y reanudacion (unos 100 min)
- `aplicar.rs` y despacho: criterios 1, 3, 4, 5 y el resto del 2. No arranca sin cerrar las decisiones de abajo.

## Reutilizacion (Regla 4D)

- `Git::borrar_rama_de_estado` — `git/puerto.rs:484` — se generaliza a `borrar_rama(RamaPropia)` (arquitectura). Hueco 4D: solo se nombra la llamada de `desinstalar`; hay que listar todos los usos.
- `transaccion::adelantar` — `estado/transaccion.rs:597` — avance fast-forward de `taskcodetwo/tareas`; copiarla seria duplicacion 4D (arquitectura).
- Escritura por lotes de TASK-127, `localizar_principal`/`misma_ruta` y `estado::montaje::montar` — se reutilizan (arquitectura). Hueco 4D: si `montar` recibe el cerrojo (riesgos), hay que nombrar todas sus llamadas.
- Nuevo: `historia.rs` y `aplicar.rs`, y la funcion compartida de ruta del marcador — no hay transaccion de migracion previa (arquitectura). Suposicion no verificada: que no exista ya un ayudante de «dir comun».

## Desacuerdos entre roles, y como se resuelven

- Montaje — arquitectura: `montar` tal cual, supone `Previsto::Local` / riesgos: `montar` toma el `Cerrojo` y devuelve `Informe`, no `Result` (`montaje.rs:166-210`) — gana riesgos — trae cita de codigo y arquitectura trae una suposicion: `aplicar` tiene el cerrojo de principio a fin, se lo pasa a `montar`, y todo lo que no sea `es_exito()` lanza la vuelta atras.
- Rama de estado que ya existia — arquitectura: la vuelta atras «borra las dos ramas» / riesgos: solo se borra lo ausente y lo que existia vuelve a su SHA (`migrar.rs:312-322`) — gana riesgos dentro del proceso — el diario de arquitectura ya apila solo lo hecho, asi que apila «volver a SHA X» en vez de «borrar». La persistencia tras una caida va a decision.
- Diario de deshacer — arquitectura: en memoria, y el marcador solo guarda rama y SHA previos (ADR F1-12 §4) / riesgos: el marcador anota el SHA previo de cada ref y la linea de `.git/info/exclude` — sin ganador: va a decision (cambia un ADR).
- Marcador no reanudable — riesgos: lanza la vuelta atras al entrar, no un 3 / arquitectura: no lo trata, y el criterio 1 da 3 — sin ganador: va a decision junto a la contradiccion de los criterios 1 y 4.
- Worktree enlazado — arquitectura: se comprueba en `aplicar` / riesgos: tiene que rechazarse antes de `planificar`, que redirige al principal (`migrar.rs:409`) — gana riesgos — si se comprueba despues, la redireccion puede tapar la condicion. Lo fija un test.
- Formato 2 sobre la rama actual — riesgos lo teme / arquitectura ya lo hace con `commit-tree` sobre la base, en rama aparte — gana arquitectura, y el miedo se disuelve. Se suma lo de riesgos: antes del `Switch`, si HEAD no es el SHA del marcador, se aborta.
- Codigos 4 y 5 — arquitectura: en `contrato.rs:61-69` el 4 es `Sinred` y el 5 `Agotada`, y el 5 del hueco lo fija el ADR (l.504) / riesgos: no lo trata — va a decision.

## Riesgos aceptados y que los contiene

- Vuelta atras que deshace commits ajenos (la 0.16 no respeta el `Cerrojo`, 647 s de split) — riesgos — nunca hay reset: solo `Switch` al nombre, y se aborta si HEAD se movio.
- `/tareas/` se queda en `.git/info/exclude` tras la vuelta atras — riesgos — la vuelta atras la quita si la anadio la migracion. Sin cubrir por el criterio 3.
- `worktree remove --force` pierde ediciones; sin `--force` se atasca — riesgos — sin contener: lo decide la persona en la parte c.
- `.git/taskcodetwo/actualizar/` se borra antes de terminar la vuelta atras — riesgos — es el ultimo paso del diario.
- Cache de `git subtree` sin borrar — arquitectura (el ADR l.420 manda borrarla) — entra en el diario. Sin cubrir por el criterio 3.
- Suposicion no verificada: `git subtree` en Git para Windows, en la CI, en Fedora/RHEL y en Alpine (alli es un paquete aparte) — arquitectura y riesgos — mirarlo en la parte b, antes de escribir historia.
- Suposicion no verificada: la escritura por lotes de TASK-127 sin `Contexto`, y la rama previa nunca HEAD suelto — arquitectura — leer TASK-127 y probar el HEAD suelto como precondicion.
- Suposicion no verificada: ficheros sin seguimiento en `tareas/` tras el `Switch` dan `Ocupada` — riesgos (arquitectura supone `Local`) — test en la parte c.
- Suposicion no verificada: una migracion previa de un companero no se detecta (`estado_real` no mira `refs/remotes/origin/...`), y `tarea.md` bloqueado en Windows — riesgos — fuera del enunciado; se anota.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; pesado = repo git real en temporal):
- C1 (3 tests, 1 pesado: arbol sucio) — `--plan` distinto da 3, hueco da 5, precondiciones dan 4 (tabla) y no se escribe nada — mutacion: comparar el hash despues de escribir el marcador — riesgos y enunciado.
- C2 (1 pesado) — refs y commits en orden, rama huerfana, aplanado solo con renombres y `Migrado-desde`, montaje hecho — mutacion: quitar el trailer o usar `git mv` — arquitectura.
- C3 (2 pesados) — fallo inyectado en cada paso: 0 refs nuevas, status limpio, mismo plan; con `taskcodetwo/tareas` previa, vuelve a su SHA — mutacion: borrar siempre las dos ramas — riesgos.
- C4 (1 o 2 pesados, segun decision) — reanudar no duplica commits; el marcador no reanudable hace lo que se decida — mutacion: incluir `estado_real` en el hash — riesgos.
- C5 (1 pesado) — `rechazada motivo=worktree-enlazado` desde worktree enlazado — mutacion: mover la comprobacion despues de `planificar` — riesgos.
- C6 (2 ligeros) — N-1 a N-4 dan error o se aceptan como la 0.16; `+5`, `["a\"b", c]` y dos espacios antes de `#` — mutacion: no quitar el BOM — enunciado.
- Objetivo, sin criterio (1 ligero) — el puerto rechaza `subtree` y `switch` fuera de forma (`-c`, `-f`, otro `-P`) — mutacion: aceptar `-C` — arquitectura.

## Lo que necesita decision de una persona

- Contradiccion de los criterios 1 y 4 (riesgos, comprobado en codigo: `estado_real` entra en el hash, `migrar.rs:456`) — recomendada: calcular el hash sin `estado_real` y comparar aparte que el marcador cumpla la condicion de reanudar. La alternativa (que reanudar pida un `--plan` nuevo) cambia el criterio.
- Codigos 4 y 5 frente a `contrato.rs:61-69` (arquitectura) — recomendada: anadir codigos propios para precondicion y hueco en `contrato.rs` y corregir el criterio 1, porque reusar `Sinred` y `Agotada` con otro sentido es Disfraz 4D. Mantener 4 y 5 solo si el ADR (l.504) obliga y se documenta.
- Marcador persistente frente a diario en memoria (riesgos y arquitectura; ADR F1-12 §4) — recomendada: el marcador guarda «ausente o SHA» de `taskcodetwo/tareas` y la anotacion de `exclude`, y el marcador no reanudable lanza la vuelta atras (riesgos). Cambia el ADR, y eso no lo decide este rol.
- `worktree remove` con o sin `--force` en la vuelta atras, y aprobar el plan y el troceo a/b/c — nadie puede empezar a implementar sin `taskctl approve`.

### Decisiones de Carlos (2026-12-11)

- **Troceo:** a, b y c, como en `## Troceo`.
- **Reanudar:** el hash de `--plan` se calcula sin `estado_real` (marcador y rama). Si el marcador se puede reanudar, se comprueba aparte.
- **Codigos:** los del contrato. El plan distinto, el hueco bloqueante y las precondiciones salen como `Rechazada` (3), cada uno con su `motivo=` (`plan-distinto`, `hueco-bloqueante`, `precondicion`). Se corrige el criterio 1 y se anota en el ADR F1-12 que el codigo 5 del punto 8 queda sustituido.
- **Marcador:** el rico.
  - Guarda la rama y el SHA previos, el SHA previo de `taskcodetwo/tareas` o «ausente», y si la migracion anadio `/tareas/` a `.git/info/exclude`.
  - Un marcador que no se puede reanudar lanza la vuelta atras al entrar.
  - Se anade al ADR F1-12 §4.
- **`worktree remove`** (por defecto, sin preguntar): sin `--force`. Si `tareas/` tiene cambios, la vuelta atras se para y lo dice, sin perder nada.
- **Como se trocea:** `taskctl trocear` rechaza trocear una parte. TASK-064b se queda con la parte a; la parte b es TASK-186 y la c, TASK-187. TASK-064c pasa a depender de TASK-187.

Duracion de esta tarea tras el troceo: unos 50 min (parte a).
