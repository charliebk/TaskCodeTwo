# Plan — TASK-086: F4-7 taskctl lote: secuencia de tareas sin preguntas

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 480 min (de la rama abierta al cierre con merge; senales: ~16 ficheros de codigo previstos, 5 capas, 2 criterios con el segundo abierto; referencia: TASK-039, ~10 ficheros y 4 capas, 207 min reales)

**La idea:** `tc2 lote` es un adaptador sobre el paso de `tc2 auto`, no un segundo orquestador. `auto` ya deduce que toca en cada tarea (`auto/fase.rs::paso_de`) y su cabecera lo anticipa: «El lote (F4-7) reutiliza este paso: una tarea suelta es un lote de uno» (`crates/tc2/src/auto/mod.rs:32-33`). El lote anade cuatro cosas:

1. Elige que tareas entran y en que orden.
2. Fija la base de cada tarea en `lote/<nombre>`.
3. Traduce tres paradas de `auto` a acciones del lote, como manda la divergencia 11 del ADR F1-16: `merge-pr` pasa a `integrar-en-lote`; `tope-de-rondas` para el lote; `subida-de-carril` y `vuelve-a-plan` paran el lote.
4. Al final abre un unico PR de `lote/<nombre>` contra `develop`.

El contrato sigue el de `auto`: un paso por llamada, sin estado propio y sin codigo de salida nuevo. Cuando hay que delegar, la salida es `esperando delegar=...` con `id=` de la tarea en curso.

**Alcance frente a TASK-087 (F4-8):** aqui cualquier fallo de una tarea **para el lote** (`parar`) y la linea dice por que. Quedan para TASK-087, porque su criterio lo dice: apartar la tarea con su cierre transitivo, el presupuesto, `--reanudar` con reconciliacion desde Git y el informe completo de la manana (D3).

**Que se crea y que se extiende, en orden de construccion:**

1. **La base de la tarea en un solo sitio** (se extiende, Regla 4D). Hoy la base `develop`/`main` sale del prefijo de la rama en `git::base_de_rama` (`git/mod.rs:194`) y esta repetida en `revision::BASE` (`revision/mod.rs:65`, usada en `publicar` :159 y la guarda :217) y `config::BASE` (`config/mod.rs:42`). Se sustituye por una funcion que recibe la tarea: el valor de la clave nueva de `tarea.md` (D2) si esta; si no, lo que diga el prefijo, como hoy. Sitios a migrar, todos: `auto/mod.rs:191` y `:215`; `toma/mod.rs:254` (`base_de`); `revision/mod.rs:159` y `:217`; `git/diff.rs:53`; `git/remoto.rs:451` (`actualizar_rama`); `solape.rs:224` y `:243`. `diff.rs` y `remoto.rs` solo conocen la rama actual: hay que pasarles la base (la costura que cuesta). Con esto `tc2 start` y `tc2 review` sueltos sobre una tarea del lote hacen lo correcto.
2. **Fila de politica para la base `lote/*`** en `carril::politica` (`carril.rs:319`): hoy da `Err("sin-fila")`; se anade la del carril si `Politica.lote` es verdadero y, si no, `Err("carril-no-admitido")` (columna «Lote», `carril.rs:246`).
3. **Operacion `integrar-en-lote`** en el puerto `Plataforma` (`plataforma/mod.rs:417`), la unica nueva de la lista cerrada de F1-4. Firma `fn integrar_en_lote(&self, pr: u64, sha: &str) -> Informe`; rol agente; el PR debe tener base `lote/*` (se comprueba antes de la API); el `sha` hace de CAS con `mismo_head`. Validacion neutral en `operaciones.rs` junto a `entrada_merge` (:114). En cada adaptador el cuerpo de `merge_pr` (`github.rs:642`, `gitlab.rs:740`) pasa a una funcion privada comun `merge_con(op, rol, pr, sha)`; copiarlo daria dos merges. Defaults de los dobles: `tests/comun/plataforma.rs` (`Parcial`, `Doble`) y `plataforma/prueba.rs`.
4. **Modulo `crates/tc2/src/lote/`** (nuevo):
   - `planificar` (puro): reutiliza `grafo::orden_de_trabajo` (`grafo.rs:226`) para orden y ciclos; no entran: carril no admitido, plan sin firmar (`plan_aprobado` + `fase::congelado`), dependencia de fuera del lote sin terminar.
   - `siguiente_paso(hechos)` (puro): `lanzar`, `crear-rama-lote`, `tarea(id)` (delega en `auto`), `integrar`, `final`, `parar` o `fin`.
   - `comprobar_primer_padre`: en `lote/*` solo merges del lote, con trailer `Tarea:` y el SHA revisado.
   - Diario `lotes/<nombre>.yml` en la rama de estado con una `Operacion` de `estado::transaccion` (reserva con CAS). Aqui solo los eventos `lanzado`, `empezada`, `integrada`, `parada` y `pr-final`.
5. **Orden CLI y skill:** `tc2 lote [--json] <TASK-a..TASK-b | lista> --nombre <n>`, despachada en `lib.rs` junto a `auto` (:197); catalogo i18n `lote`; la skill `plugin/skills/auto/SKILL.md` se amplia con el bucle del lote (mismo `delegar=`), sin skill nueva; adenda «F4-7, TASK-086» en `docs/adr/F1-16-lotes-desatendidos.md`.

**Direccion de las dependencias:** `lote` depende de `auto`, `carril`, `grafo`, `estado` y `plataforma`; ninguno depende de `lote`. `auto` solo ve la base de su tarea.

**Coste que fija la forma:** cada llamada relee el remoto, la rama de estado, el diario y el primer padre de `lote/*`; lineal en las tareas integradas (5 a 20). Aceptable: lo caro son las rondas del agente.

**Alternativas descartadas:**
- Orquestador propio de lote sin `auto`: duplicaria `paso_de`, `tras_review` y las guardas; lo prohibe la decision 6 de F1-10 (una sola fuente de paradas).
- Base solo como parametro desde `lote`, sin persistirla: un `tc2 review` suelto abriria el PR contra `develop`; harian falta guardas que leyeran los diarios (dependencia al reves).
- Reutilizar la clave `lote:` de `tarea.md`: ya es la clave de import de F3-2 (`tarea/modelo.rs:362-364`, D1 de TASK-029).

## Troceo

### Parte a: la base de la tarea e integrar-en-lote

Pasos 1 a 3 (~200 min). Entregable sola: sin la clave nueva la base sigue siendo la de hoy. Con sus pruebas unitarias y de adaptador.

### Parte b: tc2 lote

Pasos 4 y 5 (~280 min): `planificar`, `siguiente_paso`, primer padre, diario, PR final, orden, skill, adenda y E2E de 5 tareas.

**Decision: no se trocea** (D6a). Motivo: consigna de Carlos para la cadena del H4 («en automatico, sin trocear, lo recomendado», 2026-11-22, reafirmada el 2026-11-29 «seguir con las tareas del H4 de forma urgente»), y la parte a sola no cumple ningun criterio de TASK-086.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `auto::auto_en` / `paso`, `fase::{paso_de, congelado, fase_de}` y `tras_review` (`crates/tc2/src/auto/`): el ciclo de cada tarea entero.
- `carril::{politica, minimo, efectivo, accion}` y la columna `Politica.lote` (`carril.rs:233-248`).
- `grafo::orden_de_trabajo` (`grafo.rs:226`): orden y ciclos. Hay otra deteccion de ciclos en `importar/fichero.rs:483` (`fn ciclo`): duplicacion previa que se senala, no se arregla aqui; no se crea una tercera.
- `toma::start_en`, `revision::review_en` / `publicar`: tal cual, cambiando solo de donde sale la base.
- `operaciones::{abrir_pr, entrada_merge, mismo_head, segun_estado}`: el PR de cada tarea contra `lote/*` y el PR final usan `abrir-pr` con rol agente.
- `merge-pr` de la persona: el merge final del PR del lote, sin cambios.
- `estado::transaccion` + `Operacion`: el diario con CAS.
- `config::Lote` (`config/mod.rs:71`): se lee, no se aplica aqui (TASK-087).
- Tests: `tests/comun` (`Fixture`, `escribir`, `plataforma::{Doble, Parcial}`) y el patron `Bucle` de `tests/auto.rs:149`.

Nuevo y por que:
- La funcion de base de la tarea **sustituye** a `base_de_rama`, `revision::BASE` y `config::BASE` (no se suma): la rama de una tarea del lote tiene el mismo prefijo que una normal.
- `Plataforma::integrar_en_lote`: `merge_pr` exige persona; relajarlo abriria a la IA el merge en `develop`. Se comparte el cuerpo HTTP (`merge_con`), no la entrada.
- Modulo `lote/`: nada encadena varias tareas hoy.
- Clave nueva de `tarea.md` (D2): `lote` ya esta ocupada.

## Lo que el rol no cubrio

Solo se lanzo el rol de arquitectura. No se ha revisado:
- **Riesgos:** el corte entre el merge y la escritura del diario; la carrera entre dos `tc2 lote` con el mismo nombre mas alla del CAS; que pasa si `develop` avanza durante el lote. F1-16 los cubre en su PoC, sin contrastar con esta forma.
- **Dominio:** si una `fix` o `errata` sin plan entra sin `approve` (D7a habla de «funcionalidad»); si «aceptar las recomendaciones» equivale a forzar `automatico` (D4); el desempate del orden (F1-16 dice «por ID»; `grafo` desempata por hito y numero).
- **Pruebas:** el plan de pruebas no lo ha revisado el rol de testing.
- **Criterios:** el 1 queda cubierto por los pasos 1 a 5. El 2, en lo que es de F4-7. RR-18 y RF-27 en su totalidad no se cumplen aqui: faltan presupuesto, reanudacion, apartar en cascada e informe (TASK-087), progreso (TASK-088) y prueba nocturna (F9-4b).

### Suposiciones no verificadas

- Que la salida de `review` de el SHA del head que leyo `revision-ia` (necesario para el CAS); hoy `auto` solo copia `pr`, `revision-ia`, `hallazgos` y `ronda` (`auto/mod.rs:358`).
- Que el puerto `git` permita crear `lote/<n>` en el remoto desde `origin/develop` sin subcomando nuevo (`git/puerto.rs`, `git/remoto.rs:384`).
- Que una `Operacion` de `estado::transaccion` pueda escribir fuera de `tareas/` (`lotes/<n>.yml`).
- Que la guarda D2a de F1-16 (sin token de la persona mientras A5 siga abierto) tenga lectura reutilizable en `doctor/capacidades.rs`; si no, pasa a TASK-087.
- Que `fase::congelado` baste para «plan firmado» (el `Plan-Blob` es del check `carril`).

## Riesgos aceptados y que los contiene

| Riesgo | Que lo contiene |
|---|---|
| Un sitio de base sin migrar abre el PR de una tarea del lote contra `develop` | Se borran `revision::BASE` y `base_de_rama`: un sitio sin migrar no compila. El E2E comprueba la base de cada PR. |
| El arbol del merge por API difiere de `git merge-tree` | Sin verificar (F2-6). `comprobar_primer_padre` falla cerrado: para el lote y no abre el PR final. |
| `verificacion` y `revision-ia` no se disparan con base `lote/*` | Es de F5-1. Sin check, `auto` queda en `revision-ia-pendiente` y el lote no integra: falla cerrado. |
| Con D1a el CLI no garantiza agente sin stdin | Es de la skill, como en `auto`; se dice en la adenda. La escritura no declarada pasa a TASK-087 o a la tarea del lanzador. |
| Repos privados gratuitos sin ruleset en `lote/*` | `comprobar_primer_padre` en cada paso y antes del PR final (D3a de F1-16). |
| Coste de releer remoto y primer padre en cada paso | Aceptado: lineal en 5 a 20 tareas, despreciable frente a las rondas del agente. |

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo). Sin gasto en API: agente, CI y plataforma son dobles, como en `tests/auto.rs`.

**Criterio 1 — un lote de 5 tareas termina sin intervencion y deja un unico PR** (2 tests)
- `tests/lote.rs::lote_de_cinco_termina_con_un_pr` (**pesado**: remoto bare, worktrees reales, `Doble` que mergea por API en el bare). 5 tareas con una dependencia; bucle sin persona. Comprueba: 5 merges con trailer `Tarea:` en el primer padre de `lote/<n>`; el PR de cada tarea con base `lote/<n>`; la rama de la tarea 2 sale del merge de la 1; un unico PR contra `develop`; ninguna llamada a `merge_pr`. Mutaciones: `publicar` con `develop` fijo; un PR final por tarea; `start` ignora la clave de base.
- `lote::paso::tests::tabla_siguiente_paso` (ligero, puro): `merge-pr` -> `integrar`; `tope-de-rondas`, `subida-de-carril`, `entorno-no-responde` -> `parar`; todas integradas -> `final`; PR final abierto -> `fin`. Mutacion: `tope-de-rondas` -> `integrar`.

**Criterio 2 — cumple F4-7 y los requisitos que cita** (3 tests)
- `lote::planificar::tests::solo_entra_lo_admitido` (ligero, puro): no entran una tarea de riesgo alto, una funcionalidad sin firmar, un ciclo ni una dependencia externa sin terminar; el orden respeta dependencias. Mutacion: no mirar `Politica.lote`.
- `integrar_en_lote_solo_contra_lote_y_con_sha` en tests de `github.rs` y `gitlab.rs` (ligero, HTTP doble): base `develop` -> `rechazada` sin API; otro head -> conflicto de `mismo_head`; rol agente. Mutacion: quitar la comprobacion de base `lote/*`.
- `tests/lote.rs::nunca_integra_en_rojo_ni_sobre_ajeno` (**pesado**): `verificacion` en rojo -> para sin merge; commit ajeno en `lote/<n>` -> para y no abre PR final. Mutacion: saltarse `comprobar_primer_padre`.

## Lo que necesita decision de una persona

- **D1. Quien lanza el agente de cada tarea.** (a) [Recomendada] Un paso por llamada como `auto`: el CLI decide y la skill lanza el agente con `delegar=` (coherente con D3 de TASK-039, probable con dobles sin gasto; diverge de la decision 3 de F1-16, se anota en la adenda). (b) El CLI lanza el agente con un puerto `Lanzador` (`claude -p`, sin stdin).
- **D2. Donde vive la base `lote/<n>`.** (a) [Recomendada] Clave nueva `base:` en `tarea.md`, escrita por `tc2 lote` al reservar la tarea y leida por todas las ordenes. (b) Solo en el diario con guardas en las ordenes sueltas. (c) Reutilizar `lote:` (descartada).
- **D3. Reparto con TASK-087.** (a) [Recomendada] Aqui cualquier fallo para el lote; apartar en cascada, presupuesto, `--reanudar` e informe van a TASK-087. (b) Todo aqui.
- **D4. Tarea con modo congelado `manual` o `semiautomatico`.** (a) [Recomendada] Dentro del lote se trata como `automatico` («aceptando las recomendaciones»). (b) No entra en el lote.
- **D5. Alcance de `comprobar_procedencia`.** (a) [Recomendada] CAS del `sha`, worktree limpio, head remoto igual a lo revisado y primer padre de `lote/*`; commit con trailers por el CLI y `escritura-no-declarada` van con el lanzador. (b) La guarda completa de F1-16 aqui.
- **D6. Troceo.** (a) [Recomendada] Sin trocear. (b) Partes a y b.

## Respuestas

Decididas por la consigna de Carlos para el H4 («en automatico, sin trocear, aceptando lo recomendado», 2026-11-22; «seguir con las tareas del H4 de forma urgente», 2026-11-29; «seguimos con TASK-086», 2026-11-30):

- D1: a. D2: a (clave `base:`). D3: a. D4: a. D5: a. D6: a (sin trocear).
