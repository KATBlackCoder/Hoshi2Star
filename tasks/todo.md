# Tasks — Hoshi2Star

Plans actifs et non démarrés seulement. Plans terminés ou abandonnés : [tasks/archive/](archive/README.md), texte inchangé.

| Quoi | État |
|---|---|
| **Plan WB — page dans le navigateur** : `docs/plans/2026-12-25-page-navigateur.md` | Actif, lot 0 fusionné (PR #52), lot 1 fusionné (PR #53) ; lot 1b (tableau, WB-11) fusionné (PR #54) et essayé ; lot 1c (exporter depuis la page, WB-12, et numéro de page, WB-13) fusionné (PR #55), à essayer ; lot 2 (Noms, WB-9) fusionné (PR #56), à essayer ; lots 3 (à chacun son rôle, WB-14 à WB-17) et 4 (page plus claire, WB-18 à WB-23) fusionnés (PR #58), à essayer ; reste l'essai par l'utilisateur (WB-10) ; remplace CL-11 et CL-12 |
| **Plan GJ — gros jeux et pauses** (plus bas) | Fusionné (PR #57), à essayer |
| Plan CL — terminal principal | CL-10 (essai sur un vrai jeu) reste à finir |
| Lots R3 à R10, retours sportsfan30, recommandations concurrents, études REA | Non démarrés |
| Restes des plans archivés, Backlog | À planifier |

## Plan — GJ : gros jeux et pauses (2026-12-25, Claude) — demandé par l'utilisateur le 2026-12-25, fusionné le même jour (PR #57, `953d0d0`)

**Idée de l'utilisateur :** « traduire une certaine quantité, prendre une pause, puis continuer ainsi de suite », pour tenir même au-delà de 100 000 lignes.
Constat, lu dans le code : la traduction le fait déjà (lots enregistrés un par un, pause de 3 min toutes les 20 min, `CooldownState`). Le contrôle avant l'export, non.

- [x] **GJ-1. Contrôler par paquets.** `core/terminology/resolver.rs` (`project_for_segments`, `load_variants`, et la requête des indices) passe un paramètre SQL par ligne ou par terme ; SQLite en
      accepte 32 766. `qa`, l'export et « À corriger » échouent alors avec `too many SQL variables`. Vérifier toutes les autres listes `IN (…)` (`core/tm.rs`, `core/terminology/renamed.rs`,
      `commands/translate.rs`…). Même résultat qu'avant sur un petit jeu. Aucune pause : le contrôle prend quelques secondes. Essai avec 100 000 lignes, du contrôle jusqu'au zip.
- [x] **GJ-2. Ligne corrigée pendant un export lancé ailleurs.** `core/segments.rs::update_segments_core` accepte une ligne déjà traduite quand le projet est occupé : corrigée après le contrôle de
      l'export, elle peut entrer dans le zip sans être contrôlée. À reproduire par un test d'abord. Corriger une ligne pendant une traduction reste permis (CL-D9).
- [x] **GJ-3. La pause dans le menu.** « Réglages » : Normal (3 min toutes les 20 min, comme maintenant), Doux (5 min toutes les 10 min), Sans pause (serveur loué). Mêmes réglages
      `rest_every_mins` et `rest_mins` que l'app et les commandes ; une valeur différente, choisie ailleurs, est montrée telle quelle et gardée. La pause reste comptée en temps, pas en
      lignes : la machine chauffe selon la durée.

Codé le 2026-12-25 dans le cloud, relu et fusionné ; mesures et écarts : `docs/journal/2026-12-25-gj-gros-jeux-pauses.md`. Noté, pas corrigé (demande un index, donc une migration) :
à 100 000 lignes, le programme ajoute environ 50 ms par ligne traduite (`llm/pipeline.rs` : réparation des noms identiques, et recherche du même nom ailleurs, relisent tout le jeu).

## Plan — CL : le terminal comme outil principal, l'app comme écran simple et facultatif (2026-12-24, Claude) — PLAN VALIDÉ par l'utilisateur le 2026-12-24 (révision v3, CL-D1 à CL-D19) ; phase 1 (CL-0 à CL-3) fusionnée le 2026-12-24 (PR #45, `cb8759f`) et essayée dans l'app le même jour ; phase 2 (CLI, CL-4 à CL-9) relue et fusionnée le 2026-12-24 (PR #46, `6ce42a5`), pas encore essayée sur un vrai jeu ; prochaine étape : CL-10

**Objectif (utilisateur, 2026-12-24).** Le terminal devient l'outil principal : ouvrir un jeu, régler, préparer le
glossaire, traduire, corriger, contrôler, exporter. Il est agréable à lire. Une IA (Claude Code, Codex) peut s'en servir
aussi. Le modèle tourne sur le PC (Ollama, LM Studio), sur un pod RunPod ou derrière une API. L'app reste, en plus
simple : voir les textes, traduire à la main, gérer le glossaire, régler. On peut l'ouvrir et la fermer pendant que le
terminal travaille, sans rien interrompre.

**Règle.** Tout ce que fait l'app, le CLI sait le faire. Rien n'est retiré de l'app avant que le CLI sache le faire et
que l'essai réel l'ait montré.

Légende : [F] vérifié dans le code ou la documentation, [H] hypothèse, [?] inconnu.

### Constats

**Tauri**
- [F] `tauri-plugin-cli` lit les arguments dans le `setup` de l'app : il ne sépare pas le moteur de Tauri et ne supprime
  pas la fenêtre. Sous Windows, une app de production n'écrit pas dans la console appelante par défaut
  (`tauri-docs`, `plugin/cli.mdx`, lu le 2026-12-24).
- [F] `tauri-cli` met dans l'installateur tout binaire de `src/bin` ou `[[bin]]`, sauf si ses `required-features` sont
  absentes (`get_binaries`, `crates/tauri-cli/src/interface/rust.rs`).

**Moteur (lu sur `1f2b841`, relu en CL-0 sur `05873fd`, après la v0.5.0)** — repères par nom de fonction.
- [F] Les commandes prennent `tauri::State<AppState>`, qu'on ne peut pas construire hors de Tauri. `AppState::new` ne
  demande que la base et un dossier. Depuis le découpage DD, `write_export`, `resync::resync`, `text_fit::support` et
  `start_terminology_scan_with_app` prennent déjà `&AppState` : leur cœur n'est plus à extraire.
- [F] `translate_all_segments` lance un `tokio::spawn` et rend la main aussitôt : résultat et erreurs ne sortent que par
  des événements. Le repos automatique (`CooldownState`) ne marche qu'avec un `AppHandle`.
- [F] **Le refus d'exporter un projet incomplet n'existe que dans l'interface** (`useAppHandlers.ts`, `handleExportAll`).
  `export_project` ne refuse que les erreurs QA critiques. Un CLI naïf contournerait la règle de l'utilisateur
  (leçon du 2026-10-27 : tout doit être traduit pour exporter).
- [F] Un projet restauré garde ses langues et ignore sans le dire celles demandées (`open_project`).
- [F] Une copie de jeu avec `.hoshi2star.json` rouvre l'original et exporterait dedans (leçon du 2026-10-25).
- [F] L'ajustement du texte aux fenêtres est désactivé par défaut, et les textes optionnels MV/MZ (`plugins.js`, note tags)
  sont seulement proposés après l'ouverture (`TextFitSettings::default`, `applyPostOpenCoverage`).
- [F] `effective_batch_size` plafonne à 8 (`eco`) ou 20 (`balanced`). Les dialogues partent par 8 au plus et les branches
  par 10 (`translate_batch`).
- [F] `update_segment` met le statut `translated` même si la QA est critique : c'est l'audit d'export qui bloque.
- [F] Le code n'installe aucun journal : les `log::warn!` ne s'affichent nulle part aujourd'hui.

**Réglages**
- [F] Ils sont dans `settings.json` (plugin-store), dans le dossier de données de l'app : `provider_id`, `provider_url`,
  `provider_model`, `batch_size`, `resource_profile`, `language`, `default_source_lang`, `default_target_lang`, `theme`,
  `developer_tools`. Repli sur les anciennes clés `ollama_url` et `ollama_model`. La clé API n'est jamais écrite.
- [F] Les pauses (20 min de travail, 3 min de repos) ne sont pas enregistrées : `TranslateAllDialog.tsx` les redemande.
- [F] Le plugin garde le fichier en mémoire et ignore les options d'un `load` suivant. Une app ouverte ne verrait donc
  pas un réglage changé par le CLI, et l'écraserait en enregistrant. `reload()` existe, mais `store:allow-reload` n'est
  pas dans `capabilities/default.json`.
- [F] Le préréglage `ollama` change la requête (`reasoning_effort`, sortie structurée, modèle vérifié) : une adresse seule
  ne suffit pas.

**Glossaire**
- [F] Les fonctions de `core/terminology/repository.rs`, `scan_project` et `translate_selected` prennent la base et un
  récepteur facultatif : elles s'appellent déjà sans Tauri.
- [F] Un terme agit dès qu'il est actif et a une traduction : il n'y a pas d'étape de validation (`resolve_for_request`).
  Une mauvaise traduction automatique d'un nom se propage donc partout. Il faut relire les noms avant de lancer le jeu.
- [F] Un terme n'est transmis au modèle que pour les segments où il a une occurrence enregistrée
  (`terminology_occurrences`). [F] **Corrigé en CL-6.** Un nouveau scan ne suffit pas à faire agir un terme
  ajouté à la main : `scan_pages` saute les segments déjà lus, et l'analyseur ne reconnaît pas un nom en plusieurs mots.
  `core/terminology/manual.rs::index_entries` rattache le terme aux lignes qui le contiennent ; le CLI l'appelle après
  `add`, `edit` et `scan`. L'app ne l'appelle pas : un terme ajouté dans l'app agit après `glossary scan` du CLI.
- [F] `translation_permit` ne protège qu'à l'intérieur d'un processus.

**App et CLI ensemble**
- [F] `translation_cancel` ne vaut que dans un processus : rien n'empêche l'app et un CLI de traduire le même projet.
- [F] La base est en `journal_mode=delete`, avec 5 s d'attente si elle est occupée (défaut sqlx 0.8).
- [F] La grille et la recherche se mettent à jour avec `h2s://llm/segments-updated` ; `invalidateSegmentViews` ne recharge
  pas la grille. Chaque écriture du pipeline met `updated_at` à l'heure courante, à la seconde près.
- [F] **Corrigé en CL-0.** Une base plus récente n'est pas toujours refusée : `db::pool::init` l'accepte exprès quand son
  schéma reste compatible (`validate_patch_schema`, test `test_newer_compatible_database_is_preserved`). Elle n'est
  refusée que s'il manque une table ou une colonne, avec un message technique en anglais.
- [F] `wolf_unpack_running` ne vaut aussi que dans un processus (`commands/wolf_unpack.rs`, nouveau depuis le plan). Deux
  déchiffrements lancés par l'app et le CLI partageraient `<données>/unwolf/UberWolfConfig.json` et pourraient déplacer
  les mêmes archives. Aucun projet n'existe encore à ce moment : le verrou par projet ne peut pas le couvrir.
- [F] `extract_wolf_speakers` écrit aussi des occurrences de termes. L'interface ne l'appelle pas aujourd'hui.
- [F] Le code ne copie jamais le fichier de base lui-même : seuls des packs `.h2s` sont sauvegardés avant un import.

**Affichage**
- [F] `indicatif` écrit sur stderr et se cache entièrement hors d'un terminal (documentation lue le 2026-12-24).
- [F] **Vérifié en CL-7** (documentation et sources de `console` 0.16.8, `indicatif` 0.18.6, `dialoguer` 0.12.1, lues le
  2026-12-24). `console` gère les couleurs par flux et la largeur des caractères japonais ; `dialoguer` fournit le menu.
  Mais `CLICOLOR_FORCE` y passe devant `NO_COLOR` : le CLI fait donc passer `NO_COLOR` d'abord (`cli/output.rs`).

**RunPod** (docs.runpod.io, « Expose ports », lu le 2026-12-24)
- [F] Le proxy HTTP coupe toute réponse de plus de 100 s (erreur 524) et n'ajoute aucune authentification.
- [F] L'app attend 180 s et classe 524 comme panne passagère : même lot renvoyé, puis arrêt du run.

### Décisions (validées le 2026-12-24 ; CL-D18 à reconfirmer après l'essai réel)

- **CL-D1. Programme séparé** `hoshi2star-cli`, avec `clap`, pas `tauri-plugin-cli`.
- **CL-D2. Terminal principal, app facultative.** Quatre phases : moteur, CLI complet, essai réel, app allégée. L'app
  actuelle reste entière jusqu'à la quatrième. D'ici là, on n'y ajoute que les protections de CL-3 et des corrections de bugs.
- **CL-D3. Deux affichages.** Par défaut, une sortie lisible et colorée. Avec `--json`, un seul objet JSON sur stdout pour
  une IA. Les codes de sortie sont les mêmes.
- **CL-D4. Export** : refus si un segment est non traduit, si une erreur QA est critique ou si l'intégrité échoue. Aucune
  option pour contourner. Le contrôle va dans le cœur appelé par le CLI. La commande Tauri ne change pas : des tests e2e
  exportent un projet partiel.
- **CL-D5. Réglages communs** : le même `settings.json`, avec deux clés en plus pour les pauses. Priorité : option de la
  commande, puis fichier, puis valeur par défaut. `--url` seul est refusé s'il n'est pas accompagné de `--provider`.
- **CL-D6. Clé API** : variable `HOSHI2STAR_API_KEY` seulement. Jamais en argument, ni affichée, ni écrite. `config` la refuse.
- **CL-D7. Glossaire dans le premier CLI** : trouver, lister, ajouter, modifier, archiver, traduire les termes. `translate`
  avertit si le glossaire n'a jamais été préparé, sans bloquer.
- **CL-D8. Verrou par projet** entre app et CLI. Pris pour traduire (segments et termes), scanner les termes, exporter
  avec le CLI, et pour ce qui remplace ou supprime des segments : `delete_project`, `resync_project` (application),
  `apply_h2s_import`, `set_text_categories`, `strip_font_prefixes`.
- **CL-D9. Correction pendant un run** : une ligne déjà traduite peut être corrigée, dans l'app comme avec `set`. Une ligne
  en attente est refusée tant que le projet est verrouillé, car le run l'écraserait. Le refus est dans
  `update_segment_core`, pas seulement à l'écran.
- **CL-D10. Base en mode WAL**, pour que l'app lise pendant que le CLI écrit. Conséquence : une sauvegarde à la main doit
  copier aussi `hoshi2star.db-wal` et `-shm`, ou se faire app et CLI fermés.
- **CL-D11. Suivi en direct** : l'app montre l'avancement du CLI, met la grille à jour et propose « Arrêter ». Le CLI
  continue si l'app se ferme.
- **CL-D12. Erreur 524** : le lot est découpé au lieu d'arrêter le run, et la taille qui passe est retenue.
- **CL-D13. Options du jeu** : `open` et `status` disent ce qui est disponible et désactivé. Rien n'est activé sans demande.
  `export` avertit si l'ajustement est disponible mais désactivé.
- **CL-D14. Pauses** : 20 min / 3 min par défaut, pour ménager le PC. `--rest 0` sur un pod, où une pause se paie.
- **CL-D15. Pods hors du CLI** : le CLI reçoit une adresse. L'IA crée, arrête ou supprime le pod avec les outils RunPod,
  après accord de l'utilisateur sur le prix.
- **CL-D16. Pas d'interface plein écran dans le terminal** (panneaux, édition) : l'app sert à lire et corriger.
- **CL-D17. Livraison** : workflow GitHub manuel qui produit le programme Linux. Rien dans l'installateur.
- **CL-D18. App allégée** : la traduction de tout le jeu et l'export quittent l'écran principal en phase 4. **Cela
  touche les autres utilisateurs de l'app**, qui devront passer par le terminal. À reconfirmer après l'essai réel.
  **Remplacé le 2026-12-25** par le plan WB (WB-D7, ADR-012) : l'app n'est pas allégée, elle ne bouge plus.
- **CL-D19. Une phrase suffit à une IA** : « ce jeu est en japonais, mets-le en anglais avec Ollama (ou RunPod) ». L'IA
  règle et lance avec le CLI, en suivant un mode d'emploi du dépôt lu par Claude et Codex (parcours ci-dessous).

### Parcours avec une IA

1. `open <dossier> --from ja --to en` : l'IA vérifie le moteur, les langues et les options signalées.
2. Serveur : Ollama local, ou pod créé avec les outils RunPod **après accord sur le prix**.
3. `models` : le serveur répond et le modèle voulu est présent. Télécharger un modèle demande l'accord de l'utilisateur.
4. `config set` : serveur, modèle, lot et pauses. L'app lit le même fichier et montre donc les mêmes réglages.
5. `glossary scan`, puis `glossary translate`, puis relecture des noms.
6. `translate --limit 20` : l'IA montre l'échantillon, la durée et, sur un pod, le coût estimé. L'utilisateur donne son accord.
7. `translate`, puis `qa`, `export`. L'IA ne corrige pas les lignes (utilisateur, 2026-12-24 : trop de tokens) ; il le fait dans l'app. L'IA rend le chemin du zip et ce qui reste à revoir.
8. Pod : arrêt ou suppression au choix de l'utilisateur, puis liste de ce qui reste facturé.

- Clé d'un pod ou d'une API : l'utilisateur la met lui-même dans `HOSHI2STAR_API_KEY`, jamais dans la conversation. Avec
  un tunnel SSH vers le pod, aucune clé n'est nécessaire.
- Un run long est lancé en arrière-plan ou dans un terminal ouvert par l'utilisateur. S'il est coupé, relancer reprend le reste.

### Interface du CLI

```text
hoshi2star-cli                            menu simple (projet, puis action)
hoshi2star-cli list
hoshi2star-cli open <dossier> [--from ja] [--to fr] [--unpack]
hoshi2star-cli status <projet>
hoshi2star-cli config [show | set <clé> <valeur>]
hoshi2star-cli models [--provider …] [--url <adresse>]
hoshi2star-cli options <projet> [--text-fit on|off] [--enable <catégorie>]... [--disable <catégorie>]... [--accept-consequences]
hoshi2star-cli glossary scan|list|add|edit|archive|translate <projet> ...
hoshi2star-cli translate <projet> [--provider ollama|lmstudio|openai|huggingface|custom] [--url <adresse>] [--model <modèle>]
                                  [--batch-size N] [--profile eco|balanced|fast] [--limit N] [--rest-every MIN] [--rest MIN]
hoshi2star-cli segments <projet> [--status untranslated|translated|needs_review|reviewed] [--critical] [--search <texte>] [--limit N] [--offset N]
hoshi2star-cli set <projet>               (JSON sur stdin : [{"id": "…", "target": "…"}])
hoshi2star-cli qa <projet>
hoshi2star-cli export <projet>
Options communes : --json   --data-dir <dossier>   --no-color
```

- `<projet>` : identifiant, début d'identifiant ou nom. Plusieurs correspondances : erreur 2 avec la liste.
- `translate <projet>` suffit une fois `config` rempli. Le serveur, le modèle et le lot utilisés sont affichés au départ.
  Ollama sur un pod = `ollama`, vLLM = `custom`.
- `--limit N` : traduit N segments en attente, pour juger qualité, durée et coût avant le jeu entier.
- `--batch-size` au-dessus du plafond du profil : erreur 2 avec l'explication, pas de réduction silencieuse.
- `set` lit stdin, car `\C[1]`, guillemets et retours à la ligne seraient abîmés par le shell. Il refuse un segment d'un
  autre projet, vérifie tout avant la première écriture et rend le résultat QA de chaque ligne.
- **Menu** : seulement sans argument et dans un vrai terminal. Sinon, aide et code 2. Aucune question avec `--json`.
- **Codes de sortie** : 0 réussi ; 1 erreur ; 2 arguments invalides ; 3 traduction finie avec segments en échec ou à
  revoir ; 4 export refusé ; 5 serveur du modèle injoignable ; 6 projet occupé ; 130 interrompu. `qa` rend 0 même avec des
  erreurs : elles sont dans le résultat.
- **Arrêt** (Ctrl+C, SIGTERM, terminal fermé, bouton de l'app) : le lot en cours est enregistré, puis arrêt. Cela peut
  attendre la fin de la requête en cours, jusqu'à 180 s par essai. Un second Ctrl+C coupe tout de suite, sans ce lot.
  Relancer reprend le reste.

**Affichage d'un run** (chiffres inventés)

```text
  ★ Hoshi2Star   とのかじ · Wolf RPG · ja → fr

  Traduction     ━━━━━━━━━━━━━━━━────────────────  50 %
  Lignes         4 000 / 8 000
  Fichier        CommonEvent.dat
  Modèle         gemma4:e4b (local)
  Temps restant  environ 1 h 10

  ✓ 3 962 traduites    ! 31 à revoir    ✗ 7 en échec

  Ctrl+C : arrêter proprement
```

- Vert réussi, jaune à revoir, rouge échec, **toujours avec un symbole ou un mot** : lisible sans couleur.
- Chaque commande finit par la prochaine commande utile. Chaque erreur dit quoi faire.
- Hors d'un terminal : pas de barre ni de couleur, une ligne d'avancement de temps en temps sur stderr.
- Langue : le réglage `language` (fr ou en). Les clés JSON et les codes d'erreur ne sont pas traduits.

### Modifications du code existant

| Fichier | Changement | Effet dans l'app | Phase |
|---|---|---|---|
| `Cargo.toml` | `default-run`, `[[bin]]` avec `required-features = ["cli"]`, dépendances du CLI optionnelles | Aucun | 1-2 |
| `llm/pipeline.rs`, `llm/progress.rs` | `AppHandle` remplacé par un récepteur d'événements | Aucun : mêmes noms et contenus | 1 |
| `commands/translate.rs` | Cœur attendu, sans Tauri ; la commande garde son `spawn` | Aucun | 1 |
| `commands/{project,export,coverage,text_fit}.rs` | Cœur prenant `&AppState` | Aucun | 1 |
| `core/project_lock.rs` et commandes de CL-D8 | Verrou | Refus si le projet est occupé | 1 |
| `update_segment` | Refus d'une ligne en attente pendant un run (CL-D9) | Message | 1 |
| `db/pool.rs` | Mode WAL ; erreur claire si la base est plus récente | Fichiers `-wal` et `-shm` | 1 |
| `src/stores/settings.ts`, `capabilities/default.json` | `reload()` avant lecture et avant enregistrement ; `store:allow-reload` ; clés des pauses | Pauses mémorisées | 1 |
| `llm/provider.rs`, `llm/split.rs` | 524 découpe le lot (CL-D12) | Moins d'arrêts avec un pod | 2 |
| `src/bin/hoshi2star-cli.rs`, `src/cli/`, `core/{settings,run_status}.rs` | Nouveaux | Aucun | 2 |
| Écrans React, `src/i18n` | App allégée, suivi en direct | Visible | 4 |

### Étapes

Chaque étape = un commit relisible, test d'abord (rouge, puis vert). **Aucune compilation sur le PC** : session cloud.
Gate : `cargo fmt --check`, `clippy -D warnings`, `cargo test`, **puis clippy et tests avec `--features cli`** (sinon le
CLI n'est jamais compilé), `pnpm typecheck`, `pnpm lint`, `pnpm test`. Chaque phase est fusionnée à part.

- [x] **CL-0 — Préparation.** Constats relus sur `05873fd` le 2026-12-24. Un constat était faux (base plus récente),
  deux manquaient (`unpack_wolf_game`, `extract_wolf_speakers`). Aucune décision CL-D1 à CL-D19 n'est remise en cause.
  Référence avant tout changement : `cargo test` 827 réussis, 0 échec, 12 ignorés.

**Phase 1 — Le moteur, sans changement visible, sauf les protections**
- [x] **CL-1 — Événements sans Tauri.** Fait le 2026-12-24 (`38c265d`). `AppRunEvents` est dans `commands/run_events.rs`.
  - `llm/progress.rs` : `enum RunEvent` (Started, Progress, SegmentsUpdated, Metrics, PipelineMetrics, Cooling,
    Completed, Error) et `trait RunEvents: Send + Sync { fn emit(&self, event: RunEvent); }`.
  - `Option<&tauri::AppHandle>` devient `Option<&dyn RunEvents>` : les appels `run_inner(…, None, …)` compilent sans
    changement. L'implémentation pour l'app vit dans `commands/`. Adapter aussi `emit_run_error` et `emit_health_error`.
  - Tests : `run_event_names_and_payloads_are_unchanged` (chaque `h2s://llm/*` comparé à son JSON actuel) ;
    `run_emits_events_in_order` ; `cooldown_runs_without_tauri`.
- [x] **CL-2 — Cœurs sans `State`.** Fait le 2026-12-24 (`78df02c`).
  - `open_project_core`, `export_project_core`, `preflight_export_core`, `update_segment_core`, `list_projects_core`,
    `scan_text_coverage_core`, `set_text_categories_core`, `get_text_fit_core`, `set_text_fit_core`, tous avec `&AppState`.
    `fetch_project_stats` devient `pub(crate)`.
  - `translate_all_core(&AppState, project_id, config, cooldown, limit, &dyn RunEvents) -> Result<RunSummary, PipelineError>`,
    attendu jusqu'au bout. `limit: None` depuis l'app. Avec `limit`, le total annoncé est le nombre limité, et
    `translation_secs` n'est pas écrit pour un fichier traduit en partie.
  - Échec du contrôle de départ : `ProviderUnavailable { message: "<url> : <erreur>", processed: 0 }`, qui donne le même
    événement qu'aujourd'hui.
  - Les tests e2e existants passent sans modification : c'est la preuve que l'app ne change pas.
  - Tests : `translate_all_core_returns_the_summary` ; `limit_translates_only_n_segments` ;
    `cancelled_run_resumes_without_retranslating` (serveur `httpmock`).
- [x] **CL-3 — Partager sans se gêner.** À livrer avant le CLI, car l'app actuelle et lui vivront côte à côte.
  Fait le 2026-12-24 (`b0f2a2c` base, `6027abd` verrous, `3f1c059` interface). À savoir pour la phase 2 :
  - `export_project_core` ne prend **pas** le verrou : `export` du CLI doit le prendre lui-même (CL-D8) ;
  - `translate_all_core` le prend lui-même : ne pas le prendre avant, le CLI se refuserait lui-même ;
  - une transaction qui lit puis écrit s'ouvre par `db::pool::begin_write`, sinon elle échoue en WAL (code 517) ;
  - un identifiant qui n'est pas un UUID donne un nom de verrou haché, au lieu d'un refus ;
  - `core/settings.rs` devra garder les clés inconnues et écrire l'adresse, le modèle et le préréglage ensemble ;
  - clés des pauses : `rest_every_mins` (20) et `rest_mins` (3, 0 = aucune pause).
  - `core/project_lock.rs` : `ProjectLock::acquire(data_dir, project_id) -> Result<ProjectLock, LockError>`, avec
    `std::fs::File::try_lock` sur `<data_dir>/locks/<project_id>.lock`. Le système le libère si le programme plante.
    Vérifier l'identifiant avec `originals::is_project_id` avant de construire le chemin.
  - Pour traduire : verrou pris avant `translation_cancel.store(false)` et gardé dans la tâche lancée. Une commande qui en
    appelle une autre ne le prend qu'une fois : le même processus se bloquerait lui-même.
  - Savoir si un projet est occupé demande d'essayer le verrou un instant : `acquire` réessaie donc pendant 1 s avant de
    répondre `project_busy`. Message en fr et en en.
  - `update_segment_core` : refus `segment_pending_in_run` si le projet est verrouillé et le segment en attente, selon la
    règle du run lui-même (`RESUMABLE_SEGMENT`), pas seulement le statut `untranslated`.
  - `db/pool.rs` : WAL, et message « mets à jour l'app et le CLI ensemble » quand la base est plus récente **et
    incompatible**. Une base plus récente mais compatible reste acceptée (comportement testé, constat corrigé en CL-0).
  - `unpack_wolf_game` : verrou à part, un seul pour tout le dossier de données (`locks/wolf-unpack.lock`), avec le message
    existant `wolf_unpack_busy`. `open --unpack` (CL-4) devra prendre le même. `extract_wolf_speakers` prend le verrou du
    projet, comme le scan des termes.
  - `settings.ts` : `reload()` avant chaque lecture et avant chaque enregistrement, sans écraser une clé modifiée ailleurs.
  - Tests : `second_lock_is_refused` ; `lock_is_released_on_drop` ; `other_project_is_not_blocked` ;
    `short_probe_does_not_refuse_a_starting_run` ; `pending_segment_edit_is_refused_during_a_run` ;
    `translated_segment_edit_is_allowed_during_a_run` ; `reader_is_not_blocked_by_a_writer` ;
    `newer_database_gives_a_clear_error` ; Vitest : messages, réglage externe conservé.

**Phase 2 — Le CLI complet**
- [x] **CL-4 — Base du CLI** : `list`, `open`, `status`, `config`, `models`, `translate`, `qa`, `export`. Fait le
  2026-12-24. Contrôles de l'ouverture dans `open_project_strict`, de l'export dans `export_complete_project_core`.
  - `models` : réutilise le cœur de `get_provider_models` ; code 5 si le serveur ne répond pas.
  - `src/bin/hoshi2star-cli.rs` minimal ; `src/cli/{mod,args,output}.rs` derrière `#[cfg(feature = "cli")]`.
    `[[test]] name = "cli"` avec `required-features = ["cli"]`, sinon le gate normal échoue.
  - Dossier de données : `dirs::data_dir()` + `com.blackat.hoshi2star`. Test : identifiant égal à celui de `tauri.conf.json`.
  - `core/settings.rs` : mêmes clés, même repli et mêmes valeurs par défaut que `settings.ts`. Écriture dans un fichier
    temporaire puis renommage ; les clés inconnues sont gardées.
  - `open` : chemin rendu absolu ; erreur si le projet restauré a d'autres langues ou un autre `game_path`, comparé après
    `canonicalize`. Ces contrôles se font **avant** l'appel, car la restauration met à jour le manifeste.
  - `open` sur un jeu Wolf empaqueté : renvoie `wolf_packed` et la marche à suivre. Extraction seulement avec
    `--unpack`, par la fonction existante `engines/wolf/unpack.rs::unpack_game` (ADR-010).
  - `export` : verrou, compteur `untranslated_count` à 0, puis `export_project_core`. Rend le chemin du zip et les
    avertissements de `preflight_export_core`.
  - `core/run_status.rs` : pendant un run, écrit `<data_dir>/runs/<project_id>.json` (`run_id`, traité, total, fichier,
    modèle, état), par fichier temporaire puis renommage, une fois par seconde au plus. Lit une demande d'arrêt qui
    porte le même `run_id` : une vieille demande n'arrête pas le run suivant.
  - Tests (`tests/cli.rs`, avec `--data-dir` temporaire, jamais la vraie base) : `open_translate_qa_export_round_trip` ;
    `export_refuses_untranslated_segments` ; `export_refuses_critical_qa` ; `open_refuses_language_mismatch` ;
    `open_refuses_a_copied_game` ; `relative_path_is_stored_absolute` ; `json_stdout_is_one_object` ;
    `api_key_never_appears_in_output` ; `config_refuses_the_api_key` ; `config_keeps_unknown_keys` ;
    `flag_overrides_settings` ; `url_without_provider_is_refused` ; `ambiguous_project_name_exits_2` ;
    `batch_size_above_the_profile_cap_is_refused` ; `busy_project_exits_6` ; `provider_down_exits_5` ;
    `sigterm_and_sighup_keep_the_finished_batches` ; `stale_stop_request_is_ignored`.
- [x] **CL-5 — Corriger et régler** : `segments`, `set`, `options`.
  - Tests : `critical_segment_can_be_fixed_then_exported` ; `set_keeps_escape_codes_and_newlines` ;
    `set_refuses_a_segment_of_another_project` ; `set_is_all_or_nothing_on_invalid_input` ; `text_fit_can_be_enabled` ;
    `open_reports_disabled_options`.
- [x] **CL-6 — Glossaire** : `scan`, `list`, `add`, `edit`, `archive`, `translate`, avec les fonctions existantes.
  - Hypothèse sur les termes ajoutés à la main : fausse, voir plus haut. `add` et `edit` rattachent le terme eux-mêmes.
  - Wolf RPG n'a pas d'analyse des termes : `scan` y trouve les personnages qui parlent (`extract_wolf_speakers`).
  - `glossary translate` finit par : relis les noms avec `glossary list`, puis lance `translate`.
  - Tests : `glossary_scan_finds_the_speakers` ; `added_term_reaches_the_prompt` ; `archived_term_is_ignored` ;
    `translate_warns_when_the_glossary_was_never_scanned`.
- [x] **CL-7 — Présentation** : couleurs, barre, tableaux, fins de commande, erreurs utiles, menu. Lire d'abord la
  documentation des bibliothèques choisies.
  - Le menu ne fait qu'appeler les commandes : aucune logique à lui.
  - Tests : `no_color_output_has_no_escape_codes` ; `json_output_never_prompts` ; `no_argument_without_a_terminal_exits_2` ;
    `japanese_titles_stay_aligned`. L'aspect se juge à l'œil, avec l'utilisateur.
- [x] **CL-8 — Erreur 524.**
  - Dans `translate` seulement : nouvelle erreur `LlmError::GatewayTimeout`, sans nouvel essai à l'identique ; `split.rs`
    coupe le lot en deux. `chat` garde son comportement. **Changé après relecture (2026-12-24, demandé par l'utilisateur)** :
    les termes du glossaire passent par `chat_batch`, qui coupe aussi en deux, car `glossary translate` échouait toujours au
    même endroit.
  - Retenir la taille qui passe pour le reste du run, sinon chaque lot reperdrait 100 s : méthode du trait
    `max_batch_hint()`, `usize::MAX` par défaut, lue par `translate_batch`.
  - Un segment seul en 524 est marqué en échec, le run continue. Au troisième d'affilée, le fournisseur rend `Unavailable`.
    Compteur dans le fournisseur, remis à zéro à chaque réussite.
  - Tests : `gateway_timeout_splits_the_batch` ; `next_batches_use_the_size_that_worked` ;
    `single_segment_timeout_does_not_stop_the_run` ; `repeated_single_timeouts_stop_the_run` ; les autres 5xx ne changent pas.
  - Fait : la mémoire des délais dépassés est dans `llm/gateway.rs`. Une seule ligne lente ne réduit pas les lots de tout le
    run : une taille qui a marché n'est abandonnée qu'après deux 524 sans réussite entre eux.
- [x] **CL-9 — Compilation et documentation.**
  - `.github/workflows/cli.yml`, `workflow_dispatch` seulement, Ubuntu 22.04, mêmes paquets système que `release.yml` :
    `cargo build --release --locked --features cli --bin hoshi2star-cli`, puis artefact. `release.yml` inchangé.
    [F] Pas besoin de `dist/` : compilé en `release` sans ce dossier (2026-12-24). L'installateur `.deb` construit le même jour
    ne contient que `usr/bin/hoshi2star`.
  - [F] L'hypothèse « le programme demande WebKitGTK » était fausse : `ldd` ne montre que `libc`, `libm` et `libgcc_s`. Les
    bibliothèques de développement restent nécessaires pour le compiler.
  - `docs/cli-ia.md` : le parcours avec une IA, étape par étape, avec les points où elle doit demander l'accord (CL-D19).
  - `docs/cli.md`, renvois vers les deux dans `AGENTS.md` et `CONTEXT.md`, orientation dans `ROADMAP.md`, ADR-011 (terminal principal), `CHANGELOG.md`.

**Phase 3 — Essai réel**
- [ ] **CL-10 — En local, avec l'utilisateur.** App et CLI fermés, sauvegarder d'abord la base. Compiler l'app et le CLI
  depuis le même commit. Copie d'un petit jeu **sans** `.hoshi2star.json` ni ancien zip.
  - Avec Ollama : `open`, `glossary`, `translate --limit 20`, relecture, reste du jeu, `qa`, `export`, essai en jeu.
  - Ouvrir et fermer l'app pendant le run : il continue. Corriger une ligne traduite : acceptée. Une ligne en attente : refusée.
  - Session neuve, avec une seule phrase (jeu, langues, Ollama) : l'IA doit suivre seule le parcours jusqu'à l'échantillon.
  - Pod : seulement après accord sur le prix. Échantillon, puis arrêt ou suppression du pod, au choix de l'utilisateur.
  - Traduire deux ou trois jeux au CLI, en notant chaque retour à l'app et sa raison. Cela décide du détail de la phase 4.

**Phase 4 — L'app allégée** : **remplacée** le 2026-12-25 par la page dans le navigateur (`docs/plans/2026-12-25-page-navigateur.md`,
ADR-012). CL-11 et CL-12 restent ci-dessous pour mémoire et ne sont pas à faire.
- **CL-11 (remplacée, WB-D5) — Suivi en direct.** Une tâche Rust lit l'état du run toutes les 2 s tant qu'un projet est ouvert, relit les
  segments dont `updated_at` a changé, et envoie l'événement existant `h2s://llm/segments-updated` : grille et recherche
  se mettent à jour sans code nouveau. Relire avec une seconde de recouvrement, car `updated_at` est à la seconde près.
  À la fin, un événement recharge les fichiers et les vues. Bandeau avec « Arrêter ». Verrou libre alors que l'état dit
  « en cours » : le CLI a planté, le bandeau disparaît.
- **CL-12 (remplacée, WB-D3) — Quatre écrans** : Projets, Textes, Glossaire, Réglages, à partir des écrans actuels. Le reste suit le
  tableau ci-dessous : d'abord masqué, supprimé plus tard, dans un autre plan.

| Fonction actuelle | CLI | App allégée |
|---|---|---|
| Liste, ouverture d'un jeu, avancement | `list`, `open`, `status` | Gardée |
| Grille, recherche, correction, QA, suggestions de la mémoire | `segments`, `set`, `qa` | Gardée |
| Glossaire | `glossary` | Gardée |
| Réglages, textes optionnels, ajustement du texte | `config`, `options` | Gardée |
| Traduire tout, exporter | `translate`, `export` | Remplacée par le suivi (CL-D18) |
| Mise à jour d'un jeu, packs `.h2s`, taille de police, suppression d'un projet | Aucun encore | Gardée dans un menu secondaire jusqu'à leur commande |
| Comparaison A/B, outils de diagnostic | Aucun prévu | Masquée |

### Utilisation avec un pod
- vLLM avec une clé (`--api-key`), jamais Ollama ouvert à tous sur le proxy. Sinon tunnel SSH, qui évite aussi la limite
  de 100 s.
- Commencer avec `--batch-size 8 --rest 0`, puis augmenter le lot selon la durée mesurée.
- Un pod arrêté peut encore coûter (disque). Annoncer le prix avant, et lister après ce qui reste facturé.

### Risques
- **Régression de l'app** par la phase 1 : tests d'événements et e2e inchangés, fusion séparée.
- **Versions différentes** de l'app et du CLI : la plus ancienne ouvre la base si le schéma reste compatible, et la
  refuse sinon. Une version de l'app antérieure à CL-3 ignore aussi les verrous. Toujours mettre à jour les deux.
- **Base occupée** : WAL ne bloque plus les lectures, mais une seule écriture passe à la fois. L'attente est de
  60 s (`BUSY_TIMEOUT`, `db/pool.rs`) ; au-delà, erreur et arrêt du run (la reprise fonctionne). Cas connu : ouvrir un
  très gros jeu pendant un run, car `open_project_core` garde sa transaction pendant toute l'extraction.
- **Taille du chantier** : bien plus gros que la v2. La phase 2 est utile sans la phase 4.
- **Gate cloud** : `lindera.dev` doit être autorisé (leçon du 2026-10-26).

### Hors périmètre
Serveur MCP, gestion des pods dans le CLI, interface plein écran dans le terminal, installateur avec CLI, CLI pour
Windows, option pour forcer l'export, changement de prompts, suppression du code des écrans masqués.

## Lots de fiabilisation R (analyse complète, session 3, 2026-10-25) — R1, R2 et RW faits ; R3 à R10 non démarrés

Détail, preuves et critères : `docs/audit/2026-10-analyse-complete.md`, « Lots proposés ».
Un plan détaillé par lot avant tout code. Ordre conseillé : R1, R2, R3, R4, R5, puis R6 à R10.
Les cases sportsfan30 (A–D) ci-dessous restent la liste détaillée de R4, R8, R9, R10.

- [x] **R1 — Panne du fournisseur : arrêt propre et une seule notification** (majeur, priorité 1, M) — fait, fusionné le 2026-10-25 (PR #10, `af0c08e`) ; plan ci-dessous :
      S-L2 / audit B, P-6, S-L4, demande utilisateur (une seule notification) ; ne jamais écraser
      une cible non vide sur échec technique (retraduction par sélection, `translate.rs:34-41`). `split.rs:155-161`,
      `pipeline.rs:315`, `:577-593`, `stores/llm.ts:224-230`, `translate.rs:241`.
- [x] **R2 — Export sûr après une mise à jour du jeu** (bloquant, M–L) — **fait (R2a, E2, R2b), fusionné le 2026-10-26 (PR #12, `2331c75`) ; étape 7 reportée** : S-X1 / audit F, P-2 ; inclut
      la reconstruction du snapshot (`engines/mv_mz/originals.rs:320-345`).
- [ ] **R3 — Dépendances** (majeur, S) : rustls / webpki (S-D2), zip (S-D1), `deny.toml` (S-D4). S-D5 traité par le retrait du crate (plan RW0 ci-dessous). Modifie `Cargo.lock`.
- [ ] **R4 — Export partiel et par fichier** (S–M) : lot A sportsfan30 + S-X5 (jamais d'écriture en place).
- [ ] **R5 — Éditeur fiable** (majeur, S chacun) : S-U1, S-U2, S-U3, S-U4.
- [ ] **R6 — Qualité des cibles LLM** (majeur, M) : P-5a (détection incomplète), S-L1, reste du point A
      (`%n` des `skill_message`/`state_message`, perte de `%n` non critique), S-L3, S-L5. Absorbe 2c du 2026-07-14.
- [ ] **R7 — Projets copiés et anciens** (M) : S-C4, S-C5, audit E, langue par défaut (S-C7, P-9).
- [ ] **R8 — QA lisible et révisable** (M) : lot B sportsfan30, audit D, S-X7, S-C6.
- [ ] **R9 — Navigation recherche** (S) : lot C sportsfan30.
- [ ] **R10 — Couverture MV/MZ** (à évaluer) : commandes 320/324/325, text fitting MV (lot D sportsfan30), `plugins.js` sur jeu réel.
- [x] **RW0 — Retirer `wolfrpg-map-parser`** — fait, gate cloud vert, fusionné le 2026-10-25 (PR #11, `252bcff`).
- [x] **RW — Wolf** : fusionné le 2026-10-27 (PR #13, `3288534`), puis remplacé en partie par UW et UWF.
- [ ] Plus tard : S-C1, S-C2, S-C3, S-E3, S-E4, S-X6, S-X8 ; mineurs S-L6–L8, S-U5, S-U6, S-E10, S-E12. Non fait : S-E9 (VX Ace désactivé), S-D3.

Plans détaillés R1, R2, RW0 et RW : `tasks/archive/todo-2026-10.md`. Suivis de R2b : « Restes des plans archivés », plus bas.

## Restes des plans archivés (relevés le 2026-12-25, plan WB, lot 0)

Ce qui n'est pas fini dans les plans déplacés vers `tasks/archive/`. Le détail est dans l'archive citée. Aucune de ces lignes n'autorise du code.

**Essais jamais faits** (`todo-2026-10.md`, `todo-2026-11.md`)
- [ ] WF-7 : recréer les trois projets Wolf et comparer leurs segments (gain attendu 288 / 469 / 36).
- [ ] UW-9 : とのかじ a été vu en jeu depuis (UWF-V, 2026-11-18). Restent ポンコツ, le 3.658 et les `Evtext`. UW-R est fait par UWF-7.
- [ ] DD, V2 et V4 : exports avant et après la mise en commun, jamais comparés. V5 : mesure de la grille non concluante.
- [ ] Réalignement R2b sur un vrai jeu mis à jour ; reprise après mise à jour et import d'un pack jamais essayés dans l'app.
- [ ] Mise à jour automatique : releases signées depuis la v0.4.4 ; passage d'une version à la suivante sans preuve écrite, à confirmer.

**À planifier ou à décider**
- [ ] Session 2 bis de l'analyse complète : points Wolf S-X2, S-X3, S-E1, S-E2, S-E5 à S-E8, S-E11 et S-X9, à revérifier car RW, UW et UWF ont changé ce code.
- [ ] R2, étape 7 : `update_snapshot` signale la dérive à l'appelant (reportée par l'utilisateur).
- [ ] Suivis R2b, mineurs : repli glouton de `pair_list` ; contexte non rafraîchi sans ligne déplacée ; clés de `text_fit_overrides` ;
      `orphaned_segments` invisible dans l'interface ; pas de garde serveur pendant une traduction ; limites d'E4 dans le récapitulatif.
- Contrôle au-delà de 32 000 lignes et ligne corrigée pendant un export : devenus GJ-1 et GJ-2, plus haut.
- [ ] Garde « jeu mis à jour » pour Wolf : il n'y a pas de copie d'origine.
- [ ] Wolf : commandes 122, 150, 210, 300 et `Evtext/` non extraites ; clés internes et scripts mêlés aux textes ; codes `\img[…]`, `\v3[n]`, `\a` non protégés.
- [ ] Wolf : coupe après un trait d'union (« H- ⏎ scenes ») ; motifs de WF à trancher (`デバフ`, `コンテスト`, `Contest`, `警告！`).
- [ ] UW-8, deux écarts à valider : `BasicData/` à la racine refusé ; `決定.ogg` et `Picture/立ち絵（笑顔）.png` extraits.
- [ ] Ouvrir un très gros jeu bloque la base pendant l'extraction : extraire avant la transaction (`open_project_core`).
- [ ] Front : lot P4 de l'audit (CSS, polices, chargement différé) ; « QA critique » défini deux fois ; textes de terminologie hors i18n ; durées du pilote.
      FE D2 et D4 ont été écartés, faute de gain sans changement visible.

**Petites suites de juillet** (`todo-2026-06-a-09.md`)
- [ ] Recherche : la grille ne défile pas jusqu'à la ligne ouverte (même point que R9).
- [ ] Cases à cocher de la grille (`columns.tsx`) sur le composant shadcn.
- [ ] Cache `qa-check` à invalider quand le glossaire change ; avertissements ESLint restants (10 au 2026-12-25).

## Études REA d'applications tierces (2026-10-25)

Dossier local `RAE-PLAN/` (ignoré par Git) : règles, index et modèle dans `RAE-PLAN/README.md`.
Une étude = une session dédiée, une question précise, un rapport. Rien de copié dans Hoshi2Star ;
les idées retenues deviennent un plan ici.

- [ ] RuneTranslate 1.3.1 — architecture multi-moteurs (17 moteurs). Plan et prompt :
      `RAE-PLAN/runetranslate/PLAN.md`. Licence à vérifier avant analyse.
- [x] Bakin (format `rbpack`/`.rbr`, démo v0.7, Bakin 1.2.1.8) — étude close le 2026-10-26 :
      `RAE-PLAN/bakin/rapport.md` (§7), `RAE-PLAN/essais/RESULTATS.md`.
      - Prouvé en jeu sous Linux : réinjection à longueur libre (menus et dialogues), avec les quatre
        formes de tailles de blocs recalculées.
      - Le dictionnaire `/Dic` n'a rien affiché.
      - Lancement Linux : GE-Proton 11-6 + correctif VAO (`RAE-PLAN/bakin/linux-recherche-globale.md`).
      - **Décision de l'utilisateur (2026-10-26)** : l'extraction et la réinjection Bakin se feront **une fois Wolf
        terminé**, pas avant.
      - Jeux Bakin disponibles dans `RAE-PLAN/` (version lue dans les DLL) :
        - しこトラ v0.7 : 1.2.1.8, seul essayé en jeu ;
        - ダブルぴーす : 1.6.0.0 ;
        - どーにゃの監獄島 : 2.1.0.3, avec `kmyDX12.dll` ;
        - 黄泉下りのソワレ : 2.7.0.1, OpenGL seul ; son journal parle de langues intégrées (`Find localization: ja`).
      - Les versions 2.x ont un `bakinplayer.exe` rangé dans `bakinplayer.pak` (zip) et un octet de plus dans
        l'en-tête de `data.rbpack`. Le plan devra couvrir ces versions, pas seulement la 1.2.
      - **Pas d'implémentation autorisée par cette ligne** : le moteur Rust Bakin (ROADMAP F5) demande
        son propre plan.
      - Avant ce plan : comprendre `Cast`, `NItem`, `NSkill`, `Camera` et le `Layout.rbr` de Bakin 1.6
        (candidats de taille rejetés).
- [x] Bakin sous Lutris : **vérifié le 2026-10-26**. B7 a été lancé depuis Lutris 0.5.22 avec GE-Proton 11-6 et le
      correctif VAO : écran titre, écran Options et sortie normale. Procédure : `RAE-PLAN/bakin/lutris-bakin.md` ;
      journal : `docs/journal/2026-10-26-bakin-lutris.md`. Piège trouvé : une espace en fin de chemin du préfixe
      crée un autre préfixe sans prévenir.

## Retours utilisateur sportsfan30 (F95zone, 2026-10-25) — NON DÉMARRÉ

Contexte : jeu MV, Hoshi2Star v0.4.10, travail par petits lots testés en jeu.
Constats vérifiés dans le code de `main` (`de76e64`) le 2026-10-25. Chaque lot aura son
plan détaillé avant implémentation. **Session 3 (2026-10-25)** : A, C, D confirmés ; B confirmé en
partie (le score QA est bien calculé en continu, ce sont les filtres qui gênent). Rattachements :
lot A → R4, lot B → R8, lot C → R9, lot D → R10 (voir « Lots de fiabilisation R »).

**Lot A — Export partiel (priorité 1, bloque son flux de travail)**
- [ ] Autoriser l'export d'un projet partiellement traduit, avec avertissement : le backend
      ignore déjà les segments vides (`commands/export.rs` filtres `target_text != ''`) ;
      le blocage est dans l'UI (`exportAllBlockedDesc`).
- [ ] Export d'un ou plusieurs fichiers choisis (aujourd'hui `debug_inject_file` exige un
      fichier complet, `export.rs:1077`).
- [ ] Statut « fichier ignoré » (ex. `MapInfos.json`) : exclu des stats, du QA et de l'export.

**Lot B — QA lisible (priorité 2)**
- [ ] Score QA calculé et enregistré en continu (aujourd'hui seulement à l'audit d'export,
      `core/report.rs:285`) : la colonne QA de la grille affiche « — » sinon.
- [ ] Filtres : « Score < 100 » clairement nommé, et par type d'erreur (dont `line_too_long`).
- [ ] Cohérence compteur de projet (« X/Y ok ») / panneau du segment.

**Lot C — Navigation recherche (priorité 3)**
- [ ] Au clic sur un résultat global, faire défiler la grille jusqu'au segment
      (`GlobalSearchResults.tsx:160` sélectionne sans défiler).
- [ ] Emplacement lisible : nom/ID de l'événement + numéro de ligne au lieu du pointeur JSON brut.
- [ ] Recherche dans le fichier : garder le vrai numéro de ligne quand on filtre.

**Lot D — Text fitting pour MV (à évaluer)**
- [ ] Étudier l'extension du text fitting (MZ seulement aujourd'hui) aux jeux MV.

**Question ouverte à l'utilisateur** : modèle utilisé, Ollama ou autre fournisseur.

---

## 📋 PLAN — Recommandations issues des analyses concurrents (2026-07-14) — NON DÉMARRÉ

> Synthèse actionnable des analyses SLR Translator v3.022 (2026-07-14) et
> DazedMTLTool (2026-07-12). **Aucun code écrit** — chaque lot devra passer par
> son propre plan détaillé avant implémentation. ⚠️ SLR Translator est **GPL** :
> on réimplémente les *mécanismes* en Rust, on ne copie jamais de code (c'est du
> JS de toute façon). Mémoires : `slr-translator-analysis`,
> `project-dazedmtltool-analysis`.
>
> **Déjà couvert chez nous — ne PAS refaire** : filtrage du glossaire par
> occurrence (`core/glossary.rs::relevant_terms`, Phase 6), dédup de batch
> (`llm/batch.rs`), validation placeholders + split adaptatif (`pipeline.rs`),
> tokenizer structurel (ADR-002, supérieur à leurs regex d'escaping).

### Lot 1 — Quick wins pipeline LLM (petit, sûr, indépendant du reste)

- [ ] **1a. Budget de contexte unifié** (SLR `_fitContextBlocks`) : dans le
      constructeur de prompt, traiter glossaire / contexte projet / (futur)
      contexte de scène comme des blocs `{id, text, priority}` partageant un
      budget = `context_length modèle − max_tokens réponse − system − user`,
      rognés du moins prioritaire au plus prioritaire. Nécessite une estimation
      de tokens grossière (chars/3 pour JA suffit). Rentable immédiatement avec
      les petits modèles Ollama (gemma).
- [ ] **1b. ETA dans la progression** : `ProgressPayload` (progress.rs) n'a que
      `done/total`. Ajouter une estimation basée sur les **caractères** (pas les
      segments, tailles trop hétérogènes), en **excluant les hits TM** du calcul
      de débit — avantage sur SLR : eux détectent les cache-hits par heuristique
      (>1000 chars/s), nous on SAIT quels segments viennent de la TM
      (`from_tm`). Afficher `~Xmin restant` dans la toolbar/grille.
- [ ] **1c. Anti-boucle de répétition** : sur réponse dégénérée (répétition du
      même motif / finish reason `length`), bump `repeat_penalty` de +0.05 par
      retry au lieu de re-essayer à l'identique (SLR 2.084). S'ajoute au split
      adaptatif existant, ne le remplace pas.

### Lot 2 — Retry « intelligent » (enrichit pipeline.rs, iso-architecture)

- [ ] **2a. Prompt de correction détaillé** : aujourd'hui un échec de
      restauration placeholder → retry aveugle du même prompt. À la place,
      renvoyer au modèle la conversation + un message listant les problèmes PAR
      segment (« segment 3 : ⟦ph_2⟧ manquant ; segment 5 : japonais résiduel »)
      — converge beaucoup plus vite qu'un re-essai sec (SLR 2.082-2.084).
- [ ] **2b. Décision de retry basée sur l'amélioration** : comparer le nombre de
      problèmes de la réponse N à celui de N−1 ; si ça ne s'améliore pas malgré
      des instructions précises → splitter tout de suite (au lieu d'épuiser
      MAX_RETRIES). Si ça s'améliore → autoriser un essai bonus.
- [ ] **2c. Check QA « box shifting »** : nouveau check dans le QA engine —
      détecter la signature « segment A trop court + segment B adjacent trop
      long » dans un même batch (texte qui a débordé d'une boîte dans l'autre).
      Ratio lignes/caractères source↔cible. Critique pour Wolf (`@N\n` en tête).

### Lot 3 — Scene Graph (grosse feature, plan dédié obligatoire)

- [ ] **3. Contexte narratif par scène** — le vrai différenciateur relevé chez
      SLR (3.009→3.022) : reconstruire les scènes depuis les events
      (MV/MZ : codes 101/401 dialogue+locuteur, 102 choix, 117 common events →
      graphe appelant/appelé, 201 transferts ; Wolf : équivalents dans nos
      parsers de commandes). Trois consommateurs :
      - batching par scène (grandes scènes isolées entières, petites regroupées
        avec plancher de lignes, séparation dialogue / texte UI-système) ;
      - bloc `[Scene: … / Locuteur]` injecté dans le prompt (via budget 1a) ;
      - attribution du locuteur par segment (recoupe le « speaker scoring »
        Dazed — le Scene Graph le couvre et le dépasse).
      Rust, couche Engine. À planifier séparément (`/plan`) quand décidé.

### Lot 4 — À rattacher à la tâche ROADMAP F4 « providers OpenAI-compat » (en pause)

- [ ] **4a. Rate limiting adaptatif** basé sur les headers `x-ratelimit-*`
      (Dazed, pattern `AdaptiveLimiter`) — sans objet pour Ollama local, requis
      dès qu'un provider payant arrive.
- [ ] **4b. Estimation de coût pré-run** avec confirmation avant un pipeline
      complet (Dazed) — même condition.
- [ ] **4c. Formats reasoning** : `reasoning_effort` (OpenAI), `thinking` avec
      budget, `/no_think` Qwen + `chat_template_kwargs` (SLR) — à intégrer au
      design `ProviderConfig` déjà écrit dans ROADMAP F4.

### Lot 5 — Plus tard / opportuniste

- [ ] **5a. Glossaire auto-généré par LLM** (SLR 2.104→3.016) : extraction par
      chunks avec lignes « noms propres » en tête (runs katakana, kanji courts
      entre 「」), accumulation incrémentale, pause/reprise. On a déjà une
      extraction glossaire — comparer avant de décider si c'est un upgrade ou
      un doublon. Synergie avec le partage `.h2s`.
- [ ] **5b. Résumé de projet auto** persisté et injecté comme bloc de contexte
      (priorité la plus basse du budget 1a).
- [ ] **5c. Wizard de workflow guidé** (Dazed) : stepper ouvrir → traduire →
      QA → exporter avec aide contextuelle — pattern UI pur, compatible Tenmon.
- [ ] **5d. Genre des placeholders noms** (SLR 2.055) : accepter « She » pour un
      `\n[1]` déclaré féminin dans la validation — niche, qualité EN.

### Ordre recommandé

1. **Lot 1** (1a+1b ensemble : ~1 session, gate vert facile) ;
2. **Lot 2** (2a → 2b → 2c, chacun testable unitairement sur pipeline.rs/qa.rs) ;
3. **Lot 3** sur décision explicite (plan dédié) ;
4. **Lot 4** uniquement quand F4 provider expansion sort de pause ;
5. **Lot 5** au fil de l'eau.

---

## Backlog

- [x] 🐛 TM : doublons à chaque re-sauvegarde (`tm.rs::insert` REPLACE inopérant,
      index non-UNIQUE) — découvert Phase 3, cf. section Phase 3. Fait : migration `0005_tm_unique.sql`
- [x] 🐛 `pnpm lint` cassé : migrer `.eslintrc.*` → `eslint.config.js` (ESLint 10). Fait
- [~] QA live : câbler les termes glossaire dans `qa_check_segment` +
      `update_segment` (aujourd'hui `&[]` — le rapport les applique depuis Phase 4).
      Fait pour `qa_check_segment` ; `update_segment` enregistre encore le score sans les termes (`core/segments.rs`)
- [ ] Anneaux de progression par fichier dans FileTree (FileTree rings) — `translated_count`/
      `total_count` maintenant disponibles; rend la tâche dormante Tenmon réalisable
- [x] Documentation workflow WolfX (pré-étape UberWolf) dans `docs/engines.md` +
      message UI quand `PossibleWolfX` est détecté (ROADMAP F5). Remplacé : l'app déchiffre
      elle-même (plan UWF), `docs/engines/wolf-uberwolf.md`
- [ ] Recrutement beta testeurs (Discord fan-trad / F95zone) — ROADMAP F3
- [ ] Diff-aware merge (`core/diff.rs`) — ROADMAP F4
