## Riesgos, de mayor a menor dano
- Contrato de salida roto en silencio (fricciones 5, 8): mover el ok de stderr a stdout, o hacer que finish imprima en "la terminal de la persona", cambia lo que parsean scripts y skills; un consumidor que lea stderr, o stdout esperando solo datos, deja de ver el ok o recibe lineas extra y falla lejos del cambio; mitigacion: grep de todos los consumidores (por nombre de orden y por patron `ok `/codigo de salida) antes de tocar, y fijar en un test el reparto stdout/stderr/codigo de cada orden afectada.
- "Terminada" confundida con exito (9): `tc2 auto` sobre tarea terminada responde terminada con codigo 0; un script de cadena reintenta o encadena creyendo que acaba de hacer algo, o se enmascara un fallo real (estado corrupto, motivo vacio); mitigacion: decidir terminada solo por estado persistido explicito, nunca por ausencia de motivo, y conservar codigo distinto del de trabajo hecho si alguien lo usa.
- Orden nueva para devolver al plan una tarea en curso (2): muerte o conflicto a mitad (rama creada, estado cambiado, hallazgos y rondas escritos) deja la tarea en estado mixto; mitigacion: escribir el estado en un unico paso al final, idempotente, rechazar con cambios sin commit o PR abierto, y no tocar la rama ni los artefactos.
- Rondas locales (15): dos revisiones casi a la vez o `abiertos.json` ausente, corrupto o de otra tarea dan ronda duplicada o saltada, o abiertos equivocados; mitigacion: derivar la ronda del maximo existente y no de un contador, validar que los abiertos son de la tarea y de la ronda previa, y fallar claro si no.
- Datos viejos (13, 15, 16): tareas cerradas o en curso con rondas=1 repetidas, `tokens` vacio y autorrevisiones antiguas; mitigacion: campos nuevos opcionales con valor por defecto, sin reescribir historicos.
- Autorrevision mas permisiva (13): parentesis anidados, saltos de linea o el separador dentro del detalle hacen que una linea 4D mal parseada se acepte (disfraz); mitigacion: gramatica explicita, detalle como texto opaco, y error con el formato esperado y un ejemplo.
- Tokens por fase (16) y avisos falsos (7): tokens malformados, negativos o de fases inexistentes no deben hacer fallar un finish; registro de mejor esfuerzo con aviso visible, nunca bloqueante. Quitar el falso positivo de `desviacion:.gitignore` no debe apagar la deteccion real de desviacion.

## Puntos sin retorno
- Fusion a develop ya publicada: la correccion posterior es otro commit.
- Reescribir datos historicos para "arreglar" rondas o tokens: se pierde el original; se descarta.
- Devolver al plan (2) si borra o regenera artefactos de planificacion: no debe hacerlo.

## Descartado a proposito
- Friccion 10: MENOR documental de TASK-040b.
- Fricciones 11 y 12: resueltas por TASK-224; solo comprobar que no hay regresion.
- Fricciones de doctor: van a TASK-210.

## Desacuerdos previstos
- Con arquitectura — un canal nuevo (consola/tty) para el ok de finish es el cambio de contrato mas peligroso; preferible stdout normal y stderr solo para errores.
- Con arquitectura — mejor partes separadas para lo no cubierto por los criterios (1, 3, 14, 6): cada contrato tocado multiplica el riesgo.

## Suposiciones no verificadas
- Que hay scripts o skills que leen el stderr o el ok de finish/desinstalar — buscar en `plugin/`, `scripts/` y `crates/tc2/tests`.
- Que la ronda se calcula en `crates/tc2/src/hallazgos/ronda.rs` con un contador fijo en modo local.
- Que `tc2 auto` con tarea terminada devuelve hoy codigo distinto de 0 y alguien lo consume (`crates/tc2/src/auto/mod.rs`).
- Que el comportamiento stderr/stdout es igual en Windows PowerShell 5.1 y pwsh 7.
- Que `tokens` por fase tiene campo reservado en el resumen F8-7 y en el esquema de la tarea.
