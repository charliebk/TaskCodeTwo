## Enfoque propuesto
Duracion estimada: 85 min (de la rama abierta al cierre con merge; senales: 1 fichero de produccion (`cierre.rs`), 2 de tests + 1 fixture (`seguridad.rs`, `verificar.rs`, `casos.json`), 2 docs, 1 capa (`confianza`), 3 criterios, mas una ronda de revision por pares)
- (arquitectura) El defecto es una regla implicita del cierre, no un glob en `Config`: cada token de la orden sin forma de ruta se resuelve contra los scripts versionados de la raiz con el mismo nombre sin extension (`chequeo` -> `chequeo.py`), y entra siempre, se declare o no `confianza_incluye`.
- Orden: 1) sacar el tokenizador de `candidatos` a una funcion comun; 2) campo `modulos` en `Indice` y `Indice::por_modulo`; 3) `pendientes.extend(indice.por_modulo(orden))` en `calcular`, solo sobre la orden; 4) SEG-12 y tests; 5) docs y adenda F1-8.
- No cambian `nombra_ejecutable`, `insuficiente`, `Config::confianza_incluye`, el esquema, `huella()` ni `VERSION_ALMACEN` (arquitectura); `sin-ejecutable` y SEG-10 quedan intactos.
- Se descartan "todo el arbol" y "directorios de la orden" (arquitectura y riesgos coinciden: F1-11/`todo_el_arbol` y criterio 2; `tools/**` no cubre `chequeo.py`).

## Reutilizacion (Regla 4D)
- `Indice::de_ls_files` — `crates/tc2/src/confianza/cierre.rs:73-96` — `modulos` se construye en la misma pasada que `raros` (`:83-90`), con el mismo filtro `es_script` (`:161`, lista `SCRIPT` de `:26-28`, que ya incluye `py` y sin extension) y `clave_busqueda` (`:63`).
- Tokenizador `split(|c| !es_de_token(c))` — `cierre.rs:242` (unico uso; `es_de_token` en `:186` y `:88`) — se extrae a una funcion comun que usan `candidatos` y `por_modulo`; no se copia.
- `Indice::por_nombre` — `cierre.rs:101`, usado en `:136`, `:316`, `:350`, `:360` — no se toca; `por_modulo` es hermano suyo y solo se llama en `calcular` junto a `:316`, no en `:350`/`:360` (texto de scripts) ni en `nombra_ejecutable` (`:136`).
- Nuevo: `Indice::por_modulo` — `por_nombre` busca subcadenas de nombres "raros" y `candidatos` solo tokens con `.` o `/`; ninguno resuelve un nombre desnudo a `chequeo.py`.

## Desacuerdos entre roles, y como se resuelven
- Alcance del nombre desnudo — arquitectura: solo ficheros de la raiz, nunca carpetas ni paquetes (`test`, `src`, `build` meterian codigo bajo prueba y romperian el criterio 2); residuo documentado `python -m pkg.sub` y `chequeo/__main__.py` / riesgos: un defecto que alcance "la raiz" es amplio y, sin mas, empuja a `cambiado` en cada commit (modo 1) — gana arquitectura — su regla no mete la raiz entera, solo el script cuyo nombre aparece como token, asi que `cambiado` solo salta cuando cambia lo que se ejecuta; ampliar a carpetas si activaria el modo 1 que riesgos describe.
- Reconfiar por reflejo — riesgos: no aceptar un defecto amplio sin, en la misma tarea, restringir `tc2 confiar` a la persona o hacer visible `cambiado` en el hook (hoy sale con codigo 0, `verificacion-reutilizable.md:522`; `confianza::orden` no pide `TC2_TOKEN_PERSONA`, `mod.rs:338-364`, leido) / arquitectura: no toca `confiar` ni el hook — gana arquitectura para el alcance de esta tarea — la condicion de riesgos ("defecto amplio") no se cumple con la regla elegida; pero el agujero que riesgos senala existe hoy, es previo a esta tarea y no lo cierra este plan: va a decision humana (abajo), no se da por resuelto.
- Criterio 2 por codigo o por ADR — riesgos: con defecto amplio, resolverlo por la via "el ADR documenta por que no" / arquitectura: se cumple en codigo, un PR que solo toca `src/**` no casa con ningun token — gana arquitectura — consecuencia directa de elegir el alcance estrecho; la adenda F1-8 recoge las alternativas descartadas igualmente.
- Suma o sustituye a `confianza_incluye` — riesgos (modo 2): el ADR debe decirlo, si solo aplica con lista vacia la clase de IMP-2 sigue abierta en este repo (`.taskcode/config.yml:15`) / arquitectura: suma siempre — no es desacuerdo, arquitectura responde a lo que riesgos exige; se escribe en la adenda.

## Riesgos aceptados y que los contiene
- Las confianzas existentes cuyo cierre crezca pasan a `cambiado` (falla cerrado) — riesgos y arquitectura — aviso en la nota de version; reconfiar una vez.
- Worktrees que se invalidan entre si (una entrada por directorio comun de Git, `mod.rs:147`, `:313-322`) — riesgos (modo 5) — contenido por el alcance estrecho: solo ocurre si `chequeo.py` difiere entre worktrees.
- Reconfiar por reflejo sin identidad de persona — riesgos (modo 1) — NO contenido por este plan; ver decision humana.
- Residuo: `python -m pkg.sub`, `chequeo/__main__.py`, `cargo xtask` siguen sin cubrirse — arquitectura — documentado como limite en la adenda y en `verificacion-reutilizable.md`.
- Desaparicion de `sin-ejecutable` y sus consumidores (`seguridad.rs:225`, `verificar.rs:887`, `casos.json:303`, `CIERRE_VACIO`) — riesgos (modo 6) — contenido porque `nombra_ejecutable` no cambia (arquitectura); SEG-10 sigue en verde como guarda.
- Suposicion no verificada: la orden corre con la raiz como carpeta actual — arquitectura — mirar `current_dir` en `crates/tc2/src/verificacion/ejecutar.rs`.
- Suposicion no verificada: donde esta `chequeo.py` en el caso SEG del criterio — riesgos — mirar `tareas/TASK-190/revision/informe-revision-2-rust-wasm-reviewer.md:28-40`; la ruta real del fixture es `crates/tc2/tests/fixtures/inyeccion/casos.json` (arquitectura; la del enunciado no existe).
- Suposicion no verificada: los pilotos declaran `confianza_incluye` — riesgos (solo leida la de este repo) — no cambia el plan porque el defecto suma.
- Verificado por riesgos: la CI no usa `confiar` ni `verificar` (`.github`); el criterio 2 solo afecta al hook y a `tc2 verificar` local (arquitectura lo daba por supuesto).
- Sin cubrir: palabras de la orden que casen por azar con un script de la raiz (p. ej. `cargo test` con un `test.sh` en la raiz) — ningun rol lo midio — el implementador lo comprueba en este repo y en el piloto; si casa, lo anota en el `## Resultado`.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio):
- C1: SEG-12 `python -m chequeo tools/otro.bat` con `chequeo.py` cambiado da `confianza=cambiado` y el centinela no se ejecuta — `casos.json` + `seguridad.rs` — quitar `pendientes.extend(indice.por_modulo(orden))` lo pone rojo — enunciado/arquitectura.
- C1: el mismo caso con `confianza_incluye: ['tools/**']` declarado sigue dando `cambiado` — test unitario de `calcular` en `cierre.rs` — aplicar `por_modulo` solo con la lista vacia lo pone rojo — riesgos (modo 2).
- C1: `sh chequeo` / `.\chequeo` siguen dando `sin-ejecutable` (SEG-10 existente, sin tocar) — `seguridad.rs:225` — contar `por_modulo` en `nombra_ejecutable` lo pone rojo — riesgos (modo 6).
- C2: tras confiar, cambiar un fichero bajo `src/` que no nombra la orden deja `confiado` y la verificacion corre — `verificar.rs` — meter directorios de la orden o carpetas por nombre en el cierre lo pone rojo — arquitectura.
- C2: un token `src`/`test` con carpeta homonima en la raiz no mete la carpeta en el cierre — unitario de `por_modulo` — ampliar a carpetas lo pone rojo — arquitectura.
- C3: sin test automatico; la revision comprueba que `verificacion-reutilizable.md:589-595` ya no lista el ejemplo como limite aceptado y que la adenda TASK-190 de F1-8 describe el defecto, la suma y el residuo.

## Lo que necesita decision de una persona
- Aprobar el plan con `tc2 approve`; nada se implementa antes — checkpoint obligatorio, este rol no aprueba.
- Cerrar el reconfiar por reflejo (restringir `tc2 confiar` a la persona o hacer visible `cambiado` en el hook) — recomendacion: tarea aparte, no en esta; riesgos lo pide solo para un defecto amplio y aqui no lo es, pero el agujero es real y previo — decide una persona porque cambia el contrato de `confiar` y quien puede lanzarlo.
- Aceptar el residuo (`python -m pkg.sub`, `__main__.py`, `cargo xtask`) como limite documentado — recomendacion: aceptarlo; ampliar a carpetas rompe el criterio 2 (arquitectura) — cambia la semantica de F1-8 decision 5, que es del ADR.
- Discrepancia de complejidad (declarada media, heuristica trivial) y troceo — recomendacion: no trocear (ver abajo); la peticion ya lanzo 2 roles por el mayor de los dos niveles.

## Troceo
Recomendacion: no trocear; la doc describe el comportamiento del codigo y separarla deja una rama con la doc mintiendo. Si se trocea:
### Parte a: regla por modulo en el cierre (criterios 1 y 2)
- Tokenizador comun, `Indice::modulos` y `por_modulo`, `calcular`, comentarios de `cierre.rs:1-16` y `:128-134`, SEG-12 y los 5 tests de arriba. ~60 min.
### Parte b: documentacion y adenda F1-8 (criterio 3)
- `docs/ci/verificacion-reutilizable.md` (568-595) y `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` (452-457, 961-966): defecto, suma con `confianza_incluye`, alternativas descartadas y residuo. ~25 min.

## Decisiones tomadas (modo automatico, con lo recomendado)

- No se trocea: una rama con el codigo cambiado y la documentacion sin cambiar describiria un comportamiento que ya no es el real; 85 min en una sola tarea.
- El reflejo de volver a confiar (confiar sin la persona) queda fuera y va a una tarea aparte.
- El resto de decisiones abiertas, con la recomendacion del plan.
