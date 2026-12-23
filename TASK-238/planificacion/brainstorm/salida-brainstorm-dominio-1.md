# Brainstorm TASK-238 — rol dominio (ronda 1)

Mirado en develop 820ffeba (solo lectura).

## Vocabulario e invariantes que el enfoque tiene que respetar

1. **El prefijo de una rama de tarea es el tipo de la tarea.** `git::nombre_de_rama` (`crates/tc2/src/git/mod.rs:322`) construye `{tipo}/{id en minúsculas}-{slug}`, y el tipo sale de `tarea::TIPOS = ["feature", "fix", "chore", "hotfix", "release"]` (`crates/tc2/src/tarea/modelo.rs:13`). Cuando aquí se dice «rama de tarea» se habla de `<tipo>/task-NNN[a]-<slug>`, no de «las ramas feature/fix». La fuente de verdad es `TIPOS`, y los regex de los workflows son copias de esa lista. Por eso esta tarea existe: la TASK-233 añadió `chore` a `TIPOS` y las copias no se actualizaron.
2. **«chore» quiere decir tres cosas distintas en el repo:**
   - el tipo de tarea (TASK-233);
   - el prefijo de rama `chore/task-NNN-…`;
   - el prefijo de commit `chore(TASK-NNN)` de los commits de la rama de estado (`docs/adr/F1-16-lotes-desatendidos.md:146`, ADR F1-3:54).

   Esta tarea trata solo del segundo. No hay que tocar nada que filtre asuntos de commit `chore(...)`.
3. **chore no es un carril más ligero que fix.** `Carril::declarado` (`crates/tc2/src/carril.rs:75`) da el mismo carril, `Fix`, a `fix` y a `chore`. Además, la persona puede subir el carril de una tarea: la propia TASK-238 es `chore`/`fix` y va en `riesgo-alto`. El carril de la tarea solo se conoce si la CI lee la tarea.
4. **Una rama de tarea que la CI no reconoce falla abierta, no cerrada.** En `carril.yml:147-156`, si el regex no casa, `id` queda vacío y no se pasa `--tarea`. La condición `[ -z "$id" ] || …` da verde con el carril que sale solo de las rutas, y el cierre por `tarea-no-leida` no salta nunca. Para quien usa tc2, hoy una tarea `chore` subida a riesgo alto sale en CI con un carril menor que el suyo y con el check en verde. Pasa lo mismo en `revision-ia.yml:328` y `:365`: las revisoras se eligen sin el carril ni la complejidad de la tarea. El invariante de negocio (RR-08: las garantías las impone la CI) es que **toda rama de tarea se trata como rama de tarea**.
5. **El ID puede llevar la letra de un troceo.** `id_valido` acepta `TASK-NNNa` (`modelo.rs:166-175`), y en este proyecto hay muchos troceos (185a/b, 066a-d, 196b, 069b). `carril.yml:147` acepta `[0-9]{3,}[a-z]?`, pero los dos regex de `revision-ia.yml` solo aceptan `[0-9]{3,}`. En el código parecen el mismo regex y para el negocio no lo son: `chore/task-238a-…` tendría carril leído y revisoras elegidas sin la tarea.
6. **release se excluye por una regla de negocio, no por comodidad.** Una rama `release/…` no es una rama de tarea: `start` la rechaza con `tipo-release` (`crates/tc2/src/toma/mod.rs:256`) y su nombre no lleva `task-NNN`. La exclusión tiene que decir ese motivo («todos los TIPOS salvo release, porque release no tiene rama de tarea»). Una lista literal de cuatro tipos repetiría el fallo con el sexto tipo.
7. **La base no depende del regex.** `hotfix/` va contra `main` y el resto, chore incluido, contra `develop` (`tarea::base_de`, `modelo.rs:116`). Añadir chore al regex no debe dar a entender que chore puede ir a `main` (RR-06).

## Dónde una solución técnicamente correcta sería incorrecta aquí

- **Cambiar el regex a `^[a-z]+/task-…`** (cualquier prefijo). Funciona, pero `lote/…`, `release/…` o una rama de una persona como `prueba/task-999-x` pasarían a ser ramas de tarea, y por el punto 4 una tarea que no se lee pone el check en rojo. El prefijo tiene que ser exactamente el conjunto `TIPOS` salvo `release`.
- **Añadir solo `chore` a los tres regex sin tocar el `[a-z]?` de revision-ia.** El criterio se cumple al pie de la letra, pero el test nuevo (que define qué es un «regex de rama de tarea») daría por buena una diferencia que el dominio no admite (punto 5). La pregunta 1 trata esto.
- **«Arreglar» también `estimacion/historico.rs:7,117`** (`merge(feature|fix): …`). Ese regex describe el formato histórico de la 0.16, que no tenía chore ni hotfix con ese formato. Añadirle chore estaría bien escrito y mal en el dominio: cambiaría la lectura de datos antiguos sin motivo.
- **Corregir solo el workflow de este repo.** `carril.yml` es reutilizable y cada proyecto consumidor lo llama fijado por SHA (`docs/ci/carril.md:38`). Topoplanet y el resto siguen tratando chore como rama sin tarea hasta que suban el SHA. Para ellos la corrección no existe mientras no se les diga.
- **En `docs/ci/carril.md:19`, cambiar `feature|fix|hotfix` por `feature|fix|chore|hotfix`.** Es correcto, pero repite la lista que ya se desfasó una vez. Quien lee el documento necesita la regla («la rama de una tarea: `<tipo>/task-NNN[a]-…`, cualquier tipo salvo release») y la lista solo como ejemplo.

## Lo que hace falta preguntarle a una persona antes de implementar

1. ¿Se alinea en esta tarea el sufijo de troceo `[a-z]?` en los dos regex de `revision-ia.yml`, para que los tres sitios definan igual una «rama de tarea»? **[Recomendado: sí, en esta tarea. Es el mismo fallo (una rama de tarea no reconocida falla abierta), toca los mismos ficheros y el test nuevo lo cubre. Si no, que el test lo deje escrito como excepción con motivo.]**
2. ¿Se avisa a los proyectos consumidores con SHA fijado (Topoplanet como mínimo) de que deben subir el SHA para que sus tareas chore tengan carril y revisoras? **[Recomendado: una línea en `docs/ci/carril.md` (sección de llamador o migración) y en las notas de la versión, sin tocar sus repos desde esta tarea.]**
3. ¿Hay ahora mismo PR abiertos de ramas `chore/task-…` cuyo `carril` o `revision-ia` ya salió en verde sin leer la tarea? **[Recomendado: comprobarlo con `tc2 board` antes del finish y volver a lanzar sus checks cuando esto entre en develop. No se da por buena una revisión hecha sin la tarea.]**
4. En la documentación, ¿una lista literal de tipos o la regla? **[Recomendado: la regla («cualquier tipo de `TIPOS` salvo release») con la lista actual entre paréntesis.]**
