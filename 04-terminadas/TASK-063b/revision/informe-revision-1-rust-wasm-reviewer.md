# Informe de revision — TASK-063b (ronda 1)

- Commit revisado: 35e815ad
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

Nota: la peticion nombra 9588526, que tenia en rojo la guarda de literales de i18n. El revisor reviso 35e815ad, que lo corrige, y leyo aparte ese delta. No se lanzo ningun revisor sobre el commit en rojo.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar/adopcion.rs:258 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/migrar/adopcion.rs:305 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/migrar.rs:420 | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/src/migrar/adopcion.rs:187 | implementacion |
| MEN-5 | MENOR | aceptado | crates/tc2/src/migrar.rs:335 | implementacion |

**MEN-1: la normalizacion CRLF no tiene test.** El mutante sin `replace("\r\n", "\n")` sobrevive.

**MEN-2: dos practicas solapadas o duplicadas suman dos veces** (por ejemplo, 20 lineas en lugar de 10). Es lo mismo que hace el PoC.

**MEN-3: `--inventario --simular` toma `--simular` como ruta.** El error que da es claro y no hay daño.

**MEN-4: un inventario vacio se acepta como lista vacia, sin aviso.**

**MEN-5: `adopcion()` lee en memoria todos los ficheros de HEAD fuera de `tareas/`.** Con un binario de 300 MB, el plan pasa de 1,9 s a 3,1 s, y el binario se salta.

Reproduccion del revisor:
- Clon propio en 35e815ad: build, fmt y clippy limpios. Lib: 711 pasados, con la guarda de i18n en verde. `actualizar_proyecto`: 7 de 7.
- Copia propia de OpenDockTrading (8141a08): todas las cifras del ADR coinciden.
  - Totales: tareas 96, descartadas 2, claves retiradas 192, retiran 0 y quedan 1064, retiran con la 2.0 91 y quedan 973, huecos bloqueantes 76, nombran 18 y 15 sin clasificar.
  - Uso: `rama` 3, y 8 campos sin uso.
  - El hash es el mismo en dos ejecuciones y el clon queda limpio.
- Casos limite (vacio, rangos, alcance, campos extra, latin-1): ninguno entra en panico.
- Mutantes: 6. Sobrevive el de CRLF (MEN-1).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple, salvo MEN-1.

## Lecturas fuera del contexto permitido

- `task-workflow/revision.md`, `poc-f1-12.py`, `estado/lectura.rs` y `git/estado.rs` (que hace `leer_varios` con lo que no es UTF-8).

## Estado de los hallazgos

Corregidos en ba37d586:
- MEN-1: `hecho_a_mano_casos` añade un `.bat` con CRLF y lineas en blanco al final, con `-text` en `.gitattributes`; da `de=4`. El mutante muere.
- MEN-4: un inventario vacio da `error motivo=inventario` con `INVENTARIO_VACIO`. Test en `inventario_invalido`; el mutante muere.

Aceptados:
- MEN-2: es paridad con el PoC y no cambia las cifras del ADR. Rechazar solapes es de F9-2, cuando aplique.
- MEN-3: el error dice que fichero no se lee; no hay daño.
- MEN-5: medido (+1,2 s con 300 MB, y 6,9 s en ToolsaWeb). Filtrar por tamaño queda para cuando un piloto lo necesite.
