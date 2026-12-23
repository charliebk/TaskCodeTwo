# Plan — TASK-238: la CI reconoce las ramas chore de las tareas

(Consolidado por el unificador a partir de 4 roles: arquitectura, riesgos, testing y dominio, ronda 1, todos leidos sobre develop 820ffeba. No falta ninguna salida. Los desacuerdos se senalan y se resuelven, no se promedian. Hay discrepancias reales (sufijo `[a-z]?`, como extrae el lint, que dice la doc), asi que no salta la alarma de «todos de acuerdo».)

## Enfoque propuesto

Duracion estimada: 40 min (senales: 4 ficheros tocados mas una linea de un test existente (`.github/workflows/carril.yml`, `.github/workflows/revision-ia.yml`, `docs/ci/carril.md`, `crates/tc2/tests/carril.rs`, y un caso en `xtask/src/workflows.rs`); 2 criterios; cambio de datos, no de forma (arquitectura); 2 tests nuevos y un caso anadido; verificacion local con dos `cargo test` en serie; un solo commit; sin E2E en GitHub)

Hoy hay tres copias del mismo `sed` que saca la tarea del nombre de la rama, mas una cuarta en prosa (testing, comprobado por el unificador con Grep fuera de `tareas/`):

- `.github/workflows/carril.yml:147`: `s#^(feature|fix|hotfix)/task-([0-9]{3,}[a-z]?)-.*#TASK-\2#p`
- `.github/workflows/revision-ia.yml:328` (paso «Ronda anterior») y `:365` (paso «Seleccion y prompts»): `s#^(feature|fix|hotfix)/task-([0-9]{3,})-.*#TASK-\2#p` (sin `[a-z]?`)
- `docs/ci/carril.md:19`: `` `feature|fix|hotfix/task-NNN-...` ``

La fuente de verdad es `tc2::tarea::TIPOS = ["feature","fix","chore","hotfix","release"]` (`crates/tc2/src/tarea/modelo.rs:13`, reexportada en `tarea/mod.rs:33`). Una rama `chore/task-NNN-*` no casa: `id` vacio, sin `--tarea`, y el check `carril` sale **verde por rutas** sin leer la tarea (`carril.yml:153-156`): falla abierto (dominio 4, testing). En revision-ia, ronda y seleccion de revisoras van sin la tarea.

Orden (primero el rojo, despues el arreglo; arquitectura):

1. **Tests en rojo contra develop.** Se escriben T1 y T2 (abajo) en `crates/tc2/tests/carril.rs` y el caso de T3 en `xtask/src/workflows.rs`, y se comprueba que fallan antes de tocar los YAML. Se anade a la cabecera `//!` de `carril.rs` una linea `TASK-238: lint de los regex de rama de tarea de los workflows y de docs/ci/carril.md` (arquitectura), para que el lint no quede escondido en un fichero que se presenta como «`tc2 carril` lanzado como binario».
2. **Los tres regex, iguales caracter a caracter**:
   `id=$(printf '%s' "$RAMA" | sed -nE 's#^(feature|fix|chore|hotfix)/task-([0-9]{3,}[a-z]?)-.*#TASK-\2#p')`
   En `carril.yml:147` solo entra `chore|`. En `revision-ia.yml:328` y `:365` entra `chore|` y el sufijo de troceo `[a-z]?` (decision D1). No cambian pasos, permisos, entradas ni salidas de `workflow_call` (arquitectura: no hay ruptura de interfaz).
3. **`docs/ci/carril.md:19`**: la regla y la lista (decision D3): «La tarea sale del nombre de la rama de tarea, `<tipo>/task-NNN[a]-...` con cualquier tipo de `TIPOS` salvo `release` (hoy `` `(feature|fix|chore|hotfix)/task-NNN-...` ``): `release` no tiene rama de tarea, `tc2 start` la rechaza con `tipo-release`.» Mas una frase para los consumidores fijados por SHA (decision D5): hasta que suban el SHA de `carril.yml` y `revision-ia.yml`, sus ramas `chore/task-*` y las de subtarea en revision-ia siguen saliendo sin tarea; al subirlo, una rama `chore/task-NNN-*` cuya tarea no se lea da `carril` en rojo.
4. Verificacion local (abajo), un solo commit con tests, YAML y doc juntos (riesgos, vuelta atras: el revert tiene que llevarse los dos o no pasa la CI).

## Reutilizacion (Regla 4D)

- `tc2::tarea::TIPOS` (`crates/tc2/src/tarea/modelo.rs:13`; usos: `alta.rs` y su test `rama_derivada_por_tipo_pasa_rama_valida` en `alta.rs:932`, `Carril::declarado` en `carril.rs:75`, validacion del frontmatter): se compara contra ella, menos `release`. No se escribe una lista literal de cuatro tipos en el test (testing, trampas; dominio 6).
- Patron de los tests de integracion que leen ficheros del repo con `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../...")` (`crates/tc2/tests/importar.rs:509`, `tests/plugin.rs:92`): T1 y T2 leen asi los workflows y la doc. No se crea modulo nuevo en `tests/comun`.
- Quitar CRLF antes de comparar, como `sin_crlf` (`xtask/src/workflows.rs:990`): no se puede importar desde `crates/tc2` (xtask no es dependencia), asi que se aplica en el propio test con `replace("\r\n", "\n")`, una linea; no se copia la funcion.
- Arnes de comportamiento ya existente `el_check_carril_falla_cerrado` (`xtask/src/workflows.rs:3948`, con `run_del_paso` y `bash`, `git`/`tc2`/`gh` de pega): T3 es un caso mas en ese test (junto a `calcular(sin_tarea, 0, "fix/task-999-x")` de `:3996`), no un arnes nuevo.
- Se crea nuevo solo: dos funciones `#[test]` y un ayudante privado que, dada una linea, devuelve `(alternancia, grupo_id)` o falla. Motivo: no hay extractor de regex de rama en el repo; el lint de workflows de xtask (`lint_carril`, perfiles `CARRIL`/`REVISION`) no puede ver `TIPOS` porque `xtask/Cargo.toml` no depende de `tc2`, y meterlo alli obligaria a copiar la lista, que es la deriva que se quiere evitar (arquitectura). El criterio lo pone en `carril.rs` y es la eleccion correcta.

## Fuera de alcance

- `crates/tc2/src/estimacion/historico.rs:7,117` (`merge(feature|fix): ...`): describe el formato historico de la 0.16, otro contrato; anadirle chore cambiaria la lectura de datos antiguos (dominio, arquitectura).
- `docs/adr/F1-16-lotes-desatendidos.md:585` y `docs/adr/F1-17-progreso-y-estimacion.md:15`: citan `feature|fix/task-NNN` en decisiones ya cerradas (lotes, historico 0.16); no son la regla de la CI. `docs/ci/revision-ia.md:100,212` solo da `feature/task-NNN-...` como ejemplo (arquitectura).
- Los asuntos de commit `chore(TASK-NNN)` de la rama de estado: otro significado de «chore» (dominio 2).
- P4 de testing: ejecutar los pasos «Ronda anterior» y «Seleccion y prompts» de `revision-ia.yml` con un `tc2` de pega que registre `--tarea`. Caro (leen `ronda.json`, `jq`, varios ficheros); queda como seguimiento S1.
- Sacar el regex a un script o variable compartida (`scripts/rama-a-tarea.sh`): eliminaria la triplicacion de raiz, pero cambia la forma de dos workflows reutilizables; seguimiento S2. Si se hace, T1 se pone en rojo por el conteo exacto y hay que mover la prueba a comportamiento (testing, envejecimiento).
- Repos consumidores (Topoplanet y demas): no se tocan; solo la nota de la doc (D5).
- GitHub: nada se prueba alli. El repo no tiene llamador propio de `carril.yml` ni de `revision-ia.yml` (riesgos), asi que el «funciona» en real llega cuando un consumidor suba el SHA; aqui la evidencia es T3 (comportamiento del `run` real con bash) y T1/T2.
- `CHANGELOG.md`: lo escribe `tc2 finish` desde el frontmatter; no se edita a mano.

## Desacuerdos entre roles, y como se resuelven

- **D1. El sufijo `[a-z]?` de revision-ia.** Dominio (5 y pregunta 1) y riesgos (modo 4 y su mayor preocupacion) lo quieren alineado aqui: `id_valido` acepta `TASK-NNNa` (`modelo.rs:166-175`), `nombre_de_rama` lo pone en minusculas (`git/mod.rs:323`), y `fix/task-185a-x` o `chore/task-238a-x` salen hoy sin `--tarea` en revision-ia aunque casen en carril. Arquitectura lo separa: el lint debe comparar solo la alternancia «o mezclaria esta tarea con otra divergencia que no le toca». Testing no decide, pero exige que, si no se corrige, se diga y no se oculte. **Gana alinear (dominio y riesgos)**: (1) es el mismo fallo de dominio que corrige esta tarea, una rama de tarea no reconocida que falla abierta (RR-08), solo que con letra en vez de con chore; (2) se tocan exactamente las mismas dos lineas, el coste son 7 caracteres; (3) permite que T1 exija que los tres regex sean identicos, que es lo unico que cierra el riesgo principal de riesgos (las dos extracciones de revision-ia separandose sin error visible), cosa que «contiene chore» no consigue. La objecion de arquitectura (no mezclar) se respeta en el test: alternancia e identificador se comprueban con aserciones separadas y mensajes distintos, no como un todo opaco.
- **D2. Como encuentra el lint los regex.** Arquitectura: buscar las lineas `sed -nE 's#^(` ancladas en `/task-` y exigir un conteo exacto (1 + 2). Testing: recorrer **todas** las lineas con `/task-`, para que un regex escrito de otra forma no escape al filtro. **Gana testing, con el conteo exacto de arquitectura**: toda linea de `.github/workflows/*.yml` que contenga `/task-` tiene que tener la forma completa esperada o el test falla; y el conteo por fichero es exactamente `carril.yml` 1, `revision-ia.yml` 2, el resto 0. Es un superconjunto de la propuesta de arquitectura y cubre el caso que ella misma senala (otro delimitador, `[[ =~ ]]`).
- **D3. Que dice `docs/ci/carril.md`.** Arquitectura y testing: anadir `chore` a la lista. Dominio: la regla («cualquier tipo de `TIPOS` salvo release») y la lista solo como ejemplo, porque la lista ya se desfaso una vez. **Se hacen las dos**: regla con el motivo de `release` y, entre parentesis, la lista literal en un fragmento con forma fija `` `(…)/task-NNN-...` ``. La lista es lo que pide el criterio 1 y lo que T2 ancla; la regla es lo que evita que la proxima persona tome la exclusion de `release` por una omision (riesgos 5, dominio 6).
- **D4. Prueba de comportamiento (P3).** Testing la recomienda como complemento porque el lint de texto no ve, por ejemplo, `sed -nE` → `sed -n`; arquitectura y los demas no la piden. **Se incluye, acotada** (ciclo corto, pero barata): dos casos en el test existente de xtask, sin arnes nuevo. P4 (revision-ia con comportamiento) queda como seguimiento S1 por coste.
- **D5. Aviso a consumidores fijados por SHA.** Dominio (pregunta 2) y riesgos (compatibilidad) piden decirlo; arquitectura solo constata que no hay ruptura de interfaz. **Se anade una frase en `docs/ci/carril.md`**; no se tocan sus repos.
- **D6. PR abiertos de ramas chore.** Dominio (pregunta 3) pide revisar con `tc2 board` antes del finish; riesgos ya comprobo con `git branch -a` que no hay ninguna `chore/task-*` ni `release/task-*`. **Se repite la comprobacion de riesgos al final de la implementacion** (`git branch -a`); si apareciera alguna con PR, se relanza su `carril` tras el merge. No se espera ninguna.

## Riesgos aceptados y que los contiene

- **Ramas `chore/task-NNN-*` que pasaban en verde pasan a rojo** si su tarea no se lee de `taskcodetwo/tareas` (rama de estado sin traer, tarea sin publicar o inexistente) (riesgos 2). Es lo buscado (falla cerrado). Lo contiene: el texto del rojo ya existente (`carril: sin la tarea TASK-NNN`, `carril.yml:160-163`), que se arregla con re-run o publicando la tarea, y la nota de la doc.
- **El carril de un PR chore puede subir a mitad de vida** (riesgos 3): con `--tarea`, el efectivo es `max(minimo, declarado)` (`seleccion/carril.rs:145-150`) y una tarea chore subida a riesgo-alto deja de salir con un carril menor. Es lo correcto; no hay PR chore vivos en este repo (D6). En consumidores llega al subir el SHA y la nota de la doc lo dice.
- **Lo mismo con las subtareas `[a-z]` en revision-ia** (consecuencia de D1): ahora llevan `--tarea`, asi que ronda y revisoras salen con el carril y la complejidad de la tarea, posiblemente con mas revisoras y mas gasto. Es lo correcto (dominio 5).
- **revision-ia sin prueba de comportamiento** (P4 aplazado): un cambio que rompa el `sed` de revision-ia de forma que el texto siga igual no se detecta. Lo contiene T1, que exige la linea completa, caracter a caracter igual a la de `carril.yml`, y T3 prueba el comportamiento de esa misma linea en `carril.yml`.
- **El lint es de texto y fragil ante un refactor** (testing, envejecimiento): si el regex pasa a script o variable, T1 se pone en rojo por el conteo. Se acepta: rojo es la respuesta correcta y obliga a mover la prueba a comportamiento (S2).
- **Un comentario futuro con `/task-` en un workflow pone T1 en rojo.** Se acepta como conservador; el mensaje del test dira que linea y por que.
- **La exclusion de `release` esta escrita a mano en el test** (testing, envejecimiento): lleva un comentario con el motivo (`tipo-release`, `toma/mod.rs:256`) para que nadie la copie a ciegas.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio): criterio 1 (regex y doc incluyen chore) → T1 y T2; criterio 2 (lint sobre TIPOS salvo release, rojo al quitar chore) → T1, con T3 de complemento de comportamiento. Total: 2 tests nuevos y 2 casos en un test existente. Dentro del presupuesto.

**T1 — `los_regex_de_rama_de_tarea_cubren_los_tipos_salvo_release`** (`crates/tc2/tests/carril.rs`):
- `esperados`: `tc2::tarea::TIPOS` sin `release`, como `Vec<&str>` ordenado (comentario: release no tiene rama de tarea; `start` la rechaza con `tipo-release`).
- Recorre cada `.github/workflows/*.yml` (con `read_dir`, sin CRLF); toda linea que contenga `/task-` debe, tras `trim`, tener exactamente la forma `id=$(printf '%s' "$RAMA" | sed -nE 's#^(ALT)/task-(ID)-.*#TASK-\2#p')`, extraida con `strip_prefix`/`split_once`, sin `contains` sobre el fichero entero.
- Conteo exacto de apariciones por fichero: `carril.yml` 1, `revision-ia.yml` 2, cualquier otro 0.
- Las tres lineas son identicas entre si (`assert_eq!`).
- `ID == "[0-9]{3,}[a-z]?"` en las tres (asercion separada, mensaje «sufijo de troceo»).
- `ALT.split('|')` a `Vec`, ordenado, `assert_eq!` con `esperados`. Nada de `HashSet` ni de `contains` por tipo (detectaria mal duplicados y tipos de mas).
- Mutaciones que lo ponen en rojo: (a) quitar `chore|` de cualquiera de los tres regex; (b) anadir `release|`; (c) `fix|fix`; (d) un cuarto regex con `/task-` en cualquier workflow, o una reescritura con otro delimitador o `[[ =~ ]]`; (e) anadir un tipo a `TIPOS` sin tocar los YAML; (f) quitar `[a-z]?` de `revision-ia.yml:328` o `:365`; (g) `sed -nE` → `sed -n`, `\2` → `\1`, quitar `^`.

**T2 — `la_doc_del_carril_nombra_los_tipos_de_rama_de_tarea`** (`crates/tc2/tests/carril.rs`):
- En `docs/ci/carril.md`, exactamente una aparicion del fragmento `` `(ALT)/task-NNN-...` ``; `ALT` comparada igual que en T1 con `esperados`.
- Mutaciones: quitar `chore|` de la doc; duplicar el fragmento con otra lista (conteo); anadir un tipo a `TIPOS`.

**T3 — dos casos en `el_check_carril_falla_cerrado`** (`xtask/src/workflows.rs:3948`, junto a `:3996`): `calcular(sin_tarea, 0, "chore/task-999-x")` y `calcular(sin_tarea, 0, "chore/task-999a-x")` dan `conclusion=failure`. Hoy dan `success` (falla abierto). El caso con `ok` no se usa porque da `success` tambien cuando el regex no casa (testing, trampas). La lista va escrita a mano porque xtask no depende de tc2; T1 es la que la ata a `TIPOS`.
- Mutaciones: (a) quitar `chore|` en `carril.yml`; `sed -nE` → `sed -n` (BRE, el texto del grupo no cambia); quitar `[a-z]?` en `carril.yml`.

Pruebas existentes: ninguna cambia de expectativa (testing). `rama_derivada_por_tipo_pasa_rama_valida` (`alta.rs:932`) sigue siendo la red del lado productor; `el_llamador_de_carril_esta_una_sola_vez_en_la_guia` lee otro bloque de `carril.md`.

Verificacion local (en serie, nunca dos cargo a la vez, `CARGO_TARGET_DIR=C:\Users\nullcad2025\AppData\Local\pruebas-claude\taskcodetwo\task-238\target`):
1. Antes de tocar los YAML: `cargo test -p tc2 --test carril regex_de_rama` y `la_doc_del_carril` en rojo; despues `cargo test -p xtask el_check_carril_falla_cerrado` en rojo. Se guarda la salida como evidencia.
2. Tras el arreglo, los mismos tres en verde; despues `cargo test -p tc2 --test carril` entero y `cargo test -p xtask` (lint de workflows: `lint_carril` y perfiles `REVISION`), `cargo clippy` y `cargo fmt --check` de los crates tocados. Solo la CI que toca (ciclo corto).
3. La revisora reproduce al menos las mutaciones (a) en `revision-ia.yml:365`, (f) y `sed -n` contra T1/T3.
No se toca GitHub para probar.

## Decisiones

(Modo automatico: las preguntas abiertas se resuelven con lo recomendado.)

1. **Sufijo `[a-z]?` en revision-ia: se alinea en esta tarea** y los tres regex quedan identicos (D1; pregunta 1 de dominio, con su recomendacion).
2. **Extraccion del lint por toda linea con `/task-` de todos los workflows, con conteo exacto 1/2/0 e identidad de las tres lineas** (D2).
3. **Doc: regla con el motivo de `release` mas la lista literal anclada** (D3; pregunta 4 de dominio).
4. **Comportamiento: dos casos en el test existente de xtask; P4 a seguimiento S1** (D4).
5. **Consumidores: una frase en `docs/ci/carril.md`, sin tocar sus repos ni el CHANGELOG** (D5; pregunta 2 de dominio).
6. **PR chore abiertos: se repite `git branch -a` antes del finish** (D6; pregunta 3 de dominio). No se espera ninguno.
7. **`historico.rs` y los ADR cerrados no se tocan** (dominio, arquitectura).
8. Seguimientos propuestos (no se crean en esta tarea; los da de alta quien orqueste): **S1** prueba de comportamiento de los dos pasos de `revision-ia.yml` con `tc2` de pega que registre `--tarea`; **S2** una sola definicion del extractor rama → tarea para los dos workflows.

## Lo que necesita decision de una persona

Nada bloquea la implementacion: todo lo abierto se ha resuelto con lo recomendado (Decisiones). Queda el checkpoint humano obligatorio: el plan no vale hasta `tc2 approve` de la persona, que en particular confirma D1 (ampliar el alcance al sufijo `[a-z]?` de revision-ia).

## Troceo

No se trocea: 40 min estimados, por debajo de 60.
