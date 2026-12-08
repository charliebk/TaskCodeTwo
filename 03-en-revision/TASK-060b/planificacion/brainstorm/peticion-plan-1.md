# Peticion de redaccion del plan — TASK-060b (ronda 1)

- Tarea: TASK-060b — ningún cambio del método sin dato (parte b de TASK-060)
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
  - dependencias: 1 dependencias (TASK-060a) (+1)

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
Parte b del troceo de TASK-060 (F8-3 Ciclo de iteracion), partes TASK-060a, TASK-060b en la rama feature/task-060-f8-3-ciclo-de-iteracion.

Clave `rutas_metodo` (claves, validación, config), subir `ficheros_de_rama` de `seleccion_de` a `paso`, la comprobación pura junto a `exige_autorrevision_4d`, el motivo `metodo-sin-dato` y los tests 1 y 2 del criterio 1. Depende de la parte a solo para que el dato citado tenga de dónde salir.

**Alternativas descartadas:**
- Informe dentro de `tc2 release`: confunde versión del proyecto con versión del método y acopla red y plataforma a `metricas`.
- Orden nueva `tc2 informe`: duplicaría `opciones`, `fuente` y `ci_de_filas`; un flag respeta P8.
- Exigir la cifra en `approve`: en diseño aún no se saben las rutas; en `review` el diff existe.
````

### Criterios de aceptacion

````
Con `rutas_metodo` declarada y un diff que casa, `tc2 review` sin sección `## Dato que lo motiva` (versión `vX.Y.Z` y una cifra) sale `rechazada motivo=metodo-sin-dato` (test de `metodo_con_dato`)
Con `rutas_metodo` vacía, ruta que no casa o tarea aprobada antes de `METODO_CON_DATO_DESDE`, no se exige nada (test)
`ficheros_de_rama` se calcula una sola vez en `paso` y se usa `confianza::cierre::compilar_glob`, sin un tercer compilador de globs; `cargo test` y `cargo clippy -- -D warnings` en verde
````
