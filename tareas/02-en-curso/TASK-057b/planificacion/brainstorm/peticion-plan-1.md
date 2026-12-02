# Peticion de redaccion del plan — TASK-057b (ronda 1)

- Tarea: TASK-057b — hotfix, convergencia y adendas de ADR (parte b de TASK-057)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-02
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
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-057a) (+1)
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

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
Parte b del troceo de TASK-057 (F7-4 CHANGELOG generado al publicar, no en cada cierre), partes TASK-057a, TASK-057b en la rama feature/task-057-f7-4-changelog-generado-al-publicar-no-e.

Entrega: la llamada a `changelog::publicar` en la etapa b del hotfix de `finish`, la escritura en la convergencia del paso 2 de `release` y las adendas en F1-1 y F1-4 que nombran `CHANGELOG.md` en la rama de estado.


Suposiciones no verificadas: que `estado::transaccion` acepta una operacion sin `TASK-NNN` que escribe en la raiz otra ruta distinta de `ROADMAP.md` (mirar `config/validar.rs:382`, que reserva `ROADMAP.md`); que el lector de tareas (`estado/tareas.rs:291`) ignora `CHANGELOG.md` como ignora `ROADMAP.md`; que en el paso 2 `<c>^2` es el `develop` mergeado.
````

### Criterios de aceptacion

````
Tras el hotfix `v0.1.1`, su seccion, con la linea del PR del hotfix, queda encima de `v0.1.0` en el `CHANGELOG.md` de la rama de estado
Tras `release v0.2.0` despues del hotfix, su seccion queda encima, sin la vuelta del hotfix, y las de `v0.1.1` y `v0.1.0` siguen intactas byte a byte
Con el tag de la release ya puesto sobre el merge y sin seccion en el CHANGELOG, `tc2 release` sale `ok` y la escribe
Las adendas de 2026-12-02 en `docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md` y `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md` nombran `CHANGELOG.md` en la rama de estado y TASK-057
`cargo xtask verificar --perfil rapida` en verde
````
