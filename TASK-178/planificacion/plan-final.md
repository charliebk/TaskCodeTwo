# Plan — TASK-178: candidatos 4D en el prompt del revisor IA de CI

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 50 min (de la rama abierta al cierre con merge; senales: 4 ficheros de codigo previstos (`git/diff.rs`, `hallazgos/orden.rs`, `hallazgos/prompt.rs`, `revision-ia.yml`) mas el lint de `xtask/src/workflows.rs`, 2 capas (CLI y workflow), 2 criterios)

1. **`tc2 hallazgos candidatos --base <ref> [--head <sha>]`.** Con `--head`, el merge-base, el diff `-U0` y los renombrados se calculan contra ese commit y no contra el worktree. `texto_de_rama` y `renombres` reciben un `hasta: Option<&str>`. El workflow nunca hace checkout del head del PR (es un principio de `revision-ia.yml`): basta con el `git fetch` de su SHA que ya hace. Sin `--head`, todo sigue igual.
2. **`tc2 hallazgos prompt --candidatos <md>`.** `Partes.candidatos: Option<&str>`. Con texto no vacio, `componer` añade `## Candidatos 4D de la rama` despues del informe F5-4 y antes del diff, dentro de un `dato::bloque`: son rutas y lineas del PR, asi que son dato no fiable. Sin la opcion, o con un fichero vacio, el prompt no lleva la seccion. La linea de salida añade `candidatos=si|no`.
3. **`revision-ia.yml`, paso que compone los prompts.** Una sola vez:
   `(cd base && tc2 hallazgos candidatos --base "origin/$BASE" --head "$HEAD_SHA") > "$salida/candidatos.md" 2>/dev/null || :`.
   Si la primera linea es `## Candidatos 4D`, se pasa `--candidatos` a cada prompt. Sin candidatos, la orden saca la linea `hallazgos ok total=0`; con un fallo de git, `candidatos=0 aviso=`. En los dos casos, o si la orden falla, no se pasa nada y el prompt se genera igual (criterio 2).
4. **Lint de `xtask/src/workflows.rs`:** el job `preparar` llama a `tc2 hallazgos candidatos` con `--head` y pasa `--candidatos` a `tc2 hallazgos prompt`.

## Reutilizacion (Regla 4D)

- Se reutiliza `candidatos_en`/`leer_candidatos` (TASK-170c) tal cual; solo se le pasa el `hasta`.
- Se reutilizan `texto_de_rama` y `renombres` de `git/diff.rs`, con el parametro nuevo en lugar de copias.
- Se reutiliza `dato::bloque` para la cerca, como el resto de datos del prompt.
- Se reutilizan `opciones` y `o.ruta` de la suborden `prompt`, el helper `prompt` de `tests/inyeccion.rs` (se le añade la opcion) y `runs_del_job` de xtask.
- No se crea ningun helper nuevo.

## Riesgos aceptados y que los contiene

- La seccion la hace tc2 con codigo del PR. Si un candidato llevara texto hostil, la cerca de `dato::bloque` lo contiene; lo comprueba un test con contenido hostil.
- Si los candidatos fallan en CI, la revision no cae: `|| :` y la comprobacion de la primera linea.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1 (el prompt incluye la seccion):
  - test de unidad de `componer` con candidatos hostiles: la seccion va cercada, antes del diff, y «Lo que devuelves» sigue unico y al final;
  - test de `candidatos_en` con `--head` en un repo cuyo worktree difiere del commit: salen los candidatos del commit;
  - comprobacion de xtask sobre el workflow.
- Criterio 2 (sin candidatos o con fallo de git el prompt se genera igual):
  - en el test de unidad, `candidatos: None` y `Some("")` no ponen la seccion;
  - test de integracion de `tc2 hallazgos prompt` sin `--candidatos`: `candidatos=no`.
- Ninguno es pesado.

## Lo que necesita decision de una persona

Nada: no hay decisiones abiertas y el plan cabe en una hora.
