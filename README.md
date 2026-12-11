# RAVN GARAGE

Estudio local de creación y edición de vehículos para BeamNG.drive, diseñado para usuarios sin conocimientos de programación.

## Objetivo V1
- Windows x64, distribución portable y asistente de primera ejecución, sin suscripciones ni servicios pagos.
- Agente local que importa proyectos, propone y aplica modificaciones a archivos con snapshots y restauración.
- Bench integrado con diagnóstico, métricas de inferencia, pruebas de herramientas y exportación JSON/TXT.
- Visor 3D interactivo y previsualización sonora aproximada; BeamNG conserva la simulación física y mecánica real.
- Inicio y parada de IA desde la interfaz, modo juego y liberación de procesos propios al cerrar.

## Arquitectura propuesta (pendiente de validación)
Tauri + React + TypeScript, Rust, Three.js, Ollama, Blender headless, SQLite y Web Audio. Evaluar modelos mediante pruebas reales en RTX 3060 12 GB y RTX 2080 8 GB, ambas con 32 GB de RAM. No fijar un modelo ganador antes del benchmark.

## Reglas
Sin costos sin autorización. Trabajar en ramas y PR, nunca fusionar sin aprobación. No modificar instalaciones originales del juego. Sin telemetría por defecto. Acceso del agente limitado a proyectos autorizados; no ejecutar código arbitrario generado por IA sin aislamiento y aprobación. No detener procesos ajenos.

## Estado
Fase de definición. No existe todavía un ejecutable validado.

Marca: `assets/branding/`.
