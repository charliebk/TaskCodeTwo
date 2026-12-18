# Plan — TASK-216: actualizar --informe tiene en cuenta las recuperaciones del legado

(Lo consolida el agente unificador a partir de 2 roles de brainstorm lanzados en paralelo
—arquitectura, riesgos— por complejidad media declarada y heuristica. Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto
Duracion estimada: 55 min (de la rama abierta al cierre con merge; senales: 3 ficheros de codigo previstos —informe.rs, historia.rs, recuperar.rs—, 3 capas —helper de anotacion, `campos` pura, cableado git—, 1 criterio con test de git real)
- Destino del informe sin cambios: sigue siendo el commit de la migracion `m`; la recuperacion entra como fuente adicional limitada a `legado.<k>` de `TASK-NNN/tarea.md` (arquitectura y riesgos coinciden).
- Orden (arquitectura): 1) anotacion de recuperacion a `historia.rs`, usada por `recuperar::anotacion()`; 2) `informe::migracion` devuelve tambien la ref (local u `origin`); 3) `campos` recibe `recuperadas` y solo mira `[LEGADO, k]`; 4) `informe::recuperaciones()` con `--ancestry-path m..<ref>` y cableado en `evaluar` con una lectura `ge::leer_blobs` por recuperacion; 5) flujo con git real.
- Varias recuperaciones de la misma base se unen por tarea y clave; una tarea ausente sigue contando como perdida (riesgos; arquitectura lo da por correcto).
- Este plan no se implementa hasta que una persona lo apruebe con `taskctl approve`.

## Reutilizacion (Regla 4D)
- `historia::trailer()` y `ASUNTO_*` — `migrar/historia.rs` — junto a ellos va el helper de anotacion, para no abrir la arista informe→recuperar que cerraria un ciclo con `es_base` → `informe::migracion` (arquitectura).
- `ge::leer_blobs` e `informe::campos` — `migrar/informe.rs:296` y siguientes — se extienden, no se duplican (arquitectura).
- `estado::pendientes::anotacion_de` — `estado/pendientes.rs` — riesgos la propone para leer la ultima linea `Operacion:`; arquitectura afirma que no es accesible (`mod pendientes` privado, `estado/mod.rs:32`). Si gana la opcion (a) estricta, se expone (re-export o visibilidad) y NO se reescribe el parseo: duplicarlo seria hallazgo IMPORTANTE.
- Nuevo: `informe::recuperaciones(g, principal, base, m, rama)` — ninguna pieza existente busca commits de recuperacion; `historia::lleva_trailer` exige la linea entera y el hash del plan no se conoce (arquitectura).
- Hueco 4D: ningun rol listo todos los sitios que arman o parsean `recuperar-legado|<base>|...`; quien implemente lo busca en todo el repo (`rg "recuperar-legado"`) antes del paso 1.

## Desacuerdos entre roles, y como se resuelven
- Identificar la recuperacion de esta base — arquitectura: `--fixed-strings --grep` del prefijo `recuperar-legado|<base>|` y una linea que empiece por el / riesgos: ultima linea `Operacion:`, partida por `|`, nombre exacto y base igual al sha completo — sube a la persona (a); recomendado riesgos: el grep por prefijo encaja con abreviaturas y con texto en cuerpos ajenos, y el dano es un perdidos=0 en falso.
- Que claves aporta la recuperacion — arquitectura: el `legado.<k>` del `tarea.md` del commit de recuperacion / riesgos: solo lo anadido en el diff padre→recuperacion — sube a la persona (b); recomendado riesgos: el criterio dice «anadidas por la recuperacion» y la otra via cuenta claves puestas a mano entre migracion y recuperacion.
- Reutilizar `anotacion_de` — riesgos: usarla / arquitectura: no se puede, el modulo es privado — gana lo que salga de (a): con la opcion laxa no hace falta; con la estricta se expone, no se copia.
- Proyectos migrados por rama de formato 2 sin `Migrado-desde` — riesgos: decidir si el informe sigue el camino de `es_base` o queda fuera / arquitectura: no lo trata — sube a la persona (c).
- Contador aparte de claves recuperadas — arquitectura: solo la clave aditiva `recuperacion=<sha>` o `recuperaciones=N` (no elige entre las dos) y lo demas lo decide Carlos / riesgos: no lo trata — sube a la persona (d).
- Coinciden sin discrepar: no validar el hash del plan, no cambiar el destino `m`, buscar en la misma ref con `--ancestry-path`, no recalcular `legado::de_v1`.

## Riesgos aceptados y que los contiene
- Falso perdidos=0 si `m` se sustituye por la recuperacion o por la punta — riesgos — cuerpo, config y ficheros siguen contra `m`; test 4 con mutacion.
- Recuperacion de otra linea de historia (migracion rehecha, ref local frente a `origin`) — riesgos — `--ancestry-path m..<ref>` en la misma ref donde se hallo `m` (arquitectura lo adopta).
- Relajar la comparacion a texto para que salga 0 (`"10"`→`10`) — riesgos — la regla de `campos` no se toca; si el test da perdida en falso, se corrige la escritura o se escala.
- Ref local desfasada sin fetch — riesgos — da perdida en falso, no 0 en falso; se documenta.
- Cambio aditivo del contrato publico de la linea del informe — arquitectura — clave nueva del mismo tipo que `migracion=`; forma final en (d).
- Sin cubrir: no se lanzo rol de dominio ni de testing; el diseno del test de git real lo dejo arquitectura «para testing» y nadie lo hizo; el plan de pruebas de abajo es la lista minima del unificador.
- Suposicion no verificada: `estado: recuperar-legado` lleva una sola linea `Operacion:` y nunca se empaqueta con otras ordenes — arquitectura y riesgos — mirar `estado/transaccion.rs` (modo `exacta`) y `git/estado.rs:999-1016`.
- Suposicion no verificada: una segunda recuperacion sobre la misma base no escribe commit (`SinCambios`) — arquitectura — `recuperar.rs:349-364`.
- Suposicion no verificada: `TareaV1.entradas` guarda YAML crudo y `legado.<k>` da el mismo `Value` que el origen — riesgos — probar con `tarea.md` 0.16 con numeros, listas y comillas.
- Suposicion no verificada: `super::origen` da la base como sha completo en informe y en recuperar; `ge::leer_blobs` da `None` en rutas ausentes de cualquier commit; no hay dos migraciones de la misma base; `--plan` sin red no deja recuperaciones en `refs/taskcodetwo/pendientes` — riesgos y arquitectura — leer el codigo citado antes del paso 4.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se pasa a 5 porque riesgos senala tres vias de 0 en falso que el criterio no nombra):
- Migrar, `actualizar --desde <sha> --plan`, `--informe --desde <sha>` da perdidos=0 — git real en tempdir — `evaluar` no llama a `recuperaciones()` — criterio.
- Migrado sin recuperar, `--informe` sigue dando perdidas — git real — tomar cualquier commit posterior a `m` como recuperacion — criterio.
- Recuperacion de una base cuyo sha empieza igual no cuenta — git real o `recuperaciones()` — quitar la exigencia de base completa — riesgos (depende de (a)).
- Valor editado despues en otra ruta o en el cuerpo, y `"10"` frente a `10`, siguen siendo perdida — `campos` pura — leer `en_tarea_2(k)` de la recuperacion o comparar como texto — riesgos y arquitectura.
- Clave puesta a mano en `legado:` antes de la recuperacion — `campos` con diff — usar el `legado:` entero — riesgos (solo si (b) elige el diff).

## Lo que necesita decision de una persona
- (a) Prefijo del grep (arquitectura) o ultima `Operacion:` partida con base igual al sha completo (riesgos). Recomendado: riesgos, exponiendo `anotacion_de` sin copiarla.
- (b) `legado:` del commit de recuperacion (arquitectura) o solo lo anadido en el diff padre→recuperacion (riesgos). Recomendado: diff, por la letra del criterio.
- (c) Proyectos migrados por rama de formato 2 sin `Migrado-desde`: el informe sigue el camino de `es_base` o queda fuera de alcance (riesgos). Recomendado: fuera de alcance y documentado, para no pasar de 60 min; si se incluye, trocear.
- (d) Contador aparte de claves recuperadas en la linea del informe, o solo `recuperacion=<sha>`/`recuperaciones=N` (arquitectura deja la eleccion a Carlos). Recomendado: `recuperaciones=N` aditivo sin contador aparte. Y aprobar el plan entero con `taskctl approve`.

## Decidido por la persona

Carlos, 2026-12-18:

1. (a) Reconocer la recuperacion por la ultima linea `Operacion:` del commit, partida por `|`: nombre exactamente `recuperar-legado` y base igual al sha completo de `<base>`. Se expone el parser existente (`estado::pendientes::anotacion_de` o equivalente), sin copiarlo. Ademas `--ancestry-path m..<ref>` en la misma ref donde se encontro `m`.
2. (b) Solo cuentan como recuperadas las claves de `legado:` anadidas en el diff padre -> commit de recuperacion de cada `tarea.md`, comparadas por valor YAML (la regla de `campos` no se relaja). Una clave puesta a mano antes no cuenta.
3. (c) Proyectos migrados sin trailer `Migrado-desde` (via rama de formato 2): fuera de alcance, documentado.
4. (d) La linea del informe gana `recuperaciones=N` aditivo, sin contador aparte. Plan aprobado (55 min, sin trocear).
