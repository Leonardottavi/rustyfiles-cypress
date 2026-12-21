# Prompts

None. rustyfiles has no feature that calls a language model, so there is no
prompt, contract or registry to keep here. Owner: `root`.

Searched on 2026-12-21 for the names of common model providers and runtimes
(OpenAI, Anthropic, Ollama, ChatGPT, Gemini, Copilot, ONNX, "LLM") in `crates/`,
`macos/`, `scripts/`, `tools/`, `fuzz/`, `packaging/`, `.github/`, `Cargo.toml`
and `addons.json`, and for most of them in both main lockfiles. Every hit
in code names another program: a hotkey conflict message
(`crates/rf-app/src/settings_view.rs:1761` and its English pair), Dock code and
tests about app identity (`crates/rf-win/src/dock/`), and a comment about a
third-party menu command (`crates/rf-win/src/sta.rs:178`).

Two things that are not prompts:

- Text recognition in snips uses Windows' own OCR on the PC
  (`crates/rf-win/src/ocr.rs`).
- Instructions for AI coding tools are development rules: `AGENTS.md` and this
  graph.

If a model-backed feature arrives, add `prompt-registry.md` and one contract per
prompt from `templates/prompt-contract.template.md`.
