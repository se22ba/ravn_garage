# RAVN GARAGE — V1 acceptance gates
Status: development candidate; NOT a V1 release candidate. Windows CI is necessary, not sufficient.
## Hardware acceptance
Run separately on Sebas's AMD RX 9070 XT (exploratory), RTX 3060 12 GB and RTX 2080 8 GB (required). Record Windows build, GPU driver, GPU/RAM free before and after, app commit, model digest, context, runtime versions. Use disposable copies of trusted mods and an empty dedicated workspace.
| ID | Procedure | Pass criterion | State |
|---|---|---|---|
| QA-01 | Launch from writable folder, inspect first-run setup and all 12 modules | No crash, readable controls at 800/1200/1920 widths | NOT RUN |
| QA-02 | Open second instance in same folder | Denied; first remains usable | CI test added, GUI NOT RUN |
| QA-03 | Install vendor ZIP with correct and incorrect SHA, traversal and special entry tests | Only valid expected package installs; existing files unchanged | NOT RUN |
| QA-04 | Download models, disconnect Internet, run four benchmark cases | No cloud dependency, report actual throughput and memory | NOT RUN |
| QA-05 | Import representative real Formula mod, plan long Spanish request, generate and review batch | Requirements and unrelated content preserved; no silent changes | NOT RUN |
| QA-06 | Approve batch and restore snapshot to new variant | Source unchanged; valid export; no automatic overwrite | NOT RUN |
| QA-07 | Save draft and proposal, close/reopen, force close and recover | Last confirmed save recoverable; stale proposal rejected | NOT RUN |
| QA-08 | Use mode game, publish and play, manually start BeamNG | No new inference while game detected; no game termination when Garage closes | NOT RUN |
| QA-09 | Compare GPU memory before inference, after idle stop, after forced close | Owned processes exit and VRAM returns near baseline; document tolerances | NOT RUN |
| QA-10 | Test Blender DAE/FBX/OBJ/GLB and livery replacement | Supported assets render; no writes outside intended workspace | NOT RUN |
| QA-11 | Import measured telemetry and compare sessions | Units, extrema, duration and provenance correct | NOT RUN |
| QA-12 | Clean cache with draft, proposal, model and versions present | Only allowlisted conversion cache removed | NOT RUN |
| QA-13 | Offline workspace copy, restore to separate folder | All confirmed work accessible; no original overwritten | NOT RUN |
| QA-14 | Trace writes and registry/service changes, normal and abrupt exit | Document all residuals; no persistent service or startup entries | NOT RUN |
| QA-15 | Install/export actual mod in BeamNG, test handling and return to engineer | Actual game loads mod; no duplicate internal IDs or original game modifications | NOT RUN |
## Release blockers (explicit, not waived)
- First-run verified automatic vendor downloads, file pickers and complete portable distribution flow.
- Actual model performance, long context/agent quality, cross-file semantic correctness and GPU lifecycle (including AMD detection and acceleration).
- Active inference cancellation, strict external-game exclusion and process-tree termination verification.
- Real Blender conversions, complete supported material/livery operations and mod validation, live telemetry capture and immutable session/version association.
- Automated backup/restore, advanced editor proposal persistence, plan and per-project draft persistence, robust crash transaction/recovery and bounded record retention.
- Dependency security review including dev-only advisories and lockfile reproducibility; production npm audit remains required.
- Visual usability/accessibility, real BeamNG launch/Steam support and publication replacement policy.
- No release sign-off until each required acceptance criterion has actual evidence or explicitly approved scope change.
## Test artifact
Use the Windows development artifact from a successful run. Do not install over existing RAVN work. Use a separate test directory. Document actual observed results rather than treating CI success as application validation.
