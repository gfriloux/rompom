# Journal — plan : .claude/plans/v0.23.0/plan.md

Phase 0 : `just ci` → 0 sur `cf3e937` (cf. `phase0_results.md`).
Décision : `serde-saphyr` plutôt que `oneyaml` — 1017 dépendants contre 1, un an d'âge contre trois mois — coût si c'est faux : un second changement de crate, confiné à `src/yaml.rs`.
Décision : le chantier est numéroté v0.23.0 et non v0.22.1 — le texte de `state.yml` et `run.yml` change — coût si c'est faux : un dossier à renommer.
Décision : le mineur du lot chrono (`"0000"` seul → epoch) n'entre pas dans ce plan — autre étage, autre sujet — coût si c'est faux : aucun, il reste ouvert.
