# RAVN GARAGE — STAB-010 · Prueba de aceptación
Candidata PRE-BETA. Baseline STAB-008: build 74 CI verde. Probar la publicación de STAB-009 una vez que su CI esté verde. No declarar beta aprobada hasta completar pruebas reales.

## Preparación
Registrar VERSION.txt, Windows, GPU, RAM, modelo(s) instalados, contexto efectivo y si la instalación es nueva o actualizada. Usar copia de un mod de confianza (King GYM RK350 como caso prioritario), respaldar ravn-garage-data, conservar original y versión anterior. No desactivar controles de Windows. Si el ejecutable sin firma no puede abrirse, registrar BLOQUEADO.

## Pruebas prioritarias
| ID | Acción | Criterio observable | Resultado |
|---|---|---|---|
| A01 | Abrir portable y revisar navegación | Cuatro accesos principales, opciones avanzadas plegadas, sin error de inicio | NO PROBADO |
| A02 | Detectar equipo, iniciar Ollama propio y descargar modelo con autorización | Inventario disponible, GPU detectada o aviso explícito, sin interferir con otro Ollama | NO PROBADO |
| A03 | RAVN CHAT: preguntar algo sencillo; crear otro chat; reabrir historial | Respuesta local, historial independiente, sin acceso implícito al vehículo | NO PROBADO |
| A04 | Importar ZIP King GYM y abrir Taller IA | Copia creada, original intacto, chat corresponde al vehículo | NO PROBADO |
| A05 | Consultar parámetros existentes y pedir rutas | Evidencia identificable o incertidumbre explícita; sin cambios de archivos | NO PROBADO |
| A06 | Modificar un valor existente y revisar propuesta | Antes/después correcto, no aplica sin aprobación, crea versión nueva, original intacto | NO PROBADO |
| A07 | Abrir Ver en 3D y elegir una PC de King GYM | Carga sin congelamiento permanente, muestra mallas correctas disponibles, avisos de faltantes; registrar tiempo y memoria | NO PROBADO |
| A08 | Aislar grupo JBeam, doble clic, separar al 100% y restablecer | Posiciones restauradas, sin cambios del mod; no exigir simulación física | NO PROBADO |
| A09 | Adjuntar texto/JBeam/PDF textual e imagen de prueba | Vista previa, cita datos reales, informa límites; modelo visual compatible | NO PROBADO |
| A10 | Adjuntar clip MP4 H.264 corto | Cuatro fotogramas con marcas temporales, análisis sin inventar audio o movimiento continuo | NO PROBADO |
| A11 | Adjuntar beamng.log tras cerrar el juego | Selección explícita, extracto limitado, distingue errores ajenos al mod | NO PROBADO |
| A12 | Revisar Diagnóstico, exportar copia y probarla en BeamNG | Errores bloquean publicación, ZIP válido, variante cargable y comportamiento probado | NO PROBADO |
| A13 | Probar transición Taller → Juego → Taller | IA detenida/bloqueada cuando juega; retorno sin perder datos | NO PROBADO |
| A14 | Reiniciar aplicación y recuperar historial y proyecto | Datos conservados, propuesta pendiente recuperable si corresponde | NO PROBADO |
| A15 | Probar automático y manual, modelo faltante y adjunto grande | Selección solo de modelos instalados, error claro si incompatible; sin descarga silenciosa | NO PROBADO |

## Matriz de equipos
Ejecutar primero en el equipo de desarrollo AMD y luego en NVIDIA de Benja; si dispone de otro equipo, repetir al menos A01–A03, A07, A09, A10 y A15. No inferir aceleración ni capacidad por VRAM nominal. Registrar tiempo de primera respuesta, velocidad si está disponible, uso de memoria y errores. No exigir resultados idénticos entre GPUs.

## Gate
PASS solo si se observó el criterio. FAIL si falla; BLOQUEADO si falta firma, runtime, modelo, dispositivo o dependencia; NO PROBADO si no se ejecutó. A01–A15 son objetivos de aceptación, no resultados de CI. Fallas de pérdida de datos, cambios sin aprobación, ejecución inesperada o exportación inválida bloquean la beta. Render incompleto, rendimiento y calidad de IA deben quedar registrados y evaluados antes de aprobar. No se exige paridad visual o física con BeamNG, pero la vista 3D debe ser útil para el caso prioritario. Si hay un fallo, crear incidencia con pasos mínimos, versión, evidencia no privada y resultado esperado/real. No publicar logs con datos personales ni mods sin permiso.

## Límites conocidos
Sin firma Authenticode; materiales neutros en ensamblaje, dependencias externas y ruedas procedurales incompletas, no semántica completa slots2, no integración selección 3D → IA, video por muestreo sin audio, contexto estimado y no medición dinámica de VRAM libre. Auditoría de dependencias de desarrollo pendiente. No confundir verde de CI con aceptación funcional.
