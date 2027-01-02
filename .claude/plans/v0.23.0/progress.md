# Journal — plan : .claude/plans/v0.23.0/plan.md

Phase 0 : `just ci` → 0 sur `cf3e937` (cf. `phase0_results.md`).
Décision : `serde-saphyr` plutôt que `oneyaml` — 1017 dépendants contre 1, un an d'âge contre trois mois — coût si c'est faux : un second changement de crate, confiné à `src/yaml.rs`.
Décision : le chantier est numéroté v0.23.0 et non v0.22.1 — le texte de `state.yml` et `run.yml` change — coût si c'est faux : un dossier à renommer.
Décision : le mineur du lot chrono (`"0000"` seul → epoch) n'entre pas dans ce plan — autre étage, autre sujet — coût si c'est faux : aucun, il reste ouvert.
Pré-vol : `yaml::from_str` / `yaml::to_string` / `yaml::Error` (étape 2) sont consommés par l'étape 3 — mêmes noms. Les fixtures de l'étape 1 sont lues par les étapes 2 et 3 sans y être modifiées.
Étape 1 : terminée (`just ci` → 0, 200 tests, avec serde_yaml encore en place). Fixtures `state` et `run` générées par serde_yaml 0.9.34 depuis `pinned()` / `pinned_run()`, générateur retiré ensuite.
Étape 1 : Décision : `PartialEq` dérivé sur `RomStateEntry` — le test compare l'état entier plutôt que champ par champ — coût si c'est faux : aucun, le derive ne change aucun comportement.
Étape 1 : Décision : une fixture de plus que le plan, `conf-sources.yml` — `rompom.yml` du dépôt n'a aucune source `folder` — coût si c'est faux : un fichier de test en trop.
Étape 2 : Décision : deux alias, `yaml::Error` (lecture) et `yaml::WriteError` (écriture), là où le plan n'en nommait qu'un — serde-saphyr a deux types d'erreur distincts — coût si c'est faux : un alias à retirer.
Étape 2 : Décision : `CLAUDE.md` est mis à jour ici et non à l'étape 4 pour ce qui décrit `yaml.rs` — la doc part avec le code qu'elle décrit (§3) — coût si c'est faux : aucun.
Étape 2 : les trois tests de `yaml.rs` vus rouges avec les options par défaut (l'extrait citait le mot de passe ; `login:` vide refusé), verts une fois les deux options posées. Terminée (`just ci` → 0, 203 tests).
Étape 3 : Décision : `yaml::from_str_untyped` en plus de `from_str`, avec `strict_booleans`, `leading_zero_numbers_as_strings` et `allow_numeric_underscores: false` — mesuré au banc : sans elles `007` ressort `7.0` et `yes` ressort `true` après un aller-retour non typé, là où serde_yaml rendait `'007'` et `yes` — coût si c'est faux : une valeur de configuration retypée par `--update-config`. Ces options ne sont pas posées sur `from_str` : elles changeraient la lecture typée (`id: 007`).
Étape 3 : Décision : `shift_remove` et non `remove` pour retirer `ia_items` — avec `preserve_order`, `remove` réordonne les clés du système. L'ancien code, via `serde_yaml::Mapping::remove`, les réordonnait déjà ; c'est donc un léger mieux, pas une régression — coût si c'est faux : aucun.
Étape 3 : Décision : `ParseConfiguration.source` est boxé — clippy `result_large_err`, l'erreur saphyr fait plus de 136 octets — coût si c'est faux : aucun.
Étape 3 : écart au §4 déclaré : `an_untyped_read_keeps_the_spelling_of_strings` n'a pas été vu rouge dans rompom ; le comportement sans options a été observé dans le banc jetable (`007` → `7.0`).
Étape 3 : constat hérité, non corrigé : un champ laissé vide (`login:`) ressort `login: null` après la migration, puis se relit comme la chaîne "null". serde_yaml faisait exactement pareil (mesuré). Mineur différé.
Étape 3 : terminée (`just ci` → 0, 208 tests). `serde_yaml` n'est plus référencé sous `src/` ; cargo le signale inutilisé, retrait à l'étape 4.
Étape 4 : terminée (`just ci` → 0, 208 tests ; `just audit` → 0 avec `ignore = []` ; `just build-static` → 0 ; `cargo tree -i unsafe-libyaml` et `-i serde_yaml` : aucun paquet). `TODO.md` : la mention « Remplacer serde_yaml » est retirée de la roadmap.
