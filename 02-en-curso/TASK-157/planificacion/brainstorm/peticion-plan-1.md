# Peticion de redaccion del plan — TASK-157 (ronda 1)

- Tarea: TASK-157 — Regla 4D: Adaptadores de plataforma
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
  - criterios_aceptacion: 7 criterios (umbral: 5) (+1)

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
entrada neutral de estado_puertas y leer_plan en operaciones, tests en rojo para el revisor y la validación de abrir-pr, constantes y fixture comunes, fuera las funciones sin llamador. (docs/auditoria-4d-2026-11-25.md, ola 7)
````

### Criterios de aceptacion

````
4D-22 (Duplicacion IMPORTANTE, crates/tc2/src/plataforma/github.rs:466) corregido y comprobado contra el informe: La entrada neutral de estado_puertas (revisor rechazado y exigir_persona) es idéntica en crates/tc2/src/plataforma/gitlab.rs:599-607, y el rechazo del revisor de leer_plan en github.rs:793-795 y gitlab.rs:932-934. TASK-139 sacó la de merge-pr a...
4D-23 (Disfraz IMPORTANTE, crates/tc2/tests/plataforma.rs:531) corregido y comprobado contra el informe: La aserción del revisor en estado_puertas solo mira el código 3 con un adaptador que solo tiene token de persona. Si se borra github.rs:467-469, sale identidad falta=revisor, también código 3, y sigue en verde. La regla de gitlab.rs:600-602 no tiene test
4D-24 (Disfraz IMPORTANTE, crates/tc2/src/plataforma/operaciones.rs:70) corregido y comprobado contra el informe: La validación de entrada de abrir-pr (rama-invalida y titulo-invalido, :70-75) y la de rama en validar_puertas (:221-223) no tienen ningún test: borrarlas sigue en verde
4D-25 (Duplicacion IMPORTANTE, crates/tc2/tests/plataforma.rs:100) corregido y comprobado contra el informe: Leer el fixture y sacar politica.exigir_impuestas está en línea; equivale a fixture() y exigidas() de crates/tc2/tests/plataforma_gitlab.rs:65-80. Resto de A1-04
4D-26 (Duplicacion MENOR, crates/tc2/src/plataforma/github.rs:33) corregido y comprobado contra el informe: LEER_PERMISOS_CI, FIRMA_COMMIT, IDENTIDAD y LEER_PLAN repetidas en crates/tc2/src/plataforma/gitlab.rs:33-36, más literales en conexion.rs:283 y mod.rs:504; operaciones.rs:18-28 ya centraliza otras cuatro
4D-27 (Diluvio MENOR, crates/tc2/src/plataforma/puertas.rs:120) corregido y comprobado contra el informe: pub fn mergeado y pub fn pr_cerrado ya no tienen llamadores
4D-28 (Diluvio MENOR, crates/tc2/src/plataforma/gitlab.rs:681) corregido y comprobado contra el informe: Caso A1-12, abierto (frente a solo_nivel en gitlab.rs:104-108)
````
