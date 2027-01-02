## Plan : remplacer serde_yaml par serde-saphyr (issue #60, second lot)

**Type :** state
**Étage(s) :** conf | state | pipeline | doc
**Objectif :** sortir `serde_yaml` et `unsafe-libyaml` de l'arbre de dépendances sans qu'aucun fichier existant — configuration, `state.yml`, `run.yml` — cesse de se charger.
**Pourquoi :** `unsafe-libyaml` est signalé non maintenu (RUSTSEC-2024-0449), dépôt archivé. L'exception est acceptée dans `.cargo/audit.toml` avec une sortie suivie dans #60. Le premier lot de #60 (chrono) est livré par la PR #64.
**Architecture :** un module `src/yaml.rs` est le seul endroit qui nomme la crate YAML : `from_str`, `to_string`, et le type d'erreur. Il fixe les deux options dont dépend la compatibilité, de sorte qu'aucun site d'appel ne puisse les oublier. La migration `ia_items` de `conf/update.rs`, qui éditait un `serde_yaml::Value`, passe par `serde_json::Value` avec `preserve_order`.
**Spec :** aucune — ce plan est sa propre spec. Il dérive du spike du 2027-01-02, résumé ci-dessous.

### Ce que le spike a mesuré

Banc jetable comparant `serde_yaml` 0.9.34 et `serde-saphyr` 3.2.0 sur les types copiés de rompom.

| Sonde | Résultat |
|---|---|
| Configuration réelle du mainteneur, 17 systèmes | identique, enum `source` lu sans `singleton_map_recursive` |
| `rompom.yml` du dépôt (`login:` vide) | **échec par défaut** — null refusé pour une `String` ; identique avec `null_as_string: true` |
| Ancien format `ia_items` | toujours détecté |
| `state.yml` écrit par serde_yaml, 29 clés piégeuses | relu, égal, dans les deux sens |
| `run.yml` avec `!Failed 'msg'` | relu, égal |
| Message d'erreur | ligne et colonne présentes ; **par défaut, cinq lignes du fichier sont citées** |
| Mot de passe dans un message | absent avec `with_snippet: false` (deux cas, dont une faute sur `password` même) |
| Type `Value` / `Mapping` | absent de serde-saphyr |

Non mesuré : un vrai `state.yml` de production (aucun sur la machine), et un ancien binaire lisant un `run.yml` au nouveau format.

### Contraintes globales

- `serde-saphyr = "3.2"`, features par défaut. MSRV 1.89 ; la toolchain du devshell est 1.100.1.
- Toute lecture YAML passe par `yaml::from_str`, qui porte `null_as_string: true` et `with_snippet: false`. Aucun appel direct à `serde_saphyr::` hors de `src/yaml.rs`.
- Les credentials ScreenScraper n'atteignent aucun message : `with_snippet: false` n'est pas négociable, et un test le tient.
- Le format de la configuration ne change pas pour l'utilisateur. Aucun champ de `state.yml` ni de `run.yml` n'est ajouté, retiré ou renommé.
- `oneyaml`, proposée en commentaire de #60 par son auteur, est écartée : trois mois d'âge, un propriétaire, un dépendant.
- Fichiers interdits au diff : `CHANGELOG.md`, `CHANGELOG-legacy.md`, `../screenscraper`, `../internetarchive`.

### Review Focus

- Un `state.yml` réel contient une forme que les fixtures n'ont pas (clé ou valeur que saphyr lit autrement) : l'état se charge vide, tout est retéléchargé et chaque `pkgver` est bumpé.
- Un site d'appel contourne `src/yaml.rs` et retrouve les extraits de fichier dans ses erreurs : un mot de passe dans le terminal ou un log.
- `--update-config` réordonne ou perd des clés de la configuration en migrant `ia_items`.
- `preserve_order` est une feature unifiée par Cargo : elle s'applique aussi à `serde_json` dans `screenscraper` et `internetarchive`.
- `run.yml` écrit par la nouvelle version (`Failed: "msg"`) et relu par une ancienne : reprise refusée après un retour arrière.
- Le paquet Nix : `serde-saphyr` et ses dépendances compilent-ils en musl statique, en release.

### Fichiers touchés

- [ ] `src/yaml.rs` (nouveau)
- [ ] `src/main.rs` (`mod yaml`)
- [ ] `src/state.rs`
- [ ] `src/worker/run_state.rs`
- [ ] `src/conf/mod.rs`
- [ ] `src/conf/update.rs`
- [ ] `tests/fixtures/` ou `src/**/fixtures/` — fichiers écrits par serde_yaml
- [ ] `Cargo.toml`, `Cargo.lock`
- [ ] `.cargo/audit.toml`
- [ ] `CLAUDE.md`

### Étapes atomiques

#### Étape 1 : figer ce que serde_yaml écrit

**Description :** avant de changer de parseur, écrire avec le code actuel trois fixtures et les commiter telles quelles : un `state.yml` (clés piégeuses : `yes`, `007.zip`, `~`, deux-points, guillemets, accents, média à `null`, `extra_disc_sha1s` vide et non vide), un `run.yml` portant les cinq `RunStepStatus` dont `Failed` avec et sans message, et une configuration à l'ancien format `ia_items`. Trois tests les relisent et comparent à la valeur Rust attendue ; un quatrième charge `rompom.yml` du dépôt par `include_str!`. Tous passent avec serde_yaml.
**Produit :** `src/fixtures/state-serde_yaml.yml`, `src/fixtures/run-serde_yaml.yml`, `src/fixtures/conf-ia_items.yml` ; les tests `state::tests::reads_a_state_written_by_serde_yaml`, `run_state::tests::reads_a_run_written_by_serde_yaml`, `conf::tests::the_sample_config_loads`, `conf::tests::an_ia_items_config_asks_for_the_update`.
**Consomme :** rien.
**Vérification :** `just ci`
**Commit :** `test(state): pin the YAML files written before the parser change`

#### Étape 2 : `src/yaml.rs`, puis l'état

**Description :** créer `src/yaml.rs` avec `from_str<T>`, `to_string<T>` et `pub type Error`, les deux options fixées. Test écrit d'abord et vu rouge : une erreur sur un document contenant un faux mot de passe ne le cite pas, et porte sa ligne. Basculer `state.rs` (`load`, `to_yaml`) et `worker/run_state.rs` (`save_run_state`, `load_run_state`). `serde_yaml` reste en dépendance pour `conf`.
**Produit :** `yaml::from_str`, `yaml::to_string`, `yaml::Error`.
**Consomme :** les fixtures d'état et de run de l'étape 1, qui doivent passer sans être modifiées.
**Vérification :** `just ci`
**Commit :** `chore(state): read and write state.yml and run.yml with serde-saphyr`

#### Étape 3 : la configuration

**Description :** `conf/mod.rs` — retirer `#[serde(with = "serde_yaml::with::singleton_map_recursive")]`, passer `ParseConfiguration` et `SerializeConfiguration` à `yaml::Error`, charger par `yaml::from_str`. Les trois tests qui construisent une `serde_yaml::Error` la construisent par `yaml::from_str` ; `a_yaml_mistake_points_at_the_line` garde son assertion sur « line ». `conf/update.rs` — la lecture typée passe par `yaml::from_str` ; la migration `ia_items` édite un `serde_json::Value` (feature `preserve_order` ajoutée à `serde_json`) et réécrit par `yaml::to_string`. Test écrit d'abord : la fixture `conf-ia_items.yml` migrée garde l'ordre de ses clés, perd `ia_items`, gagne `source.internet_archive` avec `filter` en liste, et se recharge sans demander de mise à jour. La fonction de migration est extraite en fonction pure (`migrate_ia_items(&str) -> Result<String>`) pour être testable sans fichier ni terminal.
**Produit :** `conf::update::migrate_ia_items`.
**Consomme :** `yaml::from_str`, `yaml::to_string`, `yaml::Error` ; la fixture de configuration de l'étape 1.
**Vérification :** `just ci`
**Commit :** `chore(conf): parse and migrate the configuration with serde-saphyr`

#### Étape 4 : retirer la crate

**Description :** supprimer `serde_yaml` de `Cargo.toml`, l'entrée `RUSTSEC-2024-0449` de `.cargo/audit.toml` (le tableau `ignore` devient vide ; l'en-tête de politique reste). Mettre `CLAUDE.md` à jour : les mentions de `serde_yaml` (arborescence, *Configuration*, *description.xml* n'est pas concerné), une phrase sur `src/yaml.rs` et ses deux options, et le changement de forme de `run.yml`. Vérifier par grep qu'il ne reste aucun `serde_yaml` sous `src/`.
**Produit :** un arbre sans `serde_yaml` ni `unsafe-libyaml`.
**Consomme :** les étapes 2 et 3.
**Vérification :** `just ci`, `just audit`, `just build-static`, `cargo tree -i unsafe-libyaml` en échec.
**Commit :** `chore(deps): drop serde_yaml and unsafe-libyaml`

### Décisions techniques

- **Un module plutôt que des options répétées.** Les deux options sont ce qui sépare « compatible » de « fuite de mot de passe » ; les écrire à six endroits, c'est en oublier un.
- **`serde_json::Value` + `preserve_order` pour la migration.** serde-saphyr n'a pas d'arbre générique. Une migration typée perdrait les champs que rompom ne connaît pas ; `serde_json::Value` les garde, et `preserve_order` garde leur ordre, comme le faisait `serde_yaml::Value`. Les commentaires étaient déjà perdus avant.
- **Le texte écrit change, pas le format.** Guillemets doubles au lieu de simples ; `Failed: "msg"` au lieu de `!Failed 'msg'`. Ce n'est pas une migration : les anciens fichiers se lisent, et `state.yml` se lit dans les deux sens. Seul un retour arrière avec un `run.yml` en cours est exposé — un fichier qui ne vit que le temps d'une interruption.
- **Version : v0.23.0.** Le texte des fichiers écrits change ; c'est plus qu'un correctif.

### Portes de qualité

- [ ] `just ci` passe
- [ ] `just audit` passe avec un tableau `ignore` vide
- [ ] `just build-static` passe
- [ ] Tests ajoutés pour le code pur touché (§4)
- [ ] Doc synchronisée (même commit)
- [ ] Commits atomiques, scope réel, sujets de qualité changelog
- [ ] Branche dédiée ; clôture en présentant les options d'intégration (§3)
- [ ] Relecture de clôture par un contexte frais, constats regradés par effet (§8)
- [ ] Journal tenu ; décisions et mineurs différés répétés dans le message de clôture (§8)
