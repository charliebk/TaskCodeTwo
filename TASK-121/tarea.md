---
formato: 2
id: "TASK-121"
titulo: "Seguimiento de F3-3: menores aceptados de tc2 next"
tipo: "fix"
sprint: 0
etiquetas: ["grafo", "tests"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-121-seguimiento-de-f3-3-menores-aceptados-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 634239
tokens_implementacion: 6742118
tokens_revision: null
creado: "2026-11-17"
actualizado: "2026-11-30"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar los MENORES aceptados en TASK-030.

## Criterios de aceptacion
- [x] Hitos::del_roadmap tolera un fin de zona suelto y lee mas de una zona manual o avisa (test en grafo.rs) — `grafo::tests::del_roadmap_tolera_fin_suelto_y_suma_zonas`
- [x] Una tarea cuyo blob no se puede leer sale en ilegibles= (test en estado/tareas.rs) — `estado::tareas::tests::blob_ilegible_es_error` y `blob_ilegible_sale_en_ilegibles_de_la_situacion`
- [x] Una carpeta ilegible en minusculas casa con la dependencia en mayusculas (test) — `situacion::tests::ilegible_en_minusculas_casa_con_su_dependiente`
- [x] Una tarea en curso dentro de un ciclo sale en en-marcha= y ciclos= (test) — `grafo::tests::en_curso_en_ciclo_sale_en_marcha` y `siguiente::tests::en_curso_en_ciclo_sale_en_marcha_y_en_ciclos`
- [x] Hay test que fija la diferencia con el oraculo para una dependencia descartada por etiqueta y terminada (grafo.rs) — `grafo::tests::descartada_por_etiqueta_y_terminada_bloquea`

## Resultado

Un commit de codigo, `dc791ac`; D1 = A, D2 = A, D3 = A, D4 = A, sin trocear.

- **C1 (D1 = A).** `roadmap::zona::interior_tolerante`: la marca de fin pone
  `dentro = false` en vez de `break`; un fin suelto no corta y una segunda
  zona se suma (hito repetido: su primera posicion, como `Hitos::de_titulos`).
  El aviso `roadmap-roto=fin-suelto|repetida` sigue saliendo de
  `zona::extraer`. `zona::tests::interior_tolerante_como_antes` sigue verde.
- **C2 (D2 = A).** Funcion pura `estado::leidas(rutas, textos)` en
  `estado/tareas.rs` (reexportada en `estado`): un `None` pasa a
  `Err(ErrorTarea::general("no se pudo leer el fichero"))`. La usan
  `estado::tareas` (antes `filter_map`) y `situacion::calcular` (antes
  `continue`), que la cuenta en `ilegibles=` y bloquea a sus dependientes.
  Doble de test `BlobPerdido` en `mod tests` de `estado/tareas.rs`.
- **C3 (D4 = A).** `situacion::calcular` saca el ID del ilegible con
  `crate::tarea::id_de_carpeta` (`task-013/` es `TASK-013`).
- **C4 (D3 = A).** `grafo::en_marcha` recorre `o.orden` y luego
  `o.atascadas` (`chain`); llega igual a `next`, `board` y la linea «En
  marcha» del ROADMAP.
- **C5.** Test que fija lo que ya habia: formato 1 con `estado: terminada` y
  etiqueta `descartada` es `Fase::Descartada`, sale del orden, bloquea y
  avisa `depende-de-descartada`.
- **Llamadores de `estado::tareas`** (riesgo del plan; ahora reciben un `Err`
  por tarea donde antes desaparecia): todos lo toleran, revisado en el
  codigo. `doctor/estado.rs:78` e `historico` saltan los `Err`;
  `doctor/recursos.rs:147` solo usa `Ok(Formato2)`; `estimacion/mod.rs:147`
  salta lo que no es `Ok(Formato2)` y `:250` solo pasa al historico;
  `importar/mod.rs:148` rechaza con `tarea-ilegible` (falla cerrado, como
  quiere TASK-120 D3); `progreso/mod.rs:252` solo historico; `toma/mod.rs:241`
  y `toma/operacion.rs:216` filtran `ok()`; `alta.rs:427` (`de_formato2`
  filtra) y `plan/aprobar.rs:380` (lo marca `ilegible` y no aprueba el hito:
  falla cerrado). El `Result` externo (`Fallo`) no cambia. `doctor estado
  tareas` cuenta via `situacion::calcular`, asi que ahora tambien avisa del
  blob perdido.
- **Verificacion.** `cargo fmt --all --check` ok; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` ok; `cargo test --workspace --locked
  --no-fail-fast`: 706 pasan, 0 fallan, 2 ignorados, 28 suites.
- **No verificado.** El `zip` que trunca si `leer_varios` devuelve menos
  elementos sigue fuera de alcance (plan). Con un blob perdido real en git
  (`Vista`) no se ha probado; solo con el doble.

## Autorrevision

- 4D — dc791ac: helper buscado, usos buscados, criterios citados, 7 tests mutados
- **Detalle 4D:** helper buscado (`tarea::id_de_carpeta`, `ErrorTarea::general`,
  `zona::extraer`/`Rota`, `estado::prueba::EnMemoria` y `estado`), usos
  buscados (los 10 llamadores de `estado::tareas`, `interior_tolerante` solo
  en `Hitos::del_roadmap`, `grafo::en_marcha` en `situacion`), criterios
  citados (C1-C5, D1-D4), 7 tests mutados.
- **Mutantes** (aplicar, test concreto, restaurar reescribiendo el fichero y
  `git diff` identico al de antes; 5, todos ROJO): C1 volver al `break`; C2
  `leidas` con `filter_map` (rojos los dos tests de C2); C3 `split('/')` sin
  `id_de_carpeta`; C4 `en_marcha` solo sobre `o.orden` (rojos los dos de C4);
  C5 en `Nodo::de` formato 1 mirar `terminada` antes que la etiqueta.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:37Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T23:58:44Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T23:58:50Z | start | automatico | persona | 0.20.0 |
| 2026-11-30T00:53:40Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T01:22:26Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:30:59Z | diseno | agente:a861e924ad0025191 | 30 | 69568 | 550605 | 14036 | 24 | 634239 | - | - |
| 2026-11-30T00:53:40Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 12 | 5761 | 590757 | 1785 | 0 | 598315 | - | - |
| 2026-11-30T00:53:40Z | implementacion | agente:ac0b26be10f53e678 | 112 | 412398 | 5705721 | 25572 | 10 | 6143803 | - | - |

## Duracion

- Estimada: — (no se entiende: 70 min (de la rama abierta al merge; senales: 4 cambios de 1 a 5 lineas en 3 ficheros, 6-7 tests unitarios, sin E2E ni ficheros nuevos). Trocear: no.)
- Real (de la rama abierta al cierre con merge, sin pausas): 84 min
- Cierre (finish): 1400 s, de 2026-11-30T00:59:06Z a 2026-11-30T01:22:26Z
