# Plan — TASK-068b: F9-6 verificacion, comparacion, barrido y seguimientos

(Redactado por quien orquesta a partir del plan de TASK-068, ya hecho por el rol de arquitectura; parte b del troceo. Sin relanzar el rol: el plan padre ya cubre el enfoque.)

## Enfoque propuesto

Duracion estimada: 55 min

Senales: 1 documento ampliado (`docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md`), 1 test nuevo en `crates/tc2/tests/seguridad.rs`, 2-3 altas de tareas de seguimiento, 4 criterios.

1. **Verificacion por quien encarga** (seccion «Comprobado por quien lo encargo»): reproducir N1 y N2 (ALTOS) con el binario de `develop` en repos temporales bajo `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-068b`, con comando y salida. N3 a N6 (MEDIOS) se contrastan en el codigo (fichero:linea) y, si es barato, ejecutando; los BAJOS solo se anotan. Se corrigen aqui las referencias de linea desplazadas (MEN-2 de TASK-068a) sin tocar el texto del auditor.
2. **Comparacion H1..H27**: una fila por hallazgo de la auditoria del 2026-11-13 con estado (resuelto, sigue o ya no aplica) y evidencia en tc2 (test, ADR o fichero). «Ya no aplica» si el mecanismo no existe en tc2; «resuelto» solo con test o ejecucion.
3. **Barrido (test E)**: un test en `tests/seguridad.rs` que recorre `crates/tc2/src` y falla si `Command::new` aparece fuera de una lista cerrada de modulos (los que el auditor y el barrido confirman: `proceso.rs`, `git/puerto.rs`, `desinstalar/puertos.rs`, `actualizar_cli.rs` y los modulos de tests en linea que se encuentren). Mutacion: un `Command::new` en otro modulo da rojo.
4. **Seguimientos**: una tarea por ALTO verificado (N1 confianza con cierre vacio; N2 host de `plataforma.api`) y una por N3 (`/dev/null` en Windows contradice la correccion de TASK-067a). Los demas MEDIOS y BAJOS se listan en `## Resultado` como candidatos sin tarea.
5. **Resultado**: el no de cada pregunta, el criterio F9-6 «no cumplido» y F9-9 bloqueada por los seguimientos.

## Reutilizacion (Regla 4D)

- `tests/seguridad.rs` y `comun::catalogo` (si el barrido entra como caso del catalogo, SEG-10 superficie `ejecucion`).
- `docs/auditoria/AUDITORIA-EXTERNA-2026-11-13.md` como fuente de H1..H27.
- `taskctl new` para los seguimientos (sin script propio).

## Riesgos aceptados y que los contiene

- Un hallazgo del auditor no se reproduce: se marca «no reproducido» y no cuenta.
- La lista cerrada del test E crece con usos legitimos: cada entrada lleva su motivo en un comentario.

## Plan de pruebas

- Criterio 1: N1 y N2 reproducidos con comando y salida en el documento (ejecucion).
- Criterio 2: `rg -c '^\| H[0-9]+ '` en la seccion de comparacion da 27.
- Criterio 3: 1 test nuevo (barrido); mutacion: `Command::new` anadido en `src/board.rs` o similar da rojo.
- Criterio 4: `## Resultado` con las tres respuestas y los IDs de las tareas de seguimiento.

## Lo que necesita decision de una persona

Decidido por delegacion de Carlos (2026-12-13, «si necesita respuestas escoge la recomendada»): seguimientos para N1, N2 y N3; los demas hallazgos sin tarea; F9-9 bloqueada por los seguimientos (se anota en el Resultado; el plan del proyecto lo decide Carlos).
