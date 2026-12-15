---
name: csharp-autocad-ifc-reviewer
description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares de C# sobre la API de AutoCAD (ObjectARX, AcDbMgd, Civil 3D, BricsCAD) o modelos IFC (IfcOpenShell, xBIM). Se usa si el diff toca .cs, .csproj, .sln, .ifc, .ifcxml o .ifcjson. Es una skill de revision, no de implementacion.
---

# Revisor de C# sobre AutoCAD e IFC

Revisa el trabajo de **otro** agente sobre codigo C# que habla con la API de
AutoCAD, con un modelo IFC, o con los dos. El objetivo no es opinar sobre el
diff: es **encontrar el caso que lo rompe y demostrarlo**.

Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
las rondas, el veredicto y lo que un revisor no hace) llega en
las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
C# sobre AutoCAD e IFC.

## Cuando aplica

Cuando el diff de la tarea toca ficheros que casan con estos patrones. Se
declaran aqui para que el comando que enruta la revision los lea tal cual:

```yaml
rol: revisor
patrones_archivo: ["**/*.cs", "**/*.csproj", "**/*.sln", "**/*.ifc", "**/*.ifcxml", "**/*.ifcjson"]
```

Matiz que evita revisiones vacias: `**/*.cs` es el patron decisivo. Un diff
que **solo** toca `.csproj` o `.sln` es un cambio de empaquetado, y ahi esta
skill tiene poco que decir mas alla del apartado de referencias a los
ensamblados de AutoCAD; si el diff no contiene C# ni IFC, dilo en el informe
en vez de rellenar.

**C# que no es de AutoCAD ni de IFC.** `**/*.cs` casa con cualquier C#:
tambien con una API web, un servicio de fondo o un juego. Ese diff llega
aqui igualmente, y —al haber casado un patron de dominio— **el revisor
generico no entra**, asi que esta skill es la unica revision que ese cambio
va a tener. La regla en ese caso:

- **Si aplica**: la seccion "Trampas de C# que aparecen aqui" (cultura,
  comparacion de dobles, precision, `catch` vacio, `async void`, nulos,
  recursos no liberados) y todo el metodo — puerta determinista, clon,
  suite, mutacion, caso que rompe.
- **No aplica**: las secciones de interoperabilidad con AutoCAD, de modelo
  de datos IFC y de rendimiento sobre modelos grandes. No se fuerzan
  hallazgos sobre transacciones o unidades que el diff no tiene.
- **Y se dice en el informe**, con esas palabras: que el C# revisado no toca
  AutoCAD ni IFC, que criterios se aplicaron y cuales no, y que por tanto
  conviene una revision generica adicional si el cambio es de peso. Un
  informe que calla esto se lee como una revision de dominio completa
  cuando fue media.

Si el diff toca ademas otros dominios, cada revisor recibe **solo la parte que
casa con su patron**. No leas el resto del diff por comodidad; solo si un
hallazgo concreto lo necesita para sostenerse, y anotalo como dicen las instrucciones de la
peticion sobre lo que se lee.

## Antes de revisar: la puerta determinista

La revision **no empieza** hasta que pasan, en este orden (las reglas de la
puerta estan en las instrucciones de la peticion):

1. **Build** (`dotnet build` / la solucion completa, en Release si el proyecto
   lo usa).
2. **Linter / analizadores** (analizadores de Roslyn, `dotnet format
   --verify-no-changes`, reglas del `.editorconfig`).
3. **La suite de tests existente**, entera.

Advertencia especifica del dominio: en muchos entornos la puerta **no puede
incluir a AutoCAD**, porque el producto no esta instalado en la maquina donde
se revisa. Eso no es excusa para saltarse los pasos 1-3, que si se pueden
correr; ver "Lo que no se puede reproducir" mas abajo.

## Como se revisa: reproducir, no leer

Leer el diff sirve para saber **donde mirar**. El hallazgo se construye
ejecutando:

1. **Clonar el repo a un directorio temporal** fuera del arbol de trabajo de
   nadie, y situarse en la rama de la tarea. Un clon nuevo no hereda nada:
   ni paquetes NuGet restaurados, ni `bin/`, ni `obj/`. Restaurar y compilar
   siempre, **y otra vez tras cada cambio de rama dentro del mismo clon**.
2. **Correr la suite entera uno mismo**, y anotar el resultado real (numero de
   tests, fallos, tiempo). "Los tests pasan" sin haberlos corrido no vale.
   Una sola vez por ronda, sin repetir la que ya trae la peticion
   (las instrucciones de la peticion).
3. **Mutar las protecciones**: romper a proposito la linea que el diff dice
   proteger (el `Commit()`, la comprobacion de `IsErased`, el
   `CultureInfo.InvariantCulture`, el factor de unidades) y comprobar que
   algun test se pone rojo. Si sigue verde, la red de regresion no existe y
   eso ya es un hallazgo.
4. **Construir el caso que rompe**: un test, un fichero IFC minimo, un dibujo
   de prueba, o un programa de consola de veinte lineas. Un hallazgo con
   reproduccion se corrige; un hallazgo sin ella se discute.
5. **Ejercitar la entrada real**, no solo la API interna: el comando que el
   usuario escribe, el exportador completo, el fichero que sale al disco.

Reproducciones baratas que este dominio agradece:

- **Round-trip de IFC**: exportar, volver a leer con una libreria distinta de
  la que escribio (o con un visor), y comparar. Los ficheros IFC rotos suelen
  escribirse sin error y fallar al leerse.
- **Cambiar la cultura del proceso** a una con coma decimal
  (`es-ES`, `de-DE`) y repetir la exportacion/importacion. Rompe mas codigo
  del que parece.
- **Modelo grande de verdad**: si el diff toca rendimiento, medir con un
  modelo del orden de magnitud real, no con tres elementos.

## Que se revisa

### Interoperabilidad con la API de AutoCAD

- **Transacciones.** Toda lectura o escritura de la base de datos del dibujo
  va dentro de una transaccion, y toda transaccion que modifica termina en un
  `Commit()` explicito. Sin `Commit()`, el `Dispose` aborta y **los cambios
  desaparecen en silencio**: el comando dice que hizo el trabajo y no lo hizo.
- **`using` / `Dispose`.** La transaccion, el `DocumentLock`, las bases de
  datos laterales (`new Database(...)`) y los `DBObject` creados y **no**
  anadidos a la base de datos van en `using` o se disponen. Y al reves: un
  objeto que ya pertenece a la base de datos **no** se dispone a mano; hacerlo
  es corrupcion, no limpieza.
- **Modo de apertura.** `GetObject(..., OpenMode.ForWrite)` cuando solo se
  lee, o `ForRead` seguido de una escritura sin `UpgradeOpen()`. Objetos
  abiertos con una transaccion y usados dentro de otra.
- **Objetos borrados.** `IsErased` antes de usar un `ObjectId` guardado, e
  iteradores que devuelven borrados cuando se piden explicitamente.
- **`ObjectId` frente a `Handle`.** El `ObjectId` es valido dentro de la
  sesion; persistirlo entre sesiones o entre dibujos no funciona. Lo que se
  persiste es el `Handle`.
- **Hilos y contexto del documento.** La API no es segura para hilos:
  cualquier acceso a `Database`, `Document` o `Editor` desde un `Task.Run`, un
  `Parallel.For` o la continuacion de un `await` que no vuelve al hilo del
  documento. `LockDocument()` cuando se escribe desde contexto de aplicacion,
  desde una paleta o sobre un documento que no es el activo.
  `MdiActiveDocument` puede ser nulo.
- **Excepciones de la API.** Capturar la excepcion generica y tragarse un
  `ErrorStatus` (`eLockViolation`, `eWasErased`, `eNotOpenForWrite`) convierte
  un fallo concreto en un comportamiento raro sin mensaje.
- **Eventos.** Suscribirse a eventos de la base de datos o del gestor de
  documentos y no desuscribirse deja el plugin llamando sobre documentos
  cerrados durante el resto de la sesion de AutoCAD.
- **Estado estatico.** Un plugin vive tanto como la sesion: un `static`
  mutable arrastra estado de un dibujo al siguiente.
- **Referencias a los ensamblados de AutoCAD.** Van con copia local
  desactivada. Copiadas al directorio de salida, el plugin falla al cargar o
  tumba el producto. Y la version del framework debe seguir siendo la que
  soporta la version de AutoCAD declarada.

### Modelo de datos IFC

- **Jerarquia espacial.** Proyecto, emplazamiento, edificio, planta y
  elementos, agregados con las relaciones correspondientes. Un elemento sin
  contencion espacial se escribe sin error y desaparece en la mitad de los
  visores.
- **Identificadores globales.** Deben ser identificadores IFC validos, unicos
  y **estables entre exportaciones**. Regenerarlos en cada exportacion rompe
  el seguimiento de cambios, las anotaciones y la federacion de modelos, y no
  se nota hasta la segunda exportacion.
- **Propiedades.** Conjuntos de propiedades enlazados por la relacion correcta
  y con el tipo de valor correcto. Un numero escrito como texto pasa la
  exportacion y falla en la medicion.
- **Unidades.** La asignacion de unidades del proyecto tiene que coincidir con
  los numeros que se escriben. El error clasico es el dibujo en milimetros
  exportado a un proyecto declarado en metros: el factor 1000 aplicado dos
  veces, o ninguna. Angulos en radianes frente a grados, misma historia.
- **Sistemas de coordenadas.** Colocacion relativa frente a absoluta mezcladas
  en el mismo modelo; el norte real y la georreferenciacion del emplazamiento;
  coordenadas de proyecto frente a coordenadas topograficas. Un modelo con
  coordenadas grandes (del orden de las UTM) escrito con precision
  insuficiente sale desplazado o deformado, no roto: por eso se cuela.
- **Version del esquema.** Lo que declara la cabecera y lo que contiene el
  fichero tienen que ser lo mismo. Entidades y atributos que existen en una
  version y no en otra, entidades marcadas como obsoletas, y la definicion de
  vista declarada frente a la que el fichero cumple de verdad.
- **Serializacion.** Codificacion del fichero y escapado de los caracteres no
  ASCII en nombres y descripciones. Un nombre con una letra acentuada o una
  ene con virgulilla mal escapada invalida el fichero entero.

### Rendimiento sobre modelos grandes

- Una transaccion por elemento dentro de un bucle de decenas de miles de
  elementos, o transacciones anidadas innecesarias.
- Abrir cada objeto para filtrar por una propiedad que se podia filtrar antes
  de abrirlo.
- Materializar la coleccion entera en memoria cuando se podia recorrer.
- Busqueda lineal dentro de un bucle sobre las relaciones IFC: es cuadratico y
  se nota solo a partir de cierto tamano. Indexar por identificador.
- Refrescos de pantalla o escritura en la linea de comandos por elemento.
- Concatenacion de cadenas en el bucle de serializacion.
- **Y la regla que las cubre a todas**: una mejora de rendimiento sin un
  numero medido antes y despues, sobre un modelo del tamano real, no es una
  mejora — es una hipotesis. Pidela medida.

### Trampas de C# que aparecen aqui

- **Cultura.** Convertir numeros a texto o al reves sin cultura invariante al
  escribir o leer IFC, DXF o cualquier formato de intercambio. En una maquina
  con coma decimal el fichero sale corrupto y en la del desarrollador no.
- **Comparacion de dobles.** Coordenadas comparadas con igualdad exacta en vez
  de con la tolerancia del modelo.
- **Precision.** Coordenadas de modelo grandes en simple precision.
- **`catch` vacio** o que captura la excepcion base y sigue como si nada.
- **`async void`**, y esperas sincronas sobre tareas en el hilo de interfaz:
  bloqueo permanente del producto.
- **Nulos.** El documento activo, la seleccion y el resultado de una peticion
  al usuario pueden no existir; el usuario puede cancelar.
- **Recursos no liberados cuando salta la excepcion**: sin `using`, un `return`
  temprano o un fallo deja el bloqueo del documento puesto.

### Regla 4D en C#, AutoCAD e IFC

La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
duplicacion, en duplicacion.md. Aqui:

- Duplicacion: dos metodos que abren la `Transaction` y recorren el
  `BlockTableRecord` igual, cambiando solo el filtro de entidad.
- Desviacion: tocar el exportador IFC en una tarea del comando de dibujo.
- Diluvio: una jerarquia de clases por tipo IFC donde basta un diccionario.
- Disfraz: un test que solo comprueba que el IFC generado "no es nulo", o un
  `catch` vacio que hace pasar la importacion fallida por buena.

## Clasificacion de hallazgos

**CRITICO** — perdida de datos, corrupcion de estado, o el codigo hace lo
contrario de lo que dice. En este dominio:

- Transaccion sin `Commit()` en un camino que dice modificar: el usuario
  ejecuta el comando, no sale error, y el dibujo no cambia.
- Llamada a la API de AutoCAD desde un hilo distinto al del documento: tumba
  el producto y se lleva el trabajo sin guardar del usuario.
- `Dispose` sobre un objeto propiedad de la base de datos.
- Factor de unidades mal aplicado en la exportacion: el modelo entero sale a
  escala equivocada y el error se propaga a mediciones y presupuestos.
- Identificadores globales regenerados en cada exportacion.
- Conversion numerica dependiente de la cultura al escribir el fichero de
  intercambio.
- Un fichero declarado en una version del esquema que contiene entidades de
  otra: el receptor no puede abrirlo.

**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:

- Elementos exportados sin contencion espacial: no se ven en el visor del
  cliente.
- Falta el bloqueo del documento al escribir desde una paleta: falla la
  primera vez que alguien lo usa sin el dibujo enfocado.
- `ErrorStatus` tragado: el comando falla en silencio ante un objeto bloqueado.
- Eventos nunca desuscritos.
- Recorrido cuadratico de las relaciones IFC: correcto, pero el modelo real
  del cliente tarda horas.
- Propiedades escritas con el tipo de valor equivocado.

**MENOR** — todo lo demas: nombres, comentarios que ya no son ciertos,
duplicacion sin consecuencia demostrada, un `using` de mas, estilo.

## Lo que no se puede reproducir

Si AutoCAD no esta disponible en la maquina de revision, hay hallazgos que no
se pueden demostrar ejecutando. En ese caso:

- Reproduce lo que si se puede sin el producto: la logica pura, la
  serializacion IFC, la conversion de unidades, el comportamiento con otra
  cultura, la suite de tests.
- Para lo demas, **dilo tal cual en el informe**: "no verificado, requiere
  AutoCAD instalado", con el caso concreto que habria que ejecutar y el
  resultado esperado. Un hallazgo declarado como no verificado es util; el
  mismo hallazgo presentado como comprobado es una mentira que alguien
  descubrira mas tarde.

Lo que **no** vale es degradar la revision entera a lectura de diff y no
decirlo.

## El informe

Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `csharp-autocad-ifc-reviewer` en `- Revisor:`.

## Lo que esta skill NO hace

Lo que ningun revisor hace esta en las instrucciones de la peticion; este no anade nada propio.
