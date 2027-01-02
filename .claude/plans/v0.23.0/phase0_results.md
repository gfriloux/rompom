# Phase 0 — v0.23.0

2027-01-02, branche `chore/replace-serde-yaml` partie de `master` à `cf3e937`.

- `nix develop --command just ci` → code de sortie **0**.
- Working tree : propre, hors `design/diagrams/` non suivi, qui n'appartient pas à ce chantier.
- `cargo tree -i unsafe-libyaml` : `unsafe-libyaml <- serde_yaml <- rompom`. Dépendance directe, aucune lib voisine concernée.
- `serde_yaml` sous `src/` : 28 références dans 4 fichiers — `state.rs`, `worker/run_state.rs`, `conf/mod.rs`, `conf/update.rs`.
- `serde_json` est déjà une dépendance directe (1.0.149 déclaré), sans `preserve_order`.
- Toolchain : rustc 1.100.1 ; serde-saphyr 3.2.0 demande 1.89.
