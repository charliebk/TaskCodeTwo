# TASK-253: parte c de TASK-250 (orden tc2 dependencias con persona exigida)

Duracion estimada: 60 min (de la rama abierta al cierre con merge; senales: ~5 ficheros (ciclo/mod.rs orden, lib.rs rama, i18n/catalogo/ciclo.rs, docs/referencia.md y .en.md generadas, test de integracion), 2 capas (CLI, docs), 2 criterios)

## Alcance de esta parte
- Orden `tc2 dependencias TASK-NNN [--quitar TASK-AAA]... [--poner TASK-BBB]...` en `ciclo/mod.rs` (`orden_dependencias`, siguiendo `paso_replanificar`): `git::traer`, identidad, puerta de persona con `identidad::exigir_persona` y `identidad::sin_persona` (como `confiar` desde la TASK-248: agente o identidad no resoluble -> `rechazada motivo=identidad rol=persona`, codigo 3, sin escribir), operacion `ciclo::dependencias::CambiarDependencias` (TASK-252) en seco y luego en `roadmap::transaccion_con_roadmap` (ROADMAP en el mismo commit), salida `dependencias ok id=... dependencias=<lista nueva>`, `sin-cambios` cuando no cambia nada, aviso de descartadas con `alta::aviso_descartadas(&op.descartadas())`.
- Rama en `lib.rs`, `USO_DEPENDENCIAS` en `i18n/catalogo/ciclo.rs`, textos propios de rechazo si los de importar dicen «No se ha importado nada» (que no vale aqui). `docs/referencia.md` y `.en.md` regeneradas desde el catalogo (`TC2_ESCRIBIR_REFERENCIA=1`).
- Test de integracion del binario: agente rechazado sin escribir; persona (o el arnes en proceso, como `confiar_como_persona` de la TASK-248) cambia y la lista sale; `next` deja de listar `depende-de-descartada` tras repuntar en un repo de prueba (criterio 3 demostrado en fixture).
- El repunte real de TASK-133 y TASK-134 en el repo lo lanza Carlos en su terminal tras el merge (queda en pendiente-carlos.md); el agente no puede por la puerta de persona.

## Decisiones tomadas (modo automatico, con lo recomendado)
- Las del plan de la TASK-250 (abajo). El criterio 3 se demuestra en un repo de prueba; el repunte real queda para la persona.

---

# Plan completo de la TASK-250 (referencia; esta parte solo implementa la orden)
## Enfoque propuesto
Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: unos 7 ficheros de codigo y 2 de documentacion, 3 capas (grafo, operacion de estado, orden CLI), 3 criterios)
1. Mover `ciclo()` de `importar/fichero.rs:483` a `grafo.rs` como `pub(crate)`, con una forma que se quede con el ciclo que pasa por un id; `importar` lo llama. Commit sin cambio de comportamiento (arquitectura).
2. Crear `ciclo/dependencias.rs` con `CambiarDependencias` (`exige_red()=true`). Valida estado, persona, `plan_aprobado`, existencia y ciclo dentro de `aplicar` y reescribe solo `dependencias` y `actualizado` del frontmatter (arquitectura + riesgos).
3. Orden `tc2 dependencias TASK-NNN --quitar .. --poner ..` (las dos repetibles) en `ciclo/mod.rs` + `lib.rs` + `ciclo::desde_anotacion` + i18n + `docs/referencia*.md`. Valida la forma del ID antes de la transaccion (riesgos).
4. Con la version publicada, la persona repunta TASK-133 y TASK-134 y comprueba `tc2 next`. `next` no se toca: lee `dependencias` del frontmatter, `grafo.rs:258` (arquitectura).

## Reutilizacion (Regla 4D)
- `importar::fichero::ciclo` — `importar/fichero.rs:483`; un uso en `:466` y tests en `:705-712` — se mueve a `grafo.rs`, no se escribe otro detector (arquitectura). Unico detector con camino en el repo; `grafo::orden_de_trabajo` (Kahn) solo deja `atascadas`.
- `alta::REFERENCIA_INEXISTENTE` + `referencia_a_uso` (`alta.rs:119,123`; usados en `importar/fichero.rs:456`, `importar/mod.rs:215,414`) y la regla de existencia `{d}/tarea.md` de `alta.rs:415-425` — dependencia inexistente (arquitectura).
- `estado::por_estado` (`estado/tareas.rs:134`), `Lanzada::tarea`, `situacion::calcular` (`situacion.rs:153`) y `identidad::exigir_persona` (`identidad.rs:706`; usos: `confianza/mod.rs:375`, `plan/mod.rs:312`) — estado, permiso y grafo fresco. Tambien `alta::descartadas`/`aviso_descartadas` (`alta.rs:565,584`) para avisar de un `--poner` descartada.
- Nuevo: `CambiarDependencias` — `Replanificar` (`liberar.rs`) y `PonerResultado` (`resultado.rs`) no tocan `dependencias` (arquitectura); se calca su forma, no se copia su cuerpo.

## Desacuerdos entre roles, y como se resuelven
- Quien puede lanzarla — arquitectura: `Lanzada::tarea` (la tarea es del que lanza o de nadie) y "sin permiso de persona; si se pide, es una linea en `aplicar`" / riesgos: persona con identidad, como `confiar` desde la TASK-248, porque `start` solo frena por `dependencias-pendientes` (`toma/operacion.rs:227-244`) y un agente o `tc2 auto` se desbloquearia a si mismo — **gana riesgos (recomendado)**. Es la unica puerta de orden del grafo, y `exigir_persona` ya existe y la usan `approve` y `confiar`. Coste: el repunte del criterio 3 lo lanza Carlos en su terminal.
- Fila en `## Transiciones` con `decidido_por` — riesgos: si / arquitectura: no; precedente `PonerResultado` y el efecto en cadena que la TASK-234 tuvo que tapar en `estimacion/real.rs` y `metricas/fila.rs` — **gana arquitectura (recomendado)**. Con persona exigida, el autor queda en el commit y en la anotacion `dependencias|..|<login>|..`. Una fila nueva romperia metricas sin aportar nada que no este ya en el commit.
- `plan_aprobado: true` — arquitectura: supone que cambiar dependencias no invalida la aprobacion / riesgos: rechazar, o poner `false` y exigir `approve` — **gana riesgos**: verificado por este unificador, `approve` firma solo el `Plan-Blob` de `plan-final.md` (`plan/aprobar.rs:9,47,847`). Recomendado: **rechazar** con motivo propio (falla cerrado, no toca la aprobacion). La alternativa de resetearla va a decision humana.
- `--quitar` de una dependencia ausente — riesgos: "rechazo o `sin-cambios`, pero nunca un commit" / arquitectura: idempotente, `sin-cambios` — **gana arquitectura**: el relanzamiento tras un `adelantar` fallido tiene que dar `sin-cambios` sin fallar, y eso lo pide el propio riesgos.
- Coinciden (sin desacuerdo real): validar en `aplicar` sobre el estado fresco, `exige_red=true`, ciclo solo si pasa por TASK-NNN y reescribir solo el frontmatter. El O(n) que arquitectura preveia como choque con riesgos no lo es: riesgos pide justo validar en `aplicar`.
- Salida que falto: ninguna. El rol de dominio no se lanzo (2 roles por complejidad: declarada media, heuristica trivial con 0 senales). Sin el, nadie decidio con criterio de dominio si un `--poner` descartada se avisa o se rechaza.

## Riesgos aceptados y que los contiene
- Ciclo publicado por dos ordenes simultaneas — riesgos — validacion de ciclo dentro de `aplicar`, que se reintenta sobre el estado fresco del CAS (`transaccion.rs:92-104`).
- Un ciclo ajeno bloquea el arreglo — riesgos y arquitectura — solo cuentan los caminos nuevos desde `--poner` hasta TASK-NNN; un `--quitar` puro nunca se rechaza por ciclo. La autodependencia cuenta como ciclo (riesgos).
- Orden pendiente que se pierde sin red — riesgos — `exige_red()=true`, como `descartar` (`ciclo/operacion.rs:228-231`).
- Perdida de una escritura concurrente del mismo `tarea.md` — riesgos — se lee con `tarea_de` dentro de `aplicar` y solo cambia el frontmatter; resto, `legado:` y orden de claves byte a byte (TASK-133 los lleva).
- ROADMAP desfasado — riesgos — `roadmap::transaccion_con_roadmap` (arquitectura), nunca `roadmap: None`.
- `agotada` o cerrojo ocupado — riesgos — la salida no imprime la "lista nueva" si no se publico.
- Un lote ya planificado no ve el cambio (`lote/planificar.rs`, `lote/mod.rs:493`) — riesgos — se acepta. Suposicion no verificada: si `lote/diario.rs` congela sus dependencias.
- Verificado por este unificador: TASK-241 y TASK-243 existen y estan `terminada`; TASK-133 y TASK-134 estan `planificada` con `plan_aprobado: false`.
- Corrige a riesgos: TASK-134 no solo depende de TASK-132. Depende de `["TASK-130","TASK-132","TASK-122","TASK-213"]` y solo TASK-132 esta descartada.
- Sin cubrir: TASK-131 se troceo en TASK-242+TASK-243 y TASK-132 en TASK-240+TASK-241. El criterio solo repunta a 243 y 241. Ningun rol miro si eso basta; se repunta como dice el criterio.
- Suposicion no verificada: un ciclo que pase por una `Ilegible` no se detecta (`grafo.rs:87-93`, riesgos). Tampoco se ha verificado que ningun test de catalogo (`i18n/mod.rs:336,373`) obligue a registrar la orden en otra lista (arquitectura). La forma de `aplicar(&dyn Estado)` admite `situacion::calcular(estado)`, que solo lee (verificado en la firma); su coste en cada reintento queda sin medir.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio):
- C1: en una tarea `planificada`, `--quitar A --quitar B --poner C` deja `dependencias` exacta, un solo commit y `ok` con la lista nueva; el resto del fichero queda igual byte a byte — estado git de prueba — mutacion: reescribir el `tarea.md` entero o no quitar el segundo `--quitar` — riesgos/arquitectura.
- C1: relanzar la misma orden da `sin-cambios` sin commit — mismo estado — mutacion: quitar la rama idempotente — arquitectura/riesgos.
- C2: se rechazan, sin commit, una tarea `en-curso` o `terminada`, `plan_aprobado: true`, una dependencia inexistente (`uso` 2) y un ID mal formado — estado de prueba — mutacion: sacar `EN_CURSO` de la lista o la comprobacion de existencia — arquitectura/riesgos.
- C2: rechazan un ciclo nuevo y una autodependencia; un ciclo ajeno no bloquea un `--quitar` — estado con ciclo preexistente — mutacion: usar "hay `atascadas`" en vez del ciclo por TASK-NNN — riesgos.
- C2: un agente (`Quien::Agente`) se rechaza con `motivo=identidad` — identidad de prueba — mutacion: quitar `exigir_persona` — riesgos.
- C3: un estado que reproduce las dependencias de TASK-133 y TASK-134 deja de dar `depende-de-descartada` tras repuntar a TASK-241 y TASK-243 — fixture de `next` — mutacion: no escribir `dependencias` — criterio del enunciado.

## Troceo
- 250a (30 min): mover `ciclo()` a `grafo.rs` con la forma con raiz; `importar` lo usa; tests movidos. Sin cambio de comportamiento.
- 250b (60 min): `CambiarDependencias` con todas sus validaciones en `aplicar`, `desde_anotacion` y tests de C1 y C2. Depende de 250a.
- 250c (60 min): orden CLI con persona, i18n, `docs/referencia*.md`, test de C3 y repunte real de TASK-133 y TASK-134 por la persona. Depende de 250b.

## Lo que necesita decision de una persona
- Exigir persona para `tc2 dependencias` (recomendado, riesgos) o dejarla al dueno de la tarea (arquitectura). Es lo caro de deshacer: define si la puerta de dependencias de `start` es real.
- Con `plan_aprobado: true`: rechazar (recomendado) o poner `false` y exigir un `approve` nuevo. Los roles no lo cierran; riesgos ofrece las dos salidas.
- Un `--poner` de una tarea descartada: avisar como `alta::descartadas` (recomendado por coherencia con `new` e `import`, `alta.rs:562-564`) o rechazar. Ningun rol lo verifico y falta el rol de dominio.
- Aprobar el plan entero y el troceo en 250a/b/c con `tc2 approve`; este plan no vale hasta esa aprobacion.


## Decisiones tomadas (modo automatico, con lo recomendado)
1. Quien la lanza: persona exigida (`identidad::exigir_persona`, como `confiar` desde la TASK-248). Motivo: `start` solo frena por dependencias pendientes; un agente o `tc2 auto` podria desbloquearse a si mismo. Consecuencia: el repunte real del criterio 3 lo lanza Carlos en su terminal (el vigilante solo aprueba, cierra y confia; no se amplia su excepcion sin preguntarle).
2. Sin fila en `## Transiciones` (precedente de `PonerResultado`); la autoria queda en el commit y la anotacion.
3. Tarea con `plan_aprobado: true`: la orden la rechaza con motivo (no invalida la aprobacion por su cuenta).
4. `--quitar` de una dependencia ausente y `--poner` de una ya presente: `sin-cambios`, sin commit.
5. `--poner` de una tarea descartada: aviso, como `new`/`import` (`alta::descartadas`), no rechazo.
6. Troceo en 250a, 250b y 250c segun la seccion `## Troceo`; cada parte depende de la anterior.
7. Repunte: TASK-133 a TASK-242/243 y TASK-241 (sus partes) y TASK-134 a TASK-240/241, segun lo que consuma cada pestana; se decide en 250c leyendo sus tarea.md, y se anota para Carlos.