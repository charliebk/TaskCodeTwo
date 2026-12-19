---
formato: 2
id: "TASK-170c"
titulo: "candidatos de duplicacion deterministas en local (parte c de TASK-170)"
tipo: "feature"
sprint: 7
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 890722
tokens_implementacion: 11784004
tokens_revision: 9851656
creado: "2026-12-02"
actualizado: "2026-12-02"
dependencias: ["TASK-170b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-170 (F7-5 Regla 4D preventiva en todo el ciclo del plugin), partes TASK-170a, TASK-170b, TASK-170c en la rama feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl.

Entrega: `regla4d::duplicacion`, puro e independiente del lenguaje, sobre el diff mas el corpus leido con `ls-tree` y `cat-file --batch`; filtro de triviales, excluye `tareas/`, tope con «y N mas»; `tc2 hallazgos candidatos` los saca como Candidatos 4D.

## Criterios de aceptacion
- [x] un diff con una copia real en `.rs` y otra en `.sh` da los dos candidatos con fichero:linea del original
- [x] un `match` de literales y `uses: actions/checkout@` no salen como candidatos
- [x] los candidatos nunca hacen fallar ninguna orden
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

Implementado:
- `regla4d::duplicacion`: candidatos de duplicación deterministas e independientes del lenguaje. Bloques de 6 líneas normalizadas con al menos 4 formas, filtro de triviales, exclusión de `tareas/` y de la misma ruta, tope de 20 con «y N más» y hasta 3 originales por candidato.
- `tc2 hallazgos candidatos --base <ref>`: diff desde el `merge-base` (`-U0`, sin renombrados, prefijos fijos `a/` y `b/`) contra el árbol de ese `merge-base`. El árbol se lee con `ls-tree -l`, sin pasar del tope de 512 KiB, y con un `cat-file --batch`. Sin `--json` saca la sección `## Candidatos 4D`; con `--json`, `total`, `mostrados` y `candidatos`. Un fallo de git da `hallazgos ok candidatos=0 aviso=<motivo>` con código 0.
- Se descarta el par que git da como renombrado (`git::renombres`, `diff --name-status -M`), para que un fichero movido no salga como copia de su ruta vieja.
- Sonda real sobre el repo: 0, 7 y 7 candidatos con las bases develop~10, ~40 y ~120. El ruido viene del código movido entre ficheros.

Revisión (rust-wasm-reviewer, rondas 1 y 2 más la ronda extra 3, decidida por Carlos):
- Ronda 1: IMP-1 (el tope de blob se aplicaba después de leer el blob entero; con 400 MB, 1459 MB de pico) corregido con `listar_arbol_hasta`. IMP-2 (sin prefijos fijos, con `diff.mnemonicPrefix` la ruta salía `w/...`) corregido. MEN-1 (fichero movido como copia de sí mismo) corregido en la ronda 2. Aceptados: MEN-2 (una cabecera de licencia de 6 líneas de comentario sale como duplicación), MEN-3 (cuatro límites sin test que los mate: misma ruta, hueco de numeración, tope de blob y tope de `--json`) y MEN-4 (`es_ref` rechaza `~` y `^`: `--base develop~10` da `uso` con código 2, el error de argumentos que acepta el plan).
- Ronda 2: IMP-3 (quitar del corpus los ficheros borrados perdía la copia real de un fichero movido) corregido conservando la ruta vieja y descartando solo el par renombrado.
- Ronda 3: IMP-3 sigue abierto en un caso límite, que se acepta: con una copia exacta que ordena antes que el fichero movido, git empareja el renombrado con la copia; se descarta la copia y el movido sale como copia de su ruta vieja. También se acepta IMP-4: un fichero movido y reescrito en más de la mitad (sin detección de renombrado) vuelve a salir como copia de su ruta vieja. Motivo: los candidatos son pistas que nunca hacen fallar nada, el plan ya aceptaba el ruido del código movido, y el arreglo de fondo (comparar por contenido en vez de fiarse de `-M`) va a la tarea de seguimiento «descartar el código movido en los candidatos». Decisión de Carlos, 2026-12-02.

Verificación: tests afectados (75) y clippy en verde en cada ronda; la suite completa la pasa finish. Sin «Acceso denegado» del antivirus en esta parte.

## Autorrevision

- rust-wasm-reviewer — 0371fb4b
- 4D — 0371fb4b: helper buscado (hallazgos::Diff::leer con accesor nuevo, git::estado::listar_arbol y leer_blobs sin lector nuevo, git::exigir, Subcomandos existentes, opciones/es_ref/carpeta_actual/uso, Informe::con_lista, git::prueba); usos buscados (sonda real sobre el repo: 0, 7 y 7 candidatos con bases develop~10/~40/~120; ruido solo de codigo movido); criterios citados (C1 a C4 de la parte c); 9 tests mutados, los 9 en rojo
- Divergencias: indice HashMap<String, Vec<usize>>; fuera() tambien en la orden; formas sin vaciar comillas simples (lifetimes); originales del primer bloque del grupo; clave candidatos=0 con aviso; tests de la orden unitarios. Verificacion: tests afectados y clippy (recorte); la suite completa la pasa finish.
- rust-wasm-reviewer — c43f745d
- 4D ronda 2 — c43f745d: helper buscado (git::estado::listar_arbol extendido en listar_arbol_hasta con ls-tree -l; Diff::leer reutilizado con ruta_de para los dos lados en vez de un lector nuevo); usos buscados (listar_arbol solo en estado/lectura.rs, que sigue igual; texto_de_rama solo en la orden); criterios citados (IMP-1, IMP-2 y MEN-1 de la ronda 1, C1 y C4); 5 mutantes de los 3 tests nuevos, los 5 en rojo
- rust-wasm-reviewer — 4c7406ce
- 4D ronda 2 — 4c7406ce: usos buscados (Diff::borra quitado sin otros usos, ruta_nueva restaurada; git diff --name-status sin lector previo, renombres nuevo junto a texto_de_rama; leer_candidatos unico consumidor); criterios citados (IMP-3 de la ronda 2, MEN-1 de la ronda 1); 1 test ampliado, 3 mutantes en rojo (filtro de renombres anulado, parser de R anulado, ruta vieja fuera del corpus)

## Rondas extra

- Ronda 3: Carlos (2026-12-02), para verificar la correccion de IMP-3 (abierto por la correccion de MEN-1) antes de cerrar.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T22:16:21Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T22:22:10Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T22:22:12Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T22:38:02Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T22:53:56Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T23:06:59Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T23:46:02Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T22:22:09Z | diseno | agente:aa16c5dd380b13e5c | 36 | 67646 | 803895 | 19145 | 27 | 890722 | - | - |
| 2026-12-02T22:38:02Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 10 | 15240 | 4392827 | 3664 | 0 | 4411741 | - | - |
| 2026-12-02T22:38:02Z | implementacion | agente:abdc3446553af11d0 | 94 | 195042 | 7129542 | 47585 | 10 | 7372263 | - | - |
| 2026-12-02T22:47:47Z | revision | agente:a25cf247384bf7ab5 | 78 | 164091 | 5157641 | 27004 | 5 | 5348814 | 1 | rust-wasm-reviewer |
| 2026-12-02T23:00:45Z | revision | agente:a5692ff733da50891 | 32 | 137587 | 1742664 | 28742 | 2 | 1909025 | 2 | rust-wasm-reviewer |
| 2026-12-02T23:11:45Z | revision | agente:ac7cee5ce88afb0ed | 44 | 148612 | 2414840 | 30321 | 2 | 2593817 | 3 | rust-wasm-reviewer |

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 84 min
- Paso de la hora: 84 min reales frente a 75 estimados
- Cierre (finish): 2026 s, de 2026-12-02T23:12:16Z a 2026-12-02T23:46:02Z
