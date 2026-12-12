# RAVN GARAGE — Primeros pasos
**Windows x64 · PRE-ALPHA · BeamNG.drive**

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
- Entrá en Bench y pulsá Evaluar modelos. Podés ver el progreso y cancelar después de la prueba actual. Solo un benchmark completo con un candidato aprobado selecciona automáticamente un perfil.
- La detección de GPU no garantiza aceleración. Revisá los resultados de memoria y velocidad.

## 3. Blender (opcional)
Desde Configuración, autorizá Descargar e instalar Blender. Se usa una versión portable con soporte COLLADA y se verifica el ZIP contra el checksum del proveedor. No es obligatorio para empezar a usar Garage ni para todos los DAE. Si falla la descarga o verificación, informá el error; no uses paquetes de origen desconocido.

## 4. Importar un vehículo
- En Garage, elegí la carpeta o ZIP de un mod de confianza que tengas permiso para modificar.
- Importalo y seleccioná el vehículo. RAVN trabaja con una copia local.
- No es necesario configurar BeamNG para explorar un mod importado.
- Para jugar con una versión exportada, configurá la ruta del ejecutable de BeamNG y su carpeta de mods en las opciones de juego. Verificá que las rutas correspondan a tu instalación. Podés probar la publicación en una carpeta de pruebas independiente.

## 5. Usar el taller
### Ingeniero IA
Seleccioná el vehículo y el perfil de IA. Probá primero:
> Analizá el motor de este vehículo. Indicame qué parámetros encontraste y en qué archivos. No modifiques nada todavía.

La IA usa evidencia parcial extraída de archivos locales. Puede equivocarse o confundir variantes. Pedile una propuesta de cambios cuando quieras editar, revisá los valores originales y nuevos y aprobá solamente los cambios que entendés. Preferí crear una nueva versión de trabajo con el flujo por lotes; no publiques directamente sobre el original.

Ejemplo: aumentar el torque un 10 % sin modificar el limitador ni la transmisión. Las ediciones puntuales de JBeam existentes tienen límites de tamaño y cantidad y no admiten todos los cambios estructurales.

### Estudio 3D
Elegí un archivo DAE, OBJ o GLB y pulsá Visualizar modelo. Si las texturas dan problemas, probá Solo geometría. Blender permite conversiones adicionales. Si existe una configuración PC, podés probar el ensamblaje aproximado. No reproduce exactamente las ruedas, materiales ni deformaciones del juego.

### Sound Lab
Seleccioná una muestra WAV, OGG o MP3, opcionalmente una segunda muestra de altas RPM. Prepará las muestras, ajustá sus RPM de referencia, encendé el motor y mové el acelerador. Empezá con volumen bajo. Es una aproximación por bucles y cambios de tono, no el motor sonoro de BeamNG. Apagalo al terminar.

### Validación y juego
Revisá Diagnóstico antes de exportar o publicar. Los errores estructurales bloquean la exportación; las advertencias requieren revisión. No confundas una validación de estructura con una prueba física. Usá el modo juego para liberar la IA y probá cada cambio en BeamNG. Evitá instalar simultáneamente variantes que compartan los mismos identificadores internos.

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

## 8. Reportar un problema
Incluí el número de compilación y commit de VERSION.txt, versión de Windows, GPU, RAM, modelo IA, contexto, módulo, pasos para reproducir y mensaje exacto. No publiques datos personales, archivos de terceros sin permiso ni credenciales.

## Verificar el ZIP (opcional)
Descargá también el archivo .sha256 de la misma release. En PowerShell ejecutá:
```powershell
Get-FileHash ".\RAVN-GARAGE-Windows-x64-NNN.zip" -Algorithm SHA256
```
Reemplazá NNN por el número de compilación y compará el resultado completo con el archivo .sha256. Si difiere, no ejecutes el contenido. El checksum verifica integridad; no reemplaza una firma digital.

## Verificar procedencia (compilaciones QA-050 en adelante)
Además del SHA-256, las publicaciones nuevas requieren una atestación de GitHub. Con GitHub CLI instalado, desde la carpeta del ZIP ejecutá `gh attestation verify RAVN-GARAGE-Windows-x64-NNN.zip --repo se22ba/ravn_garage`, reemplazando NNN por el número de compilación. La consulta puede requerir Internet y autenticación en GitHub CLI. La descarga pública no requiere instalar GitHub CLI. Esta verificación no equivale a una firma Authenticode ni evita un bloqueo de Windows. No desactives protecciones.
