# Peticion de redaccion del plan — TASK-169 (ronda 1)

- Tarea: TASK-169 — Regla 4D: Menores de documentacion, tests y fixtures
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
  - criterios_aceptacion: 10 criterios (umbral: 5) (+1)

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
textos que citan la 0.16 o fases viejas, tests en su sitio y sin bloques repetidos, dos cierres simplificados y fixtures recortados a lo que se lee. (docs/auditoria-4d-2026-11-25.md, ola 19)
````

### Criterios de aceptacion

````
4D-105 (Desviacion MENOR, .github/workflows/ci.yml:3) corregido y comprobado contra el informe: Caso A11-06, abierto. La cabecera dice que la CI de verdad llega con F5-1
4D-106 (Desviacion MENOR, CHANGELOG.md:67) corregido y comprobado contra el informe: Caso A11-07, abierto. Sigue poniendo F2-12 taskctl actualizar --cli
4D-107 (Desviacion MENOR, crates/tc2/src/i18n/catalogo/plataforma.rs:208) corregido y comprobado contra el informe: ARREGLO_RAMA_PROTEGIDA_GITLAB remite a taskctl setup (0.16) en vez de tc2 init --aplicar-puertas
4D-108 (Desviacion MENOR, crates/tc2/src/ciclo/mod.rs:524) corregido y comprobado contra el informe: El test de config::de_base_o_suelo vive en ciclo y repite a mano la publicación de config (:543-553 frente a :577-585)
4D-109 (Diluvio MENOR, crates/tc2/tests/revision.rs:304) corregido y comprobado contra el informe: El bloque de config con revisor_id está dos veces (:304-311 y :454-461) y los informes van en línea aunque existen rojo() y pendiente() (:426-435)
4D-110 (Diluvio MENOR, crates/tc2/tests/hallazgos.rs:107) corregido y comprobado contra el informe: La carga del esquema se repite tres veces (:107-113, :482-488 y :743-749)
4D-111 (Diluvio MENOR, crates/tc2/src/tarea/modelo.rs:681) corregido y comprobado contra el informe: El cierre linea se define dos veces, idéntico, en Tarea::escribir (:681-686 y :717-722)
4D-112 (Diluvio MENOR, crates/tc2/src/roadmap/mod.rs:434) corregido y comprobado contra el informe: Las ramas Ok(None) y Err(r) construyen el mismo informe y solo cambia el motivo
4D-113 (Diluvio MENOR, crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-046/tarea.md:25) corregido y comprobado contra el informe: Los 10 tarea.md del fixture llevan entre el 70 y el 85 por ciento de secciones que seleccion no lee
4D-114 (Diluvio MENOR, crates/tc2/tests/fixtures/estimacion/paridad-poc-f1-17.json:209) corregido y comprobado contra el informe: Unos 44 KB son 21 tarea.md casi idénticos y campos (pct, fuente) que el test no lee; bastarían especificaciones compactas
````
