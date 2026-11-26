# Peticion al unificador — TASK-151 (ronda 1)

- Tarea: TASK-151 — Regla 4D: Identidad de tarea y arreglo de formato-1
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
una sola regla de ID de tarea (con troceo) que usen git, tarea, estado y toma, y una sola decisión del arreglo de formato-1; AnotacionConDueno lee el número de hito o deja de prometerlo. (docs/auditoria-4d-2026-11-25.md, ola 1)
````

### Criterios de aceptacion

````
4D-01 (Duplicacion IMPORTANTE, crates/tc2/src/git/mod.rs:258) corregido y comprobado contra el informe: Divergente. Qué es un ID de tarea válido se decide con tres reglas: git::es_id (TASK- y 3 o más cifras), tarea::id_valido en crates/tc2/src/tarea/modelo.rs:109-117 (acepta letra final de troceo) y estado::es_tarea_md en...
4D-02 (Duplicacion IMPORTANTE, crates/tc2/src/estado/dueno.rs:98) corregido y comprobado contra el informe: La regla formato-1 da arreglo=tc2 actualizar se decide en tres sitios: con_dueno (dueno.rs:98), con_rechazo en crates/tc2/src/ciclo/mod.rs:297 y rechazo_de_toma en crates/tc2/src/toma/mod.rs:124. Pendiente anotado en TASK-149
4D-03 (Desviacion MENOR, crates/tc2/src/estado/dueno.rs:49) corregido y comprobado contra el informe: AnotacionConDueno documenta que en approve-hito el id es el número del hito (lo escribe plan/aprobar.rs:363-371), pero leer (dueno.rs:77-87) exige git::es_id y devuelve None. MEN-1 de TASK-149
````
