# Peticion de redaccion del plan — TASK-061c (ronda 1)

- Tarea: TASK-061c — orden tc2 espejo (parte c de TASK-061)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-08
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
  - dependencias: 1 dependencias (TASK-061b) (+1)

Los dos niveles coinciden. Se lanzan 1 rol.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Lo que el rol no cubrio: contrastado contra los criterios de aceptacion.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es el plan.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.

## Enunciado de la tarea

### Objetivo

````
Parte c del troceo de TASK-061 (F8-4 Espejo opcional en issues de GitHub o GitLab), partes TASK-061a, TASK-061b, TASK-061c en la rama feature/task-061-f8-4-espejo-opcional-en-issues-de-github.

`espejo.rs`, `cuerpo_espejo` en `tablero.rs`, `tablero_en` y `Leido` a `pub(crate)`, despacho en `lib.rs::orden_tablero`, textos i18n. Depende solo de la parte a.
````

### Criterios de aceptacion

````
`tc2 espejo --json` con persona da `espejo ok issue=N commit=<12>` y un único `crear` con la marca y cada ID de `board --json`; repetir sin cambios da `sin-cambios` y tras un cambio de estado `actualizado=si` (tests `c1a_crea_el_issue_con_el_tablero`, `c1b_cambio_de_estado_actualiza_el_mismo`)
`tc2 espejo` no cambia la rama de estado (local ni `origin`) ni `tareas/`, y sobrescribe un issue editado en la plataforma sin llevar lo leído al estado (tests `c2a_no_escribe_en_la_rama_de_estado`, `c2b_edicion_en_la_plataforma_se_sobrescribe`)
`cuerpo_espejo` da los mismos bytes con y sin hora de sincronización e inactivas (test `cuerpo_espejo_no_depende_de_la_hora`); `cargo test` y `cargo clippy -- -D warnings` en verde
````
