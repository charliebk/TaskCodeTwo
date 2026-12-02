# Salida de brainstorm — TASK-170, rol arquitectura (ronda 1)

## Enfoque

La parte determinista de la 4D va en un modulo nuevo y puro, `crates/tc2/src/regla4d/`, con tres funciones: candidatos de duplicacion, rutas fuera del alcance y tamano frente a lo esperado. Lee diffs con `hallazgos::Diff` (hallazgos/mod.rs:499) y nombra cada D con el `Regla4d` que ya existe (hallazgos/mod.rs:229). Las puertas se cuelgan de lo que ya hay: `aprobable` (plan/aprobar.rs:206), `review::paso` (revision/mod.rs:228), `Revisar::aplicar` (revision/operacion.rs:123), `Partes` del prompt de CI (hallazgos/prompt.rs:22) y `metricas`. No se crea ninguna orden de ciclo nueva. Ya cubierto, no se repite: 055a (la skill pide la autorrevision, test en auto/mod.rs:421), 055b (fichas, `instrucciones()` y `## Regla 4D` del informe, mod.rs:1142 y :1965) y 055c (finish la exige, ciclo/operacion.rs:278).

## Piezas y limites

- plan/plantillas.rs `plan_final` (:363) y `que_trae` (:289) — se extienden: secciones `## Reutilizacion 4D` y `## Alcance` (rutas o globs). `aprobable` anade el rechazo `plan-sin-reutilizacion-4d` justo despues de `es_esqueleto` (aprobar.rs:235), con una funcion pura hermana de `regla_4d_completa` (hallazgos/mod.rs:2031). Es el criterio 1. Sin `## Alcance` no hay contra que medir la desviacion.
- `regla4d/` — se crea nueva. Lo parecido existe solo fuera del repo: los «Candidatos 4D» de taskctl, en el plugin y solo por nombre (TASK-055c/revision/peticion-revision-1-rust-wasm-reviewer.md:532). El criterio 2 pide ademas cuerpos normalizados. Para que sirva tambien con scripts, workflows y YAML (criterio 7), normaliza por lineas y sin depender del lenguaje. El alcance reutiliza `seleccion::globs` y `normalizar` (seleccion/mod.rs:132 y :147, que pasan a `pub(crate)`) en vez de crear un tercer comparador de globs. El tamano esperado sale de `seleccion::orden::de_tarea` y `complejidad` (revision/mod.rs:472-476), no de otra heuristica.
- git/diff.rs — se extiende: `texto_de_rama` y `numstat_de_rama` al lado de `ficheros_de_rama` (:26). El parser de numstat se saca de `diff_paso` (:61-79) para no tener dos. El corpus de la base se lee con `ls-tree -r` y `cat-file --batch` (Subcomandos que ya existen, puerto.rs:28 y :49), no con un `git grep` por nombre: grep no compara cuerpos y serian N procesos.
- revision/mod.rs `paso` — se extiende. Las rutas del diff se calculan una sola vez y se pasan a `seleccion_de`, que hoy las saca por dentro (:463). Desviacion y diluvio rechazan antes de cualquier push (paso 2, :235). Las cifras se anotan en `roles.revision.avisos` via `AnotacionRevision` (operacion.rs:38), asi que el esquema de `tarea.md` no cambia (F1-9). La linea de autorrevision por ronda la comprueba `Revisar::aplicar` con `Cuerpo::seccion` (tarea/cuerpo.rs:182), igual que `resultado_relleno`.
- hallazgos — se extiende: `Partes.candidatos` y `--candidatos` en `prompt` (orden.rs:765); la suborden `tc2 hallazgos candidatos`, que el workflow lanza sobre `base/` (revision-ia.yml:317 ya entra con `cd base`); `instrucciones()` dice que hacer con los usos fuera del diff; la ficha Disfraz (mod.rs:286) anade comentarios que prometen y stubs; la severidad minima se impone en `validar_uno` (:805; mod.rs:242: «imponerla es TASK-170»); el texto de plugin/skills/auto/SKILL.md:27-31 y su test se amplian.
- metricas/fila.rs — se extiende con el recuento 4D por tarea (candidatos, hallazgos por D desde `## Regla 4D` del `.md` guardado y mutantes desde `## Autorrevision`). Se crea `metricas/auditorias.rs` para la tendencia de `docs/auditoria-4d-*.md` (tabla `## Resumen`, auditoria-4d-2026-11-25.md:8-16).

## Orden de construccion

1. P1, ~60 min. Plantilla, secciones y rechazo en `approve`, mas los textos de i18n. Se comprueba: `approve` de un plan sin `## Reutilizacion 4D` rellena da `motivo=plan-sin-reutilizacion-4d` y no escribe nada; sin la comprobacion, el test en rojo.
2. P2a, ~75 min: `regla4d::duplicacion`, puro, con un diff de prueba con una copia real en `.rs` y otra en `.sh`; salen ambos candidatos con fichero:linea del original. P2b, ~90 min: lectura del diff y del corpus en git/diff.rs, `tc2 hallazgos candidatos`, `Partes.candidatos` con su paso en el workflow, `instrucciones()`, ficha Disfraz y severidad impuesta; el prompt lleva el bloque de candidatos y una duplicacion declarada MENOR se rechaza con su motivo.
3. P3, ~75 min: `regla4d::alcance` y `regla4d::tamano`, el numstat extraido y las dos puertas en `review`. Un diff con una ruta fuera de `## Alcance` sin anotar rechaza con su motivo, un diff por encima del umbral del carril y la complejidad sin justificar rechaza, y con la anotacion pasa.
4. P4, ~60 min: comprobacion en `Revisar::aplicar` de la linea `## Autorrevision` de la ronda (usos buscados y N mutantes en verde con su control en rojo), mas el texto de la skill. `review` sin esa linea rechaza y el test de include_str! sigue en verde.
5. P5, ~75 min: recuento 4D en `metricas` y tendencia de auditorias. `tc2 metricas` da por tarea candidatos, hallazgos por D y mutantes, y la serie por fecha de auditoria. Va despues de TASK-058b (lee los mismos informes) o absorbe su lector, nunca en paralelo.

## Alternativa descartada

- Generar en tc2 peticiones de revision locales en Markdown como las de taskctl: no. tc2 no tiene revisoras locales: `review` publica el PR y la revision corre en CI (revision/mod.rs:1-28). Esa mitad del criterio 6 no es de tc2.
- Guardar las cifras 4D en campos nuevos del frontmatter, o calcular los candidatos con un `git grep` por nombre: no. Lo primero cambia F1-9 cuando `roles.revision.avisos` ya lo transporta; lo segundo cuesta N procesos y no ve cuerpos casi iguales. El detector va con un hash de bloques normalizados.

## Desacuerdos previstos

- riesgos — si los candidatos de duplicacion bloquean — no bloquean nunca: son pistas. Bloquean la desviacion sin anotar y el diluvio sin justificar.
- dominio — severidad minima — rechazar el hallazgo (motivo nuevo en `MOTIVOS`, mod.rs:95) en vez de subirlo en silencio.
- riesgos o testing — candidatos en local y en CI — una sola funcion con dos llamadas.

## Suposiciones no verificadas

- Umbral de diluvio como tabla fija por carril y complejidad: no existe ninguna en tc2; las cifras las decide dominio o la persona (config para sobreescribir).
- Que «anotado en el Resultado» pueda comprobarse en `review`, cuando el `## Resultado` suele rellenarse al cerrar; si no, la puerta de desviacion pasa a `Terminar`, que no ve el diff.
- Que el workflow tenga el arbol de la base completo en `base/`.
- Que la tendencia se lea solo de `auditoria-4d-*.md` fechadas (docs/auditoria-4d.md tiene otra tabla).
- Que P2b quepa en 90 min tocando tambien el YAML del workflow; si no, P2c.

Lo que este rol no cubre: casos limite, plan de pruebas y reglas de negocio.
