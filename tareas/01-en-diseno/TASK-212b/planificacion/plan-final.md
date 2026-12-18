# Plan — TASK-212b: plan e historia (120 min) (parte b de TASK-212)

(Lo consolida el unificador a partir de 3 roles lanzados en paralelo: arquitectura, riesgos y testing. Son 3 porque la complejidad declarada, alta, gana a la que da la heurística, simple; dominio no se lanzó. Los desacuerdos se señalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto
Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: 4 ficheros de codigo (`migrar/legado.rs`, `git/estado.rs`, `migrar.rs`, `migrar/historia.rs`) y 1-2 de tests, 2 capas (git y migrar), 2 criterios; supera los 120 del troceo por el camino de bytes y el cambio del hash del plan)
- Orden de arquitectura: 1) `legado.rs` gana `fila_fichero` y `en_legado`, puras y derivadas de `FILAS`; 2) `git/estado.rs` gana `blobs_de_bytes`, y `entradas_de_cambios` se reescribe encima, sin cambiar el comportamiento.
- 3) `planificar_sobre` emite una acción `clase=legado` por fichero: lo versionado con `blob=`, el id de `ls-tree`, y `.git/taskcode/X`, leído desde `dir_comun`, con `hash=sha256` y destino `legado/git-taskcode/X`. Aquí cambia el hash del plan (arquitectura).
- 4) `historia::construir` gana `de_legado(plan)`: el commit 3 pasa a `construir_commit_de_entradas(Some(&aplanado), aplanadas ++ legado, ..)`. Lo versionado reutiliza el blob sin leerlo y `.git/taskcode/` se lee una sola vez con `fs::read` (arquitectura). `CHANGELOG.md` no tiene ninguna pieza, solo un test (arquitectura, riesgos).

## Reutilizacion (Regla 4D)
- `crate::glob::compilar` y `legado::FILAS` — `migrar/legado.rs` — son la única lista de rutas, sin otra lista en `migrar.rs` ni en `historia.rs` (arquitectura). `dir_comun` (`git/estado.rs:78`) sirve para leer `.git/taskcode/` desde un worktree (arquitectura, riesgos).
- `distribucion::sha256::hex` (`crates/distribucion/src/sha256.rs:15`, ya usado en `migrar.rs:160,364,427` y `historia.rs:212`) — da el `hash=` de `.git/taskcode/`. Arquitectura no lo nombra; lo ha buscado el unificador y no se crea otro.
- Para los tests: `Fixture` (`tests/comun/mod.rs:53`), `repo_aplicable` (`tests/actualizar_proyecto.rs:1037`), `COMUN_016` (`tests/convivencia_016.rs:25`), `como_antes` y `hash_simulado` (testing).
- Nuevo: `blobs_de_bytes`, porque `Cambio.contenido` es `String` y `leer_blobs` pasa por `from_utf8_lossy` (riesgos y testing). Hueco 4D: arquitectura la saca solo de `entradas_de_cambios` (`:340`), pero `estado/montaje.rs:359` también escribe blobs con `hash-object -w` desde un temporal. El unificador lo ha buscado: hay que unificar ese sitio o justificar por qué no.

## Desacuerdos entre roles, y como se resuelven
- Si `.git/taskcode/**` entra en el hash del plan — arquitectura: sí, porque si no el plan no ata lo que se copia, y acepta el `plan-distinto` también al reanudar / riesgos: no, se lista igual que `ESTADO_REAL`, porque el hook `Stop` y `taskctl` reescriben los logs y la reanudación se queda en `plan-distinto` sin fin / testing: fallo cerrado con `plan-distinto` y con test, porque tolerarlo rompe «en la misma lectura» — no lo decide el unificador y sube a la persona. El plan se construye sobre la posición de arquitectura y testing, la que recomienda el unificador.
- Hash por fichero — arquitectura: `blob=` para lo versionado y `hash=sha256` para `.git/taskcode/`, cada uno el id que la fuente ya da / testing: toda fila con `hash=` igual al sha256 de los bytes — gana arquitectura, porque un `hash=` sobre lo versionado obligaría a una segunda lectura por `cat-file`, que da `String`. El test de C2 compara `blob=` con `git rev-parse <base>:<ruta>`.
- Qué función construye el commit 3 — testing: hoy es `ge::construir_commit` (`historia.rs:220`) y el enunciado no vale al pie de la letra / riesgos: `construir_commit_de_entradas` solo guarda sus entradas y se perderían `TASK-*/` / arquitectura: `de_entradas` con el aplanado más sus entradas más el legado — gana arquitectura, con el recuento de entradas que pide riesgos y el test de mismo commit que pide testing.
- «Quitar una ruta de la lista» — arquitectura: la mutación es quitar una fila de `FILAS` / testing: el test escribe la lista literal, porque quitar la fila vacía los dos lados y ya lo detecta `es_la_tabla_del_adr` — gana testing para el test y arquitectura para producción. La duplicación en el test es deliberada (testing la nombra como coste).
- `Cambio` de texto para lo versionado — riesgos lo anticipó contra arquitectura, pero arquitectura ya usa `Entrada` con el blob de la base: es un desacuerdo previsto que no existe. Riesgos también lo anticipó con testing sobre `legado/.git/taskcode`, y los tres usan `legado/git-taskcode/`.
- `cadena.lock` como precondición (fila 77) — riesgos: la parte b la añade a `precondiciones_del_arbol` / arquitectura: supone que no es de la 212b / testing: no está en los criterios y, si entra, que traiga su test — gana quedarse fuera de la 212b, porque los criterios no la nombran. El riesgo queda abierto abajo.
- `no-inventariado` para ficheros — arquitectura: lo que no case bajo `.taskcode/` o `.git/taskcode/` va a legado / testing: fuera de los criterios, sin test — entra, porque la regla por defecto es de la 212a, pero con un test propio de presupuesto.

## Riesgos aceptados y que los contiene
- Secretos o datos personales de `.git/taskcode/` publicados con el `push` de `taskcodetwo/tareas`, sin retirada posible sin `--force` (punto sin retorno) — riesgos — lo contiene el plan, que lista ruta y tamaño; el bloqueo por patrón de token está en Decisión.
- La copia deja de ser «byte a byte» por `from_utf8_lossy`, el modo `100644` o enlaces simbólicos de `docs/doctor-deploy/**` — riesgos y testing — lo contienen las `Entrada` con el `sha` y el `modo` de la base, `blobs_de_bytes` y el fixture con CRLF y `0xF1`.
- La rama de estado se queda sin tareas al pasar a `construir_commit_de_entradas` — riesgos — lo contienen el recuento del aplanado más el legado igual al árbol final y el test `diferencias=0`.
- Error de E/S o worktree enlazado que se ve como «0 ficheros» — riesgos — lo contienen `dir_comun`, una línea explícita si la carpeta no existe y la parada ante cualquier error de E/S.
- `legado/` pisa un `tareas/legado/` de la 0.16 — riesgos — se rechaza con `destino-repetido` si el aplanado ya trae `legado/`. Ningún rol pidió test: se añade dentro del presupuesto de C1.
- Copia de un fichero escrito a medias con una `cadena` en marcha — riesgos — no queda contenido en la 212b (ver desacuerdo `cadena.lock`).
- Tests existentes que cambian: `simular_lista_el_plan_sin_tocar_nada` (`:145`), los recuentos `nombran`/`sin-clasificar` y `reanuda_con_head_en_formato_2`, que necesita `.git/taskcode/` en el fixture — testing. Si `CLAVES_VERDE` se mueve, es desviación.
- Suposicion no verificada: que `docs/doctor-deploy/**` y `.taskcode/doctor-deploy.yml` están versionados; si `.gitignore` los excluye, leer solo de `base` no los copia — riesgos — mirar un proyecto con la 0.2x.
- Suposicion no verificada: que `Vista`/`entradas_de_arbol` dan el blob sin otra lectura, que `glob::compilar` admite `{a,b}`, cuáles son los sitios del hash fijado (`historia.rs:807` y los tests) y si los nombres de `.git/taskcode/` caben en `ruta_valida` (arquitectura); que los lectores de la 2.0 ignoran `tareas/legado/` y que el marcador compara el hash al reanudar (riesgos, testing); que `Fixture` no choca con `.git/taskcodetwo/` (testing).
- Suposicion no verificada: que los logs llevan tokens o correos — riesgos no los ha leído — mirar el clon de Carlos antes de la parte d.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: tras un verde, las 9 rutas, escritas literales, tienen en `legado/` el mismo oid que en `<base>`, y `.git/taskcode/` va a `legado/git-taskcode/<rel>` con `diferencias=0` — git real (`repo_aplicable` + `COMUN_016`) — mutación: quitar un patrón del código que copia — testing.
- C1: byte a byte, con un comentario `#` y CRLF en `config.yml` y `0xF1` en `gitflow-*.log` — git real — mutación: pasar por `String` o copiar `plana_016` — testing y riesgos.
- C1: `legado/**` está en el commit `estado` del marcador junto a los `tarea.md`, y no en el aplanado, en `actualizar/formato-2` ni en `develop`; con un `tareas/legado/` previo sale `destino-repetido` — git real — mutación: meter el legado en `rama_formato2` o en el aplanado — testing (la parte de `destino-repetido` la pidió riesgos).
- C2: una acción por fichero, `blob=` igual a `rev-parse <base>:<ruta>` y `hash=` igual al sha256 de los bytes de `.git/taskcode/`, y un fichero sin fila sale con `motivo=no-inventariado` — `--simular` sobre `repo()` — mutación: una acción por carpeta, o hashear el texto decodificado — testing y arquitectura.
- C2: se añade una línea a `gitflow-*.log` entre `--simular` y `--plan <h>` y sale `rechazada motivo=plan-distinto`, con las refs `como_antes` y el bare intacto — git real — mutación: `construir` relee sin comparar — testing. Depende de la primera decisión.
- C2: `CHANGELOG.md` conserva su oid en `actualizar/formato-2`, no existe `legado/CHANGELOG.md` y ninguna acción lo nombra — git real — mutación: filtrarlo en `historia.rs:232` o meterlo en la copia — testing. Es un guardarraíl verde desde el primer día, y se dice así.

## Lo que necesita decision de una persona
- Si `.git/taskcode/**` entra en el hash del plan. Recomendado: sí, con fallo cerrado `plan-distinto`, y si se reanuda tras un cambio de los logs, se vuelve a simular (arquitectura y testing). Alternativa: listarlo fuera del hash, como `ESTADO_REAL` (riesgos). Lo decide la persona porque cambia el contrato de `--plan` y de la reanudación, y el unificador no tiene la medida de cuánto escriben el hook `Stop` y `taskctl`.
- Si la copia se bloquea ante un patrón de token (`https://...@`, `ghp_`, `glpat-`). Recomendado: sí, se para con la ruta y el motivo, sin mostrar el valor, porque el `push` no tiene vuelta atrás (riesgos). Alternativa: solo listar la ruta y el tamaño. Ningún otro rol lo trató y no está en los criterios.
- `.taskcode/config-2.yml` (fila 35). Recomendado: copiarlo también a `legado/.taskcode/config-2.yml`, porque el ADR lo trata como «texto entero» (arquitectura). Alternativa: dejarlo solo `traducido`. Los criterios no lo nombran y el catálogo dice `traducido`: es una ampliación de la adenda, y esa la decide Carlos.
- Qué pasa con un nombre que `ruta_valida` rechaza (`,`, `:`, espacio, punto final, nombres reservados). Recomendado: parar con el motivo y la ruta antes de escribir nada (fallo cerrado). Alternativa: codificar el nombre en el plan (riesgos). Codificarlo crea un formato nuevo que la parte c tendría que deshacer.

## Decidido por la persona

Carlos, 2026-12-17:

1. Duracion: aprobar entera (150 min).
2. `.git/taskcode/**` entra en el hash del plan, con fallo cerrado: si cambio entre `--simular` y la aplicacion (o la reanudacion), `plan-distinto` y se vuelve a simular.
3. Patron de token (`ghp_`, `glpat-`, `https://...@`) en un fichero que va a legado: la migracion se para con la ruta y el motivo, sin mostrar el valor.
4. `.taskcode/config-2.yml` tambien se copia a `legado/` (se amplia la adenda de F1-12); un nombre que `ruta_valida` rechaza para la migracion con la ruta y el motivo antes de escribir nada.

Motivo para no trocear mas: la tarea ya es la parte b de un troceo elegido por Carlos; el camino de bytes, el plan y el commit 3 forman una sola entrega verificable (el commit con `legado/` necesita las acciones del plan y su hash), y Carlos eligio aprobarla entera.
