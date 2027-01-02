# Journal — plan : .claude/plans/v0.23.0/plan.md

Phase 0 : `just ci` → 0 sur `cf3e937` (cf. `phase0_results.md`).
Décision : `serde-saphyr` plutôt que `oneyaml` — 1017 dépendants contre 1, un an d'âge contre trois mois — coût si c'est faux : un second changement de crate, confiné à `src/yaml.rs`.
Décision : le chantier est numéroté v0.23.0 et non v0.22.1 — le texte de `state.yml` et `run.yml` change — coût si c'est faux : un dossier à renommer.
Décision : le mineur du lot chrono (`"0000"` seul → epoch) n'entre pas dans ce plan — autre étage, autre sujet — coût si c'est faux : aucun, il reste ouvert.
Pré-vol : `yaml::from_str` / `yaml::to_string` / `yaml::Error` (étape 2) sont consommés par l'étape 3 — mêmes noms. Les fixtures de l'étape 1 sont lues par les étapes 2 et 3 sans y être modifiées.
Étape 1 : terminée (`just ci` → 0, 200 tests, avec serde_yaml encore en place). Fixtures `state` et `run` générées par serde_yaml 0.9.34 depuis `pinned()` / `pinned_run()`, générateur retiré ensuite.
Étape 1 : Décision : `PartialEq` dérivé sur `RomStateEntry` — le test compare l'état entier plutôt que champ par champ — coût si c'est faux : aucun, le derive ne change aucun comportement.
Étape 1 : Décision : une fixture de plus que le plan, `conf-sources.yml` — `rompom.yml` du dépôt n'a aucune source `folder` — coût si c'est faux : un fichier de test en trop.
