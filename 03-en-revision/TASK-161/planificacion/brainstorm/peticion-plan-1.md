# Peticion de redaccion del plan — TASK-161 (ronda 1)

- Tarea: TASK-161 — Regla 4D: Fecha, lectura y proceso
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
  - criterios_aceptacion: 8 criterios (umbral: 5) (+1)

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
ahora y la fecha civil solo en crate::fecha (con instante en distribucion para xtask), lectura::opcional y acotado en inventario, progreso y verificacion, un fallo de current_exe y un shell. (docs/auditoria-4d-2026-11-25.md, ola 11)
````

### Criterios de aceptacion

````
4D-51 (Duplicacion IMPORTANTE, crates/tc2/src/alta.rs:714) corregido y comprobado contra el informe: hoy() calcula a mano los segundos desde 1970, que es identidad::ahora (crates/tc2/src/identidad.rs:272-276); hay otra copia en plataforma/app_github.rs:306-311 y otra en línea en plataforma/errores.rs:67-70. Su sitio es crate::fecha
4D-52 (Desviacion MENOR, crates/tc2/src/inventario.rs:660) corregido y comprobado contra el informe: dias_desde_epoca, dias_del_mes y ms_de_iso siguen en inventario aunque fecha.rs:1-3 promete la fecha civil una sola vez. Pendiente anotado en TASK-150
4D-53 (Duplicacion IMPORTANTE, xtask/src/main.rs:431) corregido y comprobado contra el informe: fecha_utc copia el algoritmo de crates/tc2/src/fecha.rs:10-35. El motivo anotado (otro crate) no se sostiene: distribucion es la caja hoja que comparten xtask y tc2
4D-54 (Duplicacion IMPORTANTE, crates/tc2/src/inventario.rs:282) corregido y comprobado contra el informe: leer_fichero (lee, NotFound da None) es la lógica de lectura::opcional (crates/tc2/src/lectura.rs:44-50)
4D-55 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/mod.rs:363) corregido y comprobado contra el informe: Lectura de stdin con tope en línea que trunca en silencio sin usar crate::lectura; copiada en crates/tc2/src/verificacion/ejecutar.rs:137-138. Un stdin no UTF-8 deja la entrada vacía sin aviso
4D-56 (Duplicacion IMPORTANTE, crates/tc2/src/lib.rs:338) corregido y comprobado contra el informe: El fallo de current_exe (NO_SE_LEE_EL_EJECUTABLE, ruta=current_exe, error) está igual en crates/tc2/src/actualizar_cli.rs:151-159
4D-57 (Duplicacion IMPORTANTE, crates/tc2/src/proceso.rs:93) corregido y comprobado contra el informe: TASK-150 metió otra copia de la orden de shell según el sistema (cmd /c o sh -c), ya unificada en shell de crates/tc2/src/actualizar_cli.rs:770-782; otra en verificacion/ejecutar.rs:326
4D-58 (Desviacion MENOR, crates/tc2/src/seleccion/orden.rs:420) corregido y comprobado contra el informe: El doc (orden.rs:9-11) promete tratar las rutas igual por fichero y por stdin, pero --rutas - se decodifica estricto (:423) y --rutas fichero lossy (:425). Anterior a TASK-150
````
