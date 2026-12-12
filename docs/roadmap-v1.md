# RAVN GARAGE — V1 release scope

Approved scope: 2026-12-11. Formula engineering, livery and telemetry are part of V1, not deferred to V2. Offline/local inference, no paid services; generic BeamNG architecture with optional Formula specialization. Target acceptance on RTX 2080 8 GB and RTX 3060 12 GB PCs.

## Delivery order and gates

| ID | Scope | Acceptance target |
|---|---|---|
| 000–002 | Foundation, branding, hardware | Launch on both target Windows PCs; reliable detection |
| 003 | Local AI runtime | Automated setup, owned runtime, offline inference after model acquisition |
| 004B | Adaptive benchmark | Measure quality, latency, throughput, RAM/VRAM and context retention across candidate models and supported contexts; persist Fast/Balanced/Engineering profiles |
| 005B | Projects, ZIP import, variants | Safe import, creation, duplication; distinct in-game variants where supported |
| 006B | Multifile agent | Long natural language requests decomposed into explicit requirements and bounded tasks; file discovery, creation and editing, validation, checkpoints, requirement tracking, persistent per-project conversation and plan |
| 007 | Validators | JBeam/JSON structure, supported semantic checks, Lua syntax-only checks; never execute imported code |
| 008 | Versions | Complete checkpoints, safe recovery, storage controls and recovery testing |
| 009 | 3D studio | Interactive model inspection, supported materials/textures and assembly |
| 010 | Blender | Isolated local asset conversion, controlled invocation and lifecycle |
| 011 | Engine/Sound Lab | RPM/audio preview and calculated power/torque curves where data supports them |
| 012 | BeamNG export | Validated ZIP packaging, no overwrite of game installation |
| 013 | Resource lifecycle | Cancellation, owned process-tree cleanup, GPU release, bounded memory and disk use |
| 015 | Vehicle Engineering Lab | Powertrain, transmission, aero, suspension, tyres, brakes, chassis, hybrid where supported; calculated plots, comparison and editable setups |
| 016 | Formula Engineering Pack | Classic, V10, V8, turbo-hybrid and custom reference profiles; high/low downforce, race, qualifying, wet and custom setups; generic vehicle support retained |
| 017 | Livery Studio | Supported material/texture inspection, editing and preview; user-owned assets |
| 018 | BeamNG telemetry | Local capture/import with supported game integration, timestamped channels, analysis and AI feedback linked to a version and test session |
| 014 | Portable distribution | Double-click setup and packaging, dependency integrity, no subscription |
| QA | Acceptance | Test both PCs, real Formula mods, simple and long requests, setup generation, export and telemetry loop, recovery, offline operation and clean exit |

Current delivery: macro N QA hardening; see qa-acceptance.md. Split into independently compilable increments: requirement planning and bounded discovery; staged multi-file create/edit with explicit apply and recovery; persistent conversation/requirement ledger; agent benchmarks. Do not equate an implemented screen or green CI with release acceptance.

## Adaptive context

Candidate sizes 4096, 8192, 16384, 32768 and 65536 tokens only where supported by model and measured resources. Measure time to first token, generation speed, total latency, peak VRAM/RAM, task correctness, structured output, requirement retention and stability. No assumed results. Prefer bounded relevant file retrieval, context budgets with output reserve, decomposition and persistent state over sending entire mods. No token quota from cloud inference; context and hardware constraints remain.

## Engineering accuracy

Discover actual mod capabilities and parameter conventions before editing. Do not invent unsupported JBeam fields, physical values or telemetry channels. Distinguish parsed parameters, analytical estimates, and measured in-game data. No claim that static checks certify vehicle physics or that a reference profile is regulation-compliant. BeamNG remains the physical test environment. Telemetry integration method and supported channels require verification against actual game version and mods. Preserve original assets and game installation; use versioned workspace copies. No automatic execution of untrusted generated or imported scripts.

## Release gates

Every code increment must pass Windows CI before proceeding. V1 requires all listed capabilities in an explicitly supported scope plus real acceptance tests; unsupported operations must be reported clearly, not fabricated. Hardware, dependency security, crash recovery, lifecycle, accuracy and performance are release gates. No paid dependencies or services without explicit authorization.

## Conversational acceptance
Friendly Spanish track-engineer interaction, context-aware questions before ambiguous changes, grounded summaries after confirmed execution, relevant driving feedback prompts (understeer/oversteer, corner phase, conditions), persistent project conversation and no invented results. Conversation and execution are separate responsibilities.

## Additional approved V1 requirements
Game Bridge: configurable game executable and mods directory, direct publication/launch, mode game in engineer and Garage, backend AI/game exclusion. Persistence: closing or entering game mode must preserve confirmed progress; cache cleaning is selective and explicit. Recovery, storage inventory and backup/restore are release gates. No implicit deletion of user data.
