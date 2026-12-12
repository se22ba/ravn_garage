# RAVN GARAGE
Taller virtual local para desarrollo de vehículos de BeamNG.drive.

**Estado: PRE-ALPHA.** Compilaciones experimentales para Windows x64; la validación funcional en hardware real sigue pendiente.

## Descargar
[Releases de RAVN GARAGE](https://github.com/se22ba/ravn_garage/releases) — elegí la pre-release QA de número más alto y descargá el ZIP Windows x64 desde Assets, no Source code. No necesitás una cuenta de GitHub para descargar los archivos públicos de Releases.

[Guía de primeros pasos](docs/PRIMEROS-PASOS.md) · [Criterios de aceptación](docs/qa-acceptance.md)

El paquete incluye el ejecutable portable y las instrucciones. El SHA-256 se adjunta por separado. El ejecutable aún no está firmado; no desactives protecciones de Windows para ejecutarlo.

## Capacidades experimentales
- IA local mediante Ollama, descarga de modelos y benchmark.
- Importación de mods, conversación contextual, propuestas de cambios y edición numérica puntual de JBeam.
- Estudio 3D con DAE/OBJ/GLB, conversión opcional mediante Blender y ensamblaje estático parcial.
- Sound Lab de muestras locales, herramientas de ingeniería, validación estructural, versiones y exportación.
- Proyectos y datos locales en ravn-garage-data. No hay inferencia en la nube ni servicios pagos requeridos.

La simulación física y la fidelidad de las modificaciones deben comprobarse en BeamNG. No se certifica compatibilidad con todos los mods. Assetto Corsa no forma parte del alcance actual.

## Desarrollo
Node.js 22+, Rust stable, Visual Studio C++ Build Tools y WebView2.
```sh
npm install
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri dev
```
Compilación portable: `npm run tauri build -- --no-bundle`.

## Arquitectura y distribución
Tauri 2, React, TypeScript, Rust, Three.js, Ollama y Blender opcional. Las compilaciones aprobadas de main publican pre-releases QA con ZIP y checksum. Los pull requests no publican releases. No se sobrescriben publicaciones existentes.
Trabajá con copias de confianza; no ejecutes scripts de mods ni modifiques directamente archivos del juego.
