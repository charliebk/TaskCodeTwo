# Peticion al unificador — TASK-155 (ronda 1)

- Tarea: TASK-155 — Regla 4D: Preambulo de ordenes con dueno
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
Aprobar y toma usan tarea_propia, dueno() y rechazo() en un sitio, traer común y una función que escribe la fase en tarea.md. (docs/auditoria-4d-2026-11-25.md, ola 5)
````

### Criterios de aceptacion

````
4D-15 (Duplicacion IMPORTANTE, crates/tc2/src/plan/aprobar.rs:179) corregido y comprobado contra el informe: Caso A8-07, parcial. Aprobar::aplicar (:179-180, :198-200) y aprobable (:229-237) reparten otra copia del preámbulo de tarea_propia (crates/tc2/src/estado/dueno.rs:22-37); sigue el de toma (toma/operacion.rs:163, :183-191) y los métodos dueno() y rechazo()...
4D-16 (Duplicacion IMPORTANTE, crates/tc2/src/plan/mod.rs:405) corregido y comprobado contra el informe: traer (localizar el principal y hacer fetch si hay remoto, saliendo con su informe) está copiado en línea en crates/tc2/src/ciclo/mod.rs:201-209 y :330-338, revision/mod.rs:200-207 y toma/mod.rs:133-140
4D-17 (Duplicacion IMPORTANTE, crates/tc2/src/revision/operacion.rs:162) corregido y comprobado contra el informe: Escribir la fase en tarea.md (actualizado, anadir_transicion con fecha, fase, modo, decidido_por y VERSION, y el Cambio) está copiado en crates/tc2/src/ciclo/operacion.rs:96-110, plan/aprobar.rs:257-273, plan/operacion.rs:493-507 y toma/operacion.rs:236-246
````
