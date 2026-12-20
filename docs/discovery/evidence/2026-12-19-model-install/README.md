# Model install, 2026-12-19

Raw output of upstream's `make install MODEL=...` in `/Volumes/T7/Projects/references/splash`, run by Claude Code after Travis approved the downloads and named `/Volumes/T7/models` as the location. Nothing here is edited.

- Environment: `HF_HUB_CACHE=/Volumes/T7/models`, `HF_XET_CACHE=/Volumes/T7/models/.xet`, no Hugging Face token (anonymous requests), plugin shim directories off `PATH`.
- Each run has `<name>.log`, `.started`, `.finished` and `.exit`.
- `install.*`: first run of `mlx-community/Qwen4-35B-A3B-4bit`. It stalled at 97% and was stopped by hand (exit 2, `Error 143`). `install-Qwen4-35B-A3B-4bit.retry1.*` finished it (exit 0).
- `install-Qwen4-35B-A3B-6bit.log`: a 6-bit run that stalled at 27% and was stopped by hand; it has no exit file.
- `install-<model>.runN.*`: runs under a watchdog that stopped a run when the cache had not grown for 240 seconds and started the next. Exit 2 marks a run the watchdog stopped. The 6-bit install finished on run 5 and Qwen3.8-27B on run 3.
- Result and sizes: `docs/discovery/verification.md`, "Installed model files".
