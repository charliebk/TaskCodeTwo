# Brainstorm de riesgos — TASK-238, ronda 1

Base mirada: `develop` en 820ffeba (tras TASK-255 y TASK-194). Solo lectura.

## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

1. **Se arregla carril.yml y una sola de las dos líneas de revision-ia.yml.**
   `revision-ia.yml` saca el id dos veces y por separado: línea 328 (paso de
   ronda, `tc2 hallazgos ronda ... --tarea`) y línea 365 (selección,
   `tc2 revisoras ... --tarea`). Si solo cambia una, en una rama
   `chore/task-NNN-*` la ronda se calcula con la tarea y la selección sin ella
   (o al revés). Resultado: carril y complejidad distintos en dos pasos del
   mismo run. Revisoras y modelo salen del carril por rutas, no del de la tarea,
   y no hay error visible. Es el fallo más probable de una edición a mano en tres
   sitios.

2. **Una rama chore pasa a fallar en cerrado donde antes daba verde.** Hoy
   `chore/task-NNN-*` no casa: `id` vacío, sin `--tarea`, y en `carril.yml:156`
   `[ -z "$id" ]` da `success` con el carril solo por rutas. Con el cambio, si
   la tarea no se lee de `taskcodetwo/tareas` (rama de estado sin traer, línea
   132 con `|| echo`; tarea aún no publicada; id que no existe), sale
   `carril: sin la tarea TASK-NNN` en rojo (líneas 160-163). Escenario real:
   en un proyecto consumidor, una persona crea a mano `chore/task-12-limpieza`
   sin tarea en tc2 y su PR, que antes pasaba, queda bloqueado. Es lo que se
   busca (no bajar el carril), pero cambia lo que ve quien hoy pasa en verde.

3. **El carril de un PR chore puede subir a mitad de vida.** Con `--tarea`, el
   efectivo es `max(minimo, declarado)` (`seleccion/carril.rs:145-150`), y
   `Carril::declarado("chore")` es `Fix` (`carril.rs:75`, test en 582). Una
   tarea chore planificada con `--carril riesgo-alto` (como habría sido esta
   misma, ver Objetivo) hoy sale por rutas con un carril más bajo. Tras el
   cambio sube, y con él la política de puertas (aprobación de plan) y las
   revisoras de `revision-ia`. Un PR chore ya abierto puede pasar de verde a
   rojo, o pedir más revisoras y más gasto, en el siguiente push. Es lo correcto;
   el riesgo es la sorpresa.

4. **Las subtareas con letra siguen sin casar en revision-ia.** `carril.yml:147`
   admite `([0-9]{3,}[a-z]?)`, pero `revision-ia.yml:328` y `:365` solo
   `([0-9]{3,})`. `nombre_de_rama` pone el id en minúsculas
   (`git/mod.rs:323`), así que `chore/task-238a-x` o `fix/task-185a-x` no dan
   `--tarea` en revision-ia aunque se añada chore. Si la corrección solo amplía
   la alternancia de prefijos, el hueco de las subtareas sigue ahí, y un lint que
   solo mire la alternancia lo da por bueno.

5. **`release` excluido a propósito, sin dejar dicho por qué.** `TIPOS` es
   `["feature","fix","chore","hotfix","release"]` (`tarea/modelo.rs:13`) y
   `rama_de` produce `release/task-NNN-*` para el tipo release (test
   `alta.rs:932-937`). Tras el cambio, release seguirá sin `--tarea`, sin carril
   declarado ni fallo en cerrado. Si la exclusión no se justifica en
   `docs/ci/carril.md`, la próxima persona la tomará por la misma omisión que
   esta tarea corrige, o al revés: alguien la "arregla" y rompe el flujo de
   release.

6. **Desajuste doc/código.** `docs/ci/carril.md:19` repite la lista
   (`feature|fix|hotfix/task-NNN-...`) y además no menciona la letra opcional.
   Es una cuarta copia: el lint del criterio cubre los workflows, pero la doc
   puede quedarse atrás sin que nada lo detecte.

## Estados intermedios y fallos parciales

- **Commit a medias o PR con solo parte de los sitios:** ver el modo 1. No
  queda ningún estado persistente: los workflows no escriben en la rama de
  estado, solo publican check-runs sobre el head.
- **Rama de estado no traída** (`carril.yml:132`, fallo de red o de permisos):
  con chore incluido, esas ramas pasan de verde por rutas a rojo con
  `tarea-no-leida`. Es fallo en cerrado y se arregla con un re-run, pero ahora
  afecta a más PR.
- **Concurrencia:** no hay recurso compartido nuevo. Lo único es que el check
  `carril` no se recalcula hasta el próximo run de `verificacion`
  (`docs/ci/carril.md:161-163`): los PR chore abiertos al hacer el merge
  conservan su `carril` viejo, que puede ser verde, hasta otro push o un re-run.

## Compatibilidad hacia atrás

- **Consumidores fijados por SHA** (`docs/ci/carril.md:82`,
  `revision-ia.yml:65`): no notan nada hasta que suban el SHA. Al subirlo les
  llegan juntos los modos 2 y 3. Conviene que la nota de la versión lo diga.
- **Repo propio:** no hay llamador de `carril.yml` ni de `revision-ia.yml` en
  `.github/workflows/` (solo `verificacion`, `release`, `ci`, y los dos
  reutilizables). Aquí el cambio solo se ejerce si hay llamador o en un
  consumidor, así que el "funciona" se demuestra en un consumidor o no se
  demuestra.
- **Ramas existentes:** ahora no hay ninguna `chore/task-*` ni `release/task-*`
  en local ni en remoto (comprobado con `git branch -a`), así que en este repo
  no hay PR vivos afectados.
- **Ramas fuera de tc2 con forma `chore/task-<cifras>-*`:** ver el modo 2.
  Antes pasaban y ahora exigen una tarea en la rama de estado.

## Vuelta atrás

- `git revert` del commit: los workflows vuelven a ignorar chore y el lint
  nuevo (`crates/tc2/tests/carril.rs`) se pone en rojo. Hay que revertir los
  dos juntos, en un solo commit, o el revert no pasa la CI.
- No queda nada inservible: ni datos ni formato de la rama de estado. Los
  check-runs ya publicados con el carril alto se quedan hasta el próximo run.
- En los consumidores, la vuelta atrás es bajar el SHA fijado, sin más.

## El riesgo que más me preocupa (UNO solo)

**Las dos extracciones de `revision-ia.yml` (líneas 328 y 365) se separan.**
Ya están desalineadas con `carril.yml` (sin `[a-z]?`), y esta tarea las vuelve
a tocar a mano. Si una casa y la otra no, la ronda y la selección de revisoras
leen tareas distintas y no salta ningún error. Lo que lo cerraría es que las
tres sean exactamente la misma expresión, letra incluida, o una sola definición.
Un lint que compruebe "contiene chore" en cada una no basta.
