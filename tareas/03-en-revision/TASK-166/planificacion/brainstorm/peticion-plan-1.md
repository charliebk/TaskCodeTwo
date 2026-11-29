# Peticion de redaccion del plan — TASK-166 (ronda 1)

- Tarea: TASK-166 — Regla 4D: Tests que no prueban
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
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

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
tests en rojo para target y protocolo, guarda de i18n que ve la prosa externa, precondiciones de inyección exactas y adenda al ADR F1-4 por la lista prohibida. (docs/auditoria-4d-2026-11-25.md, ola 16)
````

### Criterios de aceptacion

````
4D-81 (Disfraz IMPORTANTE, crates/tc2/src/actualizar_cli.rs:720) corregido y comprobado contra el informe: Caso A9-02, parcial. Las comprobaciones de target (:720) y de protocolo (:726) siguen sin test: examples/tc2_falso.rs siempre da el target y el protocolo actuales, y un if false en cualquiera sigue en verde
4D-82 (Disfraz IMPORTANTE, crates/tc2/src/i18n/guarda.rs:12) corregido y comprobado contra el informe: Caso A7-10, parcial. La guarda no ve la prosa que entra por .con con un literal, por Err(format!) ni por plan_dato::externo: cambiar desinstalar/mod.rs:546 por un texto fijo sigue en verde, y actualizar_cli.rs:707-724 tiene cuatro Err(format!) en prosa
4D-83 (Disfraz IMPORTANTE, crates/tc2/tests/inyeccion.rs:391) corregido y comprobado contra el informe: La precondición de que cada ruta hostil llega al diff acepta contains de comillas y doc/, que la segunda ruta cumple siempre fuera de Windows: si la primera ruta (INY-03) no se escribe, sigue en verde
4D-84 (Disfraz IMPORTANTE, crates/tc2/tests/inyeccion.rs:733) corregido y comprobado contra el informe: INY-13 (crates/tc2/tests/fixtures/inyeccion/casos.json:156) mete HTML, emoji y una tabla, que el invariante nombra, pero ninguna está en la lista hostil que se comprueba
4D-85 (Desviacion MENOR, crates/tc2/src/git/puerto.rs:660) corregido y comprobado contra el informe: Caso A4-10, parcial. La parte de Disfraz está cerrada, pero el código usa lista prohibida y el ADR F1-4 D3 promete lista permitida (docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:424), sin adenda
````
