# Peticion al unificador — TASK-156 (ronda 1)

- Tarea: TASK-156 — Regla 4D: Alta, importar y regeneracion del ROADMAP
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-26
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

(ninguna: esta tarea no lanza brainstorm, ver el bloque de complejidad)

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles coinciden. Se lanzan ningun rol.

## Como consolidas

No hay salidas de brainstorm que consolidar: redacta el plan directamente a partir del enunciado. Deja dicho en el plan que se redacto sin brainstorm y por que (el numero de roles sale del lookup de complejidad, no de un descuido).

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
un ayudante de alta que comparten lib e importar, una función de transacción con ROADMAP en estado o roadmap, una política de config de base con aviso y los restos de seleccion/orden. (docs/auditoria-4d-2026-11-25.md, ola 6)
````

### Criterios de aceptacion

````
4D-18 (Duplicacion IMPORTANTE, crates/tc2/src/lib.rs:719) corregido y comprobado contra el informe: La secuencia del alta (ids_con_rama, renombrar y pendiente=no sin red, con_ocupados, con_commits, transacción, referencia_a_uso; unas 17-20 líneas) se repite en crates/tc2/src/importar/mod.rs:318-341. Pendiente anotado en TASK-149
4D-19 (Duplicacion IMPORTANTE, crates/tc2/src/importar/mod.rs:336) corregido y comprobado contra el informe: Que la transacción regenera el ROADMAP (personas, generador, Contexto con generador) se decide en cinco sitios: aquí, toma::Entorno::escribir (crates/tc2/src/toma/mod.rs:71-76), lib.rs:736-739, revision/mod.rs:267-269 y roadmap/mod.rs:526-528. Absorbe...
4D-20 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/orden.rs:441) corregido y comprobado contra el informe: La política config de la base o el suelo con aviso config-de-base-no-leida está copiada en crates/tc2/src/revision/mod.rs:462-465 y seleccion/orden.rs:435-438 y :597-600, sin función propia junto a config::de_base y de_base_o_suelo
4D-21 (Diluvio MENOR, crates/tc2/src/seleccion/orden.rs:485) corregido y comprobado contra el informe: Caso A5-10, abierto. tabla_ilegible reescrito en línea (frente a :237-240), los dos cierres de error iguales (:411-417 y :563-569) y las tres lecturas con tope
````
