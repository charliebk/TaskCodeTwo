# Peticion de redaccion del plan — TASK-163 (ronda 1)

- Tarea: TASK-163 — Regla 4D: Listas repetidas en verificacion, revision e i18n
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-27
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
perfiles, check revision-ia y nombres de petición con una sola fuente; USO global generado de los USO_*, todos() comprobado contra los módulos y un solo recorrido de huecos. (docs/auditoria-4d-2026-11-25.md, ola 13)
````

### Criterios de aceptacion

````
4D-64 (Duplicacion IMPORTANTE, crates/tc2/src/verificacion/ejecutar.rs:40) corregido y comprobado contra el informe: La lista de perfiles de F1-7 está en PERFILES de ejecutar.rs:40, en crates/tc2/src/verificacion/informe.rs:21 y en el match de perfil_de (ejecutar.rs:305-310), sin test que las compare
4D-65 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/ronda.rs:112) corregido y comprobado contra el informe: Qué check revision-ia cuenta se decide dos veces en el mismo fichero: revision_de_origen (:112-115) y el retain de elegir (:159-164)
4D-66 (Duplicacion IMPORTANTE, crates/tc2/src/plan/operacion.rs:253) corregido y comprobado contra el informe: Dos lectores de los nombres peticion-x-n.md con reglas de número distintas: ronda_mayor y juegos_de_rondas (crates/tc2/src/plan/aprobar.rs:126-150)
4D-67 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/catalogo/cli.rs:13) corregido y comprobado contra el informe: Divergente. El USO global reescribe a mano el uso de cada orden y ya le faltan doctor --recursos, init --aplicar-puertas, status --seguir y la orden seleccion entera; la fuente son los USO_* de cada orden
4D-68 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/catalogo/mod.rs:33) corregido y comprobado contra el informe: todos() repite a mano los pub mod de mod.rs:4-27; si se quita uno, catalogo_completo (crates/tc2/src/i18n/mod.rs:441) deja de revisarlo sin avisar
4D-69 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/mod.rs:289) corregido y comprobado contra el informe: El recorrido de huecos con llaves está en Mensaje::texto y en huecos (crates/tc2/src/i18n/mod.rs:341-357); si cambia la sintaxis, catalogo_completo compara otros huecos
````
