# RAVN GARAGE — Primeros pasos
**Windows x64 · Candidata a aceptación PRE-BETA · BeamNG.drive**

Si ya tenés Garage instalado, empezá por la sección 6 (actualización). Si es tu primera vez, seguí los pasos 1 y 2. No hace falta configurar Blender, Bench ni las herramientas avanzadas para una primera conversación.

## Lo esencial
RAVN busca reducir la dependencia de chats externos para trabajar con tus mods: elegí un vehículo, conversá con la IA local y revisá las propuestas antes de crear otra versión. El menú principal tiene cuatro accesos: Mis vehículos, Taller IA, RAVN CHAT y Configuración. El resto está en Herramientas avanzadas. Desde Mis vehículos podés abrir directamente el chat, el visor 3D y Diagnóstico.

RAVN GARAGE es un taller virtual para explorar y modificar copias de vehículos de BeamNG.drive con inteligencia artificial local. No requiere una suscripción de IA. Esta versión es experimental: que compile no significa que todas sus funciones estén validadas.

## 1. Descargar y abrir
1. Entrá en https://github.com/se22ba/ravn_garage/releases.
2. Elegí la pre-release de QA más reciente por número de compilación.
3. En Assets descargá `RAVN-GARAGE-Windows-x64-NNN.zip`. No descargues Source code.
4. Extraé todo el ZIP en una carpeta propia con permisos de escritura, por ejemplo `C:\Games\RAVN-GARAGE`. No ejecutes desde dentro del ZIP.
5. Abrí `ravn-garage.exe`.

Necesitás Windows x64 y Microsoft Edge WebView2 Runtime (https://developer.microsoft.com/microsoft-edge/webview2/). Recomendamos Windows 11, 32 GB de RAM, GPU dedicada y al menos 30 GB libres para empezar; el espacio real depende de modelos, herramientas, mods y versiones. Internet es necesario para las descargas iniciales. No hay requisitos de GPU certificados todavía.

El ejecutable de desarrollo no está firmado. Windows puede bloquearlo por Smart App Control u otras políticas. Si ocurre, informá el error al desarrollador y no desactives las protecciones del equipo. La firma digital está pendiente.

## 2. Preparar la inteligencia artificial
- Entrá en Configuración y pulsá Comprobar entorno y detectar equipo.
- Revisá la GPU detectada. Si es AMD, verificá que se haya seleccionado el complemento ROCm; si es NVIDIA, dejalo desmarcado.
- Autorizá la descarga oficial y pulsá Descargar e instalar Ollama. La aplicación verifica los paquetes antes de extraerlos.
- Cuando el motor esté disponible, descargá primero un modelo compatible. No es obligatorio descargar los tres.
- Como punto de partida, Qwen 2.5 Coder 7B es un candidato razonable para edición de archivos; Qwen 3.5 4B es una alternativa más pequeña. Qwen 3.5 9B requiere más recursos. El mejor perfil depende del resultado real en tu PC.
- Opcional: abrí Herramientas avanzadas → Bench y pulsá Evaluar modelos. Podés ver el progreso y cancelar después de la prueba actual. Solo un benchmark completo con un candidato aprobado selecciona automáticamente un perfil.
- La detección de GPU no garantiza aceleración. Revisá los resultados de memoria y velocidad.

### Selección automática de IA
Ambos chats usan selección automática por defecto. RAVN considera los modelos descargados, la VRAM dedicada detectada, el perfil guardado por Bench (preferente para trabajo técnico) y el tamaño aproximado de la consulta y adjuntos. Para visión solo selecciona Qwen 3.5. En Ajustes de IA podés desactivar la selección automática y elegir modelo/contexto manualmente. No descarga modelos sin autorización. El contexto calculado es una estimación; no mide VRAM libre ni garantiza que el modelo quepa en GPU. Si falla por memoria o contexto, reducí los adjuntos o ajustá manualmente. Las propuestas conservan el perfil elegido al planificarlas.

## 3. Blender (opcional)
Desde Configuración, autorizá Descargar e instalar Blender. Se usa una versión portable con soporte COLLADA y se verifica el ZIP contra el checksum del proveedor. No es obligatorio para empezar a usar Garage ni para todos los DAE. Si falla la descarga o verificación, informá el error; no uses paquetes de origen desconocido.

## 4. Importar un vehículo
- En Mis vehículos, elegí la carpeta o ZIP de un mod de confianza que tengas permiso para modificar.
- Importalo y seleccioná el vehículo. RAVN trabaja con una copia local.
- No es necesario configurar BeamNG para explorar un mod importado.
- Para jugar con una versión exportada, configurá la ruta del ejecutable de BeamNG y su carpeta de mods en las opciones de juego. Verificá que las rutas correspondan a tu instalación. Podés probar la publicación en una carpeta de pruebas independiente.

## 5. Usar el taller

| Quiero... | Dónde entro |
|---|---|
| Consultar o editar mi mod | Mis vehículos → Conversar con IA |
| Ver el vehículo y sus piezas | Mis vehículos → Ver en 3D |
| Revisar archivos antes de exportar | Mis vehículos → Diagnóstico |
| Conversar sobre cualquier tema | RAVN CHAT |
| Instalar modelos o configurar el juego | Configuración |

Empezá con Consultar. Solo cambiá a Modificar vehículo si realmente querés crear una versión nueva.
### Taller IA
Elegí el vehículo en la columna izquierda y escribí abajo. El historial corresponde a ese vehículo. Enter envía y Shift + Enter agrega una línea. Los ajustes técnicos y las opciones del proyecto están plegados. Para editar, elegí el modo Modificar vehículo y escribí qué querés cambiar. RAVN prepara el plan y la propuesta automáticamente si no hay dudas ni archivos pendientes. Si los hay, revisalos antes de continuar. Compará los archivos Antes y Después, elegí el nombre de la nueva versión y aprobá únicamente cuando estés conforme. El original no se modifica. El modo Consultar es de solo lectura. Para diagnosticar un fallo del juego, cerrá BeamNG, volvé al Taller IA y elegí + Adjuntar → Log de BeamNG. Si configuraste la carpeta mods del juego, el selector intenta abrir su carpeta superior; confirmá beamng.log. RAVN lee hasta los últimos 256 KiB, prepara un extracto de hasta 12 KB priorizando errores, avisos y líneas recientes, y propone una consulta. Revisá el extracto y enviá. Puede incluir errores ajenos al vehículo activo, y no sustituye revisar el log completo. No modifica el log ni lo envía a servicios externos. En + Adjuntar podés elegir texto, código, logs, PDF textual, DOCX o una imagen compatible. Pedile, por ejemplo, «Revisá este beamng.log y explicame qué error puede afectar al mod» o «¿Qué se observa en esta captura?». Hasta tres archivos de texto (24 KB cada uno, 48 KB total, sujeto al contexto); PDF/DOCX hasta 8 MiB, PDF hasta 30 páginas, sin OCR. Las imágenes requieren Qwen 3.5 instalado y al menos 8192 tokens. En Taller IA solo se conservan los nombres de adjuntos en el historial; para volver a analizarlos, adjuntalos otra vez. Los adjuntos se usan únicamente en Consultar, no directamente en las propuestas de modificación. Video: en + Adjuntar elegí Video corto (MP4/WebM/MOV compatible con el decodificador de Windows, hasta 100 MiB y 120 segundos). RAVN extrae cuatro fotogramas distribuidos y los presenta en un mosaico con tiempos. Revisá la imagen antes de enviar. No analiza audio ni movimiento continuo. Requiere Qwen 3.5 y al menos 8192 tokens; sustituye la imagen adjunta anterior. Ejemplo: «Compará los fotogramas y explicá qué se observa en cada momento; no inventes velocidades ni causas».
Seleccioná el vehículo y usá el perfil de IA recomendado. Probá primero:
> Analizá el motor de este vehículo. Indicame qué parámetros encontraste y en qué archivos. No modifiques nada todavía.

La IA usa evidencia parcial extraída de archivos locales. Puede equivocarse o confundir variantes. Pedile una propuesta de cambios cuando quieras editar, revisá los valores originales y nuevos y aprobá solamente los cambios que entendés. Preferí crear una nueva versión de trabajo con el flujo por lotes; no publiques directamente sobre el original.

Ejemplo: aumentar el torque un 10 % sin modificar el limitador ni la transmisión. Las ediciones puntuales de JBeam existentes tienen límites de tamaño y cantidad y no admiten todos los cambios estructurales.

### Vista 3D
Desde Mis vehículos pulsá Ver en 3D. Elegí una versión del auto: si existe una sola configuración o default.pc, RAVN intenta abrirla automáticamente; si hay varias, elegí una. Resuelve las piezas locales y sus defaults de slots cuando están declarados. Elegí Vehículo completo o un componente en el selector de vista. Las mallas se agrupan por las partes JBeam que las referencian. Mové Separación de piezas para descomponer el conjunto sin modificar archivos. Hacé doble clic sobre una pieza para aislar su grupo y usá Restablecer vehículo para recomponerlo. Podés girar y acercarte. Los grupos son referencias JBeam, no categorías semánticas garantizadas; la selección todavía no se envía automáticamente a la IA. Si falta una pieza, revisá los avisos del ensamblaje. Los DAE individuales se admiten hasta 80 MiB, con 128 MiB acumulados por ensamblaje. La vista ensamblada usa materiales neutros y no reproduce exactamente las ruedas, posiciones dinámicas, dependencias externas ni física del juego. La carga manual y Blender quedan en opciones avanzadas.

### Motor y sonido (opcional, en Herramientas avanzadas)
Seleccioná una muestra WAV, OGG o MP3, opcionalmente una segunda muestra de altas RPM. Prepará las muestras, ajustá sus RPM de referencia, encendé el motor y mové el acelerador. Empezá con volumen bajo. Es una aproximación por bucles y cambios de tono, no el motor sonoro de BeamNG. Apagalo al terminar.

### Validación y juego
Revisá Diagnóstico antes de exportar o publicar. Los errores estructurales bloquean la exportación; las advertencias requieren revisión. No confundas una validación de estructura con una prueba física. Usá el modo juego para liberar la IA y probá cada cambio en BeamNG. Guardá tu progreso y pulsá Cerrar juego / launcher para solicitar el cierre del proceso iniciado por RAVN y su árbol, sin forzar la terminación. Si el proceso original ya terminó y el juego permanece abierto, cerralo manualmente. Luego pulsá Volver al taller. Evitá instalar simultáneamente variantes que compartan los mismos identificadores internos.

### Adjuntar un mod ZIP\nEn ambos chats, + Adjuntar → Mod ZIP (hasta 2 GiB comprimidos y descomprimidos, 10000 entradas). RAVN inventaría el contenido sin extraerlo al disco, muestra un listado parcial y busca fragmentos de JBeam, PC, Lua, HTML, JSON y otros textos al enviar la consulta. Máximo 80 candidatos de texto de hasta 512 KiB cada uno y 8 MiB acumulados; extracto de hasta 18 KB por ZIP. Para DAE, DDS, JPG y PNG internos pulsá Explorar DAE e imágenes del ZIP, filtrá y seleccioná el recurso. DAE genera inventario estructural XML (hasta 80 MiB y un millón de nodos), no render; DDS compatible con el decodificador, JPG y PNG se convierten a una imagen de consulta (hasta 8 MiB, límites visuales existentes). También se pueden adjuntar DAE y DDS individuales. DDS DX10/BC7 y otras variantes no soportadas pueden fallar; no se garantiza compatibilidad con todas las texturas. No ejecuta scripts. El ZIP permanece en su ubicación original y queda vinculado a la conversación de RAVN CHAT o al vehículo del Taller IA durante la sesión de Garage. Cada mensaje vuelve a recuperar evidencia según la nueva consulta. Quitar desvincula el ZIP. Si cerrás Garage, deberás adjuntarlo otra vez; los extractos guardados en RAVN CHAT no equivalen a acceso persistente al ZIP. En Taller IA se requiere un proyecto seleccionado y modo Consultar; no modifica el ZIP.\n\n## Prompts para probar
No hace falta aprender comandos especiales. Escribí como lo harías en Claude. En Taller IA, primero elegí el vehículo. Pedí evidencia y una propuesta antes de aplicar cambios.

| Qué querés hacer | Ejemplo de prompt |
|---|---|
| Entender un mod | Explicame cómo está organizado este vehículo. Indicame qué archivos pudiste revisar. |
| Encontrar errores | Revisá los JBeam disponibles. ¿Ves algún error de estructura? No modifiques nada. |
| Potencia | Proponé aumentar el torque un 10 % sin cambiar el limitador ni la transmisión. Mostrame los valores actuales y propuestos. |
| Caja | Quiero una caja de seis marchas. Revisá primero si la configuración actual admite ese cambio. |
| Suspensión | Proponé ajustes para reducir el rebote. No inventes parámetros que no estén en los archivos. |
| Código | Explicame el script Lua disponible e indicame qué habría que probar en BeamNG. |
| Validación | Revisá qué cambios propondrías y qué pruebas tengo que hacer antes de exportar. |
| Vehículo que no aparece | Revisá la estructura del mod y las referencias JBeam/PC disponibles. ¿Qué podría impedir que aparezca en el selector del juego? Separá evidencia de hipótesis. |
| Potencia objetivo | Quiero llegar a 350 CV. Revisá si hay evidencia suficiente de las curvas de torque y RPM. Proponé cambios sin garantizar esa potencia hasta medirla en el juego. |
| Log adjunto | Identificá los errores recientes de beamng.log. Citá las líneas del extracto y diferenciá los errores del mod de los del juego. |
| Captura adjunta | Describí el defecto visible en la carrocería. Decime qué referencias de mallas conviene verificar y por qué. |
| Video adjunto | Compará los cuatro fotogramas con sus tiempos. Indicá qué cambios se ven; no deduzcas velocidad ni audio. |
| Cambios acotados | En modo Modificar vehículo, proponé una edición puntual de un valor existente. Conservá el resto del archivo y mostrame el antes y después. |

En **RAVN CHAT**, el historial de conversaciones está a la izquierda y el mensaje abajo. Usá Nueva conversación para empezar de cero. El menú + Adjuntar permite elegir archivo, imagen o video corto; Ajustes de IA conserva los controles técnicos. Independiente del vehículo, podés conversar, estudiar, programar, adjuntar texto/código, PDF con capa textual, DOCX y una imagen compatible con Qwen 3.5. Para probar: «Explicame este código», «Resumí el documento adjunto y citá sus páginas», «¿Qué error aparece en esta captura?». Revisá los adjuntos antes de enviar. La búsqueda online es opcional (Wikipedia o SearXNG propio); requiere confirmación explícita. RAVN CHAT no edita tu mod ni tiene acceso automático al proyecto.

### Qué no hace todavía
**Todavía pendiente:** ensamblaje visual fiel (materiales y dependencias), selección de piezas vinculada al agente, análisis de video continuo y audio, adjuntos directos en propuestas de modificación y detección automática de todas las instalaciones de BeamNG. No hace falta probar esas funciones todavía. El visor actual es aproximado y los DAE por encima del límite no cargan. No confundas una recomendación del modelo con una comprobación dentro del juego.

## 6. Actualizar sin perder tus proyectos
Al lado del ejecutable se crea `ravn-garage-data`. Esta carpeta contiene modelos, herramientas, proyectos, conversaciones y versiones.

- Para una prueba limpia: extraé la nueva versión en otra carpeta.
- Para continuar con tus datos: cerrá Garage y sus operaciones, hacé una copia de seguridad completa de `ravn-garage-data` en otro lugar y reemplazá solo el ejecutable de tu instalación de trabajo con el nuevo ejecutable extraído.
- No borres ni reemplaces la carpeta de datos. Guardá el ejecutable anterior para poder volver a probarlo; la compatibilidad de datos entre compilaciones experimentales no está garantizada.
- No compartas tu carpeta de datos ni tus mods privados por error.

## 7. Solución de problemas
| Problema | Qué revisar |
|---|---|
| No aparece el ZIP | Elegí una pre-release y abrí Assets; los artefactos de Actions requieren una cuenta. |
| Windows bloquea el programa | Informá el mensaje exacto; el ejecutable aún no está firmado. |
| Ollama no responde | Configuración: comprobar entorno, iniciar IA y verificar inventario. No cierres instancias ajenas de Ollama. |
| No hay modelos | Descargá uno desde Configuración con Internet. |
| Benchmark lento | Revisá el progreso y el caso actual; la cancelación es cooperativa. |
| El DAE no carga | Probá Solo geometría y registrá el error. |
| Sonido extraño | Verificá duración, RPM de referencia y tipo de muestra. |
| No se puede exportar | Revisá errores y advertencias de Diagnóstico. |

## 8. Prueba de aceptación y reporte de problemas
Para la primera prueba no hace falta usar todos los módulos. Primero verificá que puedas abrir un mod, conversar, preparar una modificación acotada, visualizarlo y probar una copia en el juego. Registrá PASS, FAIL o NO PROBADO. Un fallo no se resuelve marcándolo como aprobado. El checklist detallado está en `ACEPTACION-BETA.md` en el repositorio.


Incluí el número de compilación y commit de VERSION.txt, versión de Windows, GPU, RAM, modelo IA, contexto, módulo, pasos para reproducir y mensaje exacto. No publiques datos personales, archivos de terceros sin permiso ni credenciales.

## Verificar el ZIP (opcional)
Descargá también el archivo .sha256 de la misma release. En PowerShell ejecutá:
```powershell
Get-FileHash ".\RAVN-GARAGE-Windows-x64-NNN.zip" -Algorithm SHA256
```
Reemplazá NNN por el número de compilación y compará el resultado completo con el archivo .sha256. Si difiere, no ejecutes el contenido. El checksum verifica integridad; no reemplaza una firma digital.

## Verificar procedencia (compilaciones QA-050 en adelante)
Además del SHA-256, las publicaciones nuevas requieren una atestación de GitHub. Con GitHub CLI instalado, desde la carpeta del ZIP ejecutá `gh attestation verify RAVN-GARAGE-Windows-x64-NNN.zip --repo se22ba/ravn_garage`, reemplazando NNN por el número de compilación. La consulta puede requerir Internet y autenticación en GitHub CLI. La descarga pública no requiere instalar GitHub CLI. Esta verificación no equivale a una firma Authenticode ni evita un bloqueo de Windows. No desactives protecciones.
