# RAVN GARAGE — 0.1 foundation
Windows local desktop studio for BeamNG vehicle development. No cloud inference or subscriptions.
## Development
Install Node.js 22+, Rust stable, Visual Studio C++ build tools and WebView2. Run npm install, npm run test, npm run tauri dev. Build with npm run tauri build.
## Scope of this commit
Desktop shell, local workspace path validation, navigation and initial automated tests. AI runtime, model benchmark, project editing, 3D import, audio and portable packaging remain pending. No simulation or automatic modifications are implemented yet.
## Architecture
Tauri 2 + React + TypeScript; Rust manages privileged operations. Local-only Ollama, Three.js, isolated Blender conversion and snapshots are planned. Never overwrite original game files or execute generated scripts without isolation and consent. Stop only owned runtime processes. No paid services.
