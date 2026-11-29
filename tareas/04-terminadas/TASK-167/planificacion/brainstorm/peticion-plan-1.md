# Peticion de redaccion del plan — TASK-167 (ronda 1)

- Tarea: TASK-167 — Regla 4D: Scripts, workflows y xtask
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-29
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
  - criterios_aceptacion: 9 criterios (umbral: 5) (+1)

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
oráculo independiente para ultima_estable, un script común para la release de ensayo, ayudantes de mutación y de bash en xtask, un lector del TSV y los menores de distribucion, plantillas y fixtures. 4D-86 (A10-05) sigue a decisión de la persona. (docs/auditoria-4d-2026-11-25.md, ola 17)
````

### Criterios de aceptacion

````
4D-86 (Disfraz IMPORTANTE, instalar/install.sh:52) corregido y comprobado contra el informe: Caso A10-05, abierto por decisión de la persona (TASK-147). El comentario de :47 promete solo redirecciones a https y la rama wget no lo limita (tampoco :72 en ultima_version); lo acota el sha256
4D-87 (Duplicacion IMPORTANTE, .github/scripts/probar-instalador.sh:286) corregido y comprobado contra el informe: ultima_estable (TASK-147) copia ultima_version de instalar/install.sh:63-89, y el oráculo de sin_version (:325-327) calcula lo esperado con el mismo algoritmo que el producto: un defecto común seguiría en verde
4D-88 (Duplicacion IMPORTANTE, .github/workflows/release.yml:207) corregido y comprobado contra el informe: El montaje de la release de ensayo en 127.0.0.1 (SHA256SUMS, carpeta malo con el mismo awk, guarda cmp y http.server con espera) está otra vez en .github/scripts/probar-actualizar.sh:49-70
4D-89 (Duplicacion IMPORTANTE, xtask/src/workflows.rs:1719) corregido y comprobado contra el informe: El bucle de mutaciones del lint está escrito siete veces: :1719, :1836, :2798, :2848, :2903, :2959 y :3005
4D-90 (Duplicacion IMPORTANTE, xtask/src/workflows.rs:997) corregido y comprobado contra el informe: Lanzar bash con un run: y convertir su salida se repite en xtask/src/workflows.rs:1091-1105 (runner_propio)
4D-91 (Duplicacion IMPORTANTE, crates/tc2/src/grafo.rs:616) corregido y comprobado contra el informe: Dos lectores del fixture toolsaweb tareas.tsv con el mismo contrato: el otro en crates/tc2/tests/roadmap.rs:527-549, ya distintos (unwrap_or(u32::MAX) frente a unwrap); los include_str! también se repiten (grafo.rs:611-613 y roadmap.rs:520-522)
4D-92 (Diluvio MENOR, crates/distribucion/src/lib.rs:258) corregido y comprobado contra el informe: Caso A9-04, abierto. Predicado del sufijo y mensaje de error repetidos (frente a :170-174)
4D-93 (Desviacion MENOR, plantillas/gitlab/verificacion.gitlab-ci.yml:103) corregido y comprobado contra el informe: Caso A10-03, abierto. La clave sigue con 4 campos y sin ordenes (frente a .github/workflows/verificacion.yml:242-243)
4D-94 (Diluvio MENOR, crates/tc2/tests/fixtures/plataforma/github/observado.json:1) corregido y comprobado contra el informe: Caso A10-04, abierto. observado.json y gitlab/observado-e2e.json no los lee ningún test y los 6 de GitLab citan un observado.json que no está en su carpeta
````
