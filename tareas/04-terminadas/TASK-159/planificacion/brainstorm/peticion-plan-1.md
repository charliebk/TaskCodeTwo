# Peticion de redaccion del plan — TASK-159 (ronda 1)

- Tarea: TASK-159 — Regla 4D: tests/comun, entornos y git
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
  - criterios_aceptacion: 10 criterios (umbral: 5) (+1)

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
entorno ssh y sin red, puerto cerrado, clave ssh, hook que deniega, ficheros de la rama de estado, identificar y un git aislado que puede fallar, todo desde tests/comun. (docs/auditoria-4d-2026-11-25.md, ola 9)
````

### Criterios de aceptacion

````
4D-32 (Duplicacion IMPORTANTE, crates/tc2/tests/init.rs:45) corregido y comprobado contra el informe: git_ssh, git_sin_red y git_con_ssh son idénticos a crates/tc2/tests/identidad.rs:138-162 y rehacen Fixture::entorno_ssh y entorno_sin_red (tests/comun/remoto.rs:34-62); más variantes en siguiente.rs:138-148, frescura.rs:26-34 y tablero.rs:465-472. Residuo...
4D-33 (Duplicacion IMPORTANTE, crates/tc2/tests/identidades.rs:385) corregido y comprobado contra el informe: Puerto local cerrado (bind a 127.0.0.1:0 y soltar) cuatro veces: aquí y en línea en crates/tc2/tests/actualizar_cli.rs:218-221, identidad.rs:316-319 y plataforma.rs:493-496. Además Arnes::intentar_con solo reenvía (plataforma_e2e.rs:95-103)
4D-34 (Duplicacion IMPORTANTE, crates/tc2/tests/estado_casos.rs:477) corregido y comprobado contra el informe: La clave SSH desechable (ssh-keygen ed25519 sin frase) está en línea aquí, en crates/tc2/src/git/estado.rs:630-636, en el helper clave() de tests/aprobar.rs:122-132 y en identidades.rs:45 y :54
4D-35 (Duplicacion IMPORTANTE, crates/tc2/tests/git_casos_limite.rs:111) corregido y comprobado contra el informe: El hook pre-receive que deniega (guion y chmod 755) aparece en git_casos_limite.rs:111-117, :135-147 y crates/tc2/tests/estado_casos.rs:147-153
4D-36 (Duplicacion IMPORTANTE, crates/tc2/tests/estado_casos.rs:186) corregido y comprobado contra el informe: ls-tree de la rama de estado en línea en estado_casos.rs:186, :285, :517 y :537; crates/tc2/tests/estado_bordes.rs:18-23 ya lo tiene como ficheros()
4D-37 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:643) corregido y comprobado contra el informe: Rehace en línea comun::remoto::identificar (crates/tc2/tests/comun/remoto.rs:242-246)
4D-38 (Desviacion MENOR, crates/tc2/tests/estado_casos.rs:36) corregido y comprobado contra el informe: git lanzado sin aislar la configuración del usuario, contra la regla de A8-20; igual en crates/tc2/tests/revision.rs:477-485. comun no ofrece un git aislado que pueda fallar
4D-39 (Desviacion MENOR, crates/tc2/tests/actualizar_cli.rs:130) corregido y comprobado contra el informe: Lanza la copia del binario sin la base de orden_tc2 (LC_ALL, GIT_TERMINAL_PROMPT y tokens quitados)
4D-40 (Desviacion MENOR, crates/tc2/tests/agente_git/mod.rs:56) corregido y comprobado contra el informe: Rehace la carpeta temporal, el gitconfig aislado y el Drop de Fixture::nueva (crates/tc2/tests/comun/mod.rs:42-63)
4D-41 (Desviacion MENOR, crates/tc2/tests/progreso.rs:266) corregido y comprobado contra el informe: Crea una carpeta temporal fuera de una Fixture que nadie borra
````
