# Peticion de redaccion del plan — TASK-154 (ronda 1)

- Tarea: TASK-154 — Regla 4D: Capa de ordenes de git y estado
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-26
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Quien orquesta vuelca tu respuesta en: `../plan-final.md`

**Esta tarea se planifica con un solo rol y no hay unificador**: tu respuesta ES el plan final. Redactala con las secciones de abajo; quien orquesta la vuelca tal cual en `plan-final.md` (tu no escribes ficheros), sin salida intermedia que consolidar.

## Tu pregunta

> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?

## Que miras

- Los modulos y ficheros que ya resuelven algo parecido, para extenderlos en vez de duplicarlos.
- Que se crea nuevo, que se extiende y en que orden se construye.
- Los limites que el cambio cruza: contratos publicos, formatos de fichero, esquemas.
- El precedente interno mas cercano: como se resolvio la ultima vez un problema de esta forma.

## Que NO miras

Que lo mires solo tu no te autoriza a cubrirlo todo: lo que queda fuera de tu pregunta no se mira, pero se DICE. Anota en el plan lo que no cubres, para que quien lo apruebe sepa que ese lado no se ha revisado:

- Como se prueba (es del rol de testing).
- Por donde se rompe (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - criterios_aceptacion: 6 criterios (umbral: 5) (+1)

Los dos niveles coinciden. Se lanzan 1 rol.

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- Lo que el rol no cubrio, contrastado contra los criterios de aceptacion.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es el plan.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.

## Enunciado de la tarea

### Objetivo

````
aplicar_en usa Fallo::informe, un reparto común de Traida, From Output para SalidaGit, renombrar en vez del cierre map_err y fuera los envoltorios que solo reenvían. (docs/auditoria-4d-2026-11-25.md, ola 4)
````

### Criterios de aceptacion

````
4D-09 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:484) corregido y comprobado contra el informe: aplicar_en repite la conversión Fallo a Informe de Fallo::informe (transaccion.rs:59-69) con operacion= delante. Pendiente anotado en TASK-149
4D-10 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:333) corregido y comprobado contra el informe: El reparto de Traida (Reescrita, Bloqueada, Fallo sin red, local y denegada) está copiado en crates/tc2/src/estado/montaje.rs:241-251 con las mismas llamadas a rama_reescrita y error_local
4D-11 (Duplicacion IMPORTANTE, crates/tc2/src/git/puerto.rs:567) corregido y comprobado contra el informe: Construir SalidaGit desde un Output (unwrap_or(-1), from_utf8_lossy y map_err a ErrorGit::Lanzar) aparece tres veces: puerto.rs:444-452, :503-511 y :563-571; SalidaCruda (:482-486) repite el stderr
4D-12 (Diluvio MENOR, crates/tc2/src/identidad.rs:299) corregido y comprobado contra el informe: El cierre map_err que hace clone_into(&mut i.comando) se repite en unos 24 sitios (identidad.rs:396, :409, :469, plataforma/conexion.rs:237, gitlab.rs:1126, estado/montaje.rs:63-66, estado/transaccion.rs:212-215) aunque existe git::rama::renombrar...
4D-13 (Diluvio MENOR, crates/tc2/src/git/puerto.rs:293) corregido y comprobado contra el informe: con_entorno solo reenvía a con_entorno_extra. Caso A4-12, sigue abierto
4D-14 (Diluvio MENOR, crates/tc2/src/git/puerto.rs:753) corregido y comprobado contra el informe: git_sin_binario construye Git campo a campo; Git::con_binario (puerto.rs:286-291) ya lo hace
````
