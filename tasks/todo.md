# Tasks — Hoshi2Star

## Plan GS — un glossaire simple (2026-12-25)

Branche `claude/relaxed-bohr-io4l63`, depuis `85fd421` (PR #50 fusionnée). Demande de l'utilisateur, relayée par une autre session Claude : « il faut
rendre le glossary simple et eviter les noms avec beaucoup de nom comme dans un dictionnaire ». Les règles vont dans le cœur partagé
(`core/terminology`, `llm`) : la page du plan WB les reprendra.

- [x] GS-1 Liste courte, dans la requête `names_only` : noms propres et termes de l'utilisateur toujours ; objets, compétences, classes, états et
  mots de menu à partir de deux lignes. Rien n'est supprimé en base.
- [x] GS-2 `core/terminology/names.rs` : ordre (lignes, noms liés ensemble). « Relire les noms » : `リン → Rin · 12 lignes`.
- [x] GS-3 Menu : corriger, ajouter, retirer. Retirer vaut pour tous les projets (statut de l'entrée) : c'est dit avant le oui.
- [x] GS-4 Noms propres qui se contredisent : `names.rs`, montrés avant les lignes, choix de l'utilisateur, « continuer ainsi » possible.
- [x] GS-5 Ligne égale à un nom du glossaire : traduction reprise sans appel. Une correction à la main de cette ligne gagne.
- [x] GS-6 Nom non respecté : un seul appel de plus par ligne, réponse gardée seulement si son score QA est meilleur, sans erreur critique.
- [x] GS-7 Nom corrigé : retraduire sur demande les lignes qui ne le respectent pas (`translate --again <NOM>`). Protégées : lignes relues, et
  toute ligne dont le texte a une entrée en mémoire de traduction. L'ancienne traduction reste, sauf réponse meilleure.
- [x] GS-8 Commentaire de `write_zip` remis à sa place.
- [x] GS-9 Tests, contrôles complets, écrans relus, docs, journal, reprise.

## Plan CV — une fin visible, et relire dans le menu (2026-12-25)

Branche `claude/relaxed-bohr-io4l63`, depuis `37d8a9c` (PR #49 fusionnée). Demande de l'utilisateur après son second essai, relayée par une autre
session Claude : il a refait le même zip quatre fois, « je narrive pas a zip ».

- [x] CV-1 Bloc de fin après l'export, puis « Ouvrir le dossier du zip », « Retour au menu », « Quitter ».
- [x] CV-2 Rien de nouveau : le zip est refait puis comparé, entrée par entrée, à l'ancien. Fiable sans rien enregistrer (traduction, option,
  fichier du jeu, version du programme) ; « Refaire le zip » devient inutile.
- [x] CV-3 « Retirer ce projet de la liste » : cœur partagé avec `delete_project`, Non par défaut, refusé si une opération est en cours. Pas de
  commande CLI : le menu seul en a besoin.
- [x] CV-4 Dossier du jeu introuvable : `list`, `status` (`folderMissing`), menu.
- [x] CV-5 « Voir les lignes signalées », avec correction facultative.
- [x] CV-6 Corriger un nom dans « Relire les noms ».
- [x] CV-7 `qa` : nombre de lignes par erreur (`linesByType`), et non d'erreurs.
- [x] CV-8 Menu à deux niveaux. `cli/entries.rs` donne les noms des entrées au menu et aux messages : un message ne peut pas en citer une absente.
- [x] CV-9 Tests, contrôles complets, écrans relus, docs, journal, leçon, reprise.

## Plan CU — corrections après le premier essai du menu, et dossier des jeux (2026-12-25)

Branche `claude/relaxed-bohr-io4l63`, depuis `8a603d0`. Suite de la PR #48. Demande de l'utilisateur, relayée par une autre session Claude.

**Cause de la fuite (lue dans le code).** `translate_batch` contrôle déjà chaque réponse avec `check_with_context`. Mais les
traductions des voisines sont lues dans la base avant le lot : une voisine traduite dans le même lot, ou dans le suivant,
est inconnue à la réception. `qa`, lancé après, la connaît.

Lot 1
- [x] CU-1 Pipeline : juger chaque réponse avec les traductions des voisines connues à la fin du lot ; redemander seule et sans
  voisines la ligne fautive (2 essais, `semantic_retry`) ; tous échoués : la ligne reste non traduite, comptée en échec.
  Une ligne écrite plus tôt dans le même run est rejugée quand sa voisine arrive. Une ligne d'un run précédent n'est pas
  réécrite (elle peut être de l'utilisateur) : son statut et son score sont mis d'accord avec `qa`. Règle de `qa.rs` inchangée.
- [x] CU-2 Menu : lignes qui bloquent, en mots simples (nombre borné) ; `--json` garde les codes.
- [x] CU-3 Menu : « Corriger les lignes bloquées », par le cœur de `set` ; proposé quand « Tout faire » s'arrête.
- [x] CU-4 « Quitter » dans le menu d'un jeu.
- [x] CU-5 Rappel des touches.
- [x] CU-6 Aucun nom de commande dans le menu.

Lot 2
- [x] CU-7 Dossier des jeux : `cli/games.rs` (seul le menu s'en sert) (recherche en lecture seule), réglage `games_dir`, liste dans « Ouvrir un jeu… »,
  changement dans « Réglages ».

Fin
- [x] CU-8 Tests, contrôles complets, docs, journal, leçon, reprise.

## Plan — CM : menu complet de `hoshi2star-cli` (2026-12-24, Claude, session cloud) — périmètre approuvé par l'utilisateur (« Lance l'amélioration », puis « oui envoie » pour CM-6 à CM-10) ; fusionné le 2026-12-25 (PR #48, `4db9adf`), pas encore essayé avec un vrai Ollama

**But (utilisateur).** « il faut que je puisse le faire aussi sans toi » : traduire un jeu entier depuis le menu, sans taper de
commande et sans IA. Le menu ne corrige pas les traductions : l'app le fait.

**Règle.** Le menu construit des lignes de commande ; toute action est une commande existante. L'enchaînement « Tout faire » lit les
données que ces commandes rendent déjà (celles de `--json`) et vit dans `cli/guided.rs`, sans terminal, donc testable seul.

- [x] **CM-1** Ouvrir un jeu : dossier (guillemets, `~`), langues du jeu et de la traduction, puis `open --from --to`. Jeu Wolf
  empaqueté : explication, confirmation (non par défaut), `--unpack`.
- [x] **CM-2** « Réglages » : voir, serveur, adresse si besoin, modèle choisi dans la liste du serveur. Sans réponse : rien n'est changé.
- [x] **CM-3** « Tout faire » : serveur et modèle vérifiés, noms, lignes (voir CM-8), contrôle, export. Reprise après arrêt ;
  arrêt avant l'export s'il reste des échecs ou des erreurs critiques.
- [x] **CM-4** Tests : enchaînement sans terminal, puis vrai menu dans un pseudo-terminal avec le faux serveur (dont Ctrl+C puis reprise).
- [x] **CM-5** Contrôles complets, `docs/cli.md`, architecture, journal, PR (non fusionnée).

Suite demandée le 2026-12-24 : « il est possible que je ne possede pas ollama pour la premiere fois », « je doit lui indiquer le nombre a
traduire ou bien dire de tout traduire directement ». Remplace l'essai fixe de CM-3.

- [x] **CM-6** Premier lancement et serveur (`cli/menu/setup.rs`) : Ollama pas trouvé, arrêté, sans modèle, modèle absent. Réessayer, autre
  serveur ou retour. Même parcours au premier lancement, dans « Réglages » et dans « Tout faire ». Le programme n'installe jamais Ollama.
- [x] **CM-7** Télécharger un modèle (`llm/ollama.rs`, API `/api/pull`) : accord (non par défaut), barre, Ctrl+C, erreurs en mots simples.
  Réglages écrits seulement quand le modèle est là.
- [x] **CM-8** « N lignes à traduire. Combien ? » dans « Tout faire » : tout, ou un nombre ; lignes du lot montrées ; question reposée pour le
  reste. Action seule « Traduire un nombre de lignes… ».
- [x] **CM-9** Touches tapées pendant une longue étape oubliées avant chaque question.
- [x] **CM-10** Tests avec le faux serveur (aucun vrai téléchargement), contrôles complets, docs, PR (non fusionnée).

Hors périmètre : correction depuis le menu, `context_leak` pendant la traduction, `--json`, codes de sortie, app, base.

## Plan — MI : marques inventées par le modèle (2026-12-24, Claude, session cloud) — approuvé par l'utilisateur (« Lance la correction »)

**Défaut (CL-10).** `セーブしますか？` → `Save? ⟦ph_N⟧` : enregistré traduit, score 100. Rien n'arrête la marque avant le jeu.

**Règle unique.** Une marque est *inconnue* si elle est dans la traduction et pas dans la source. `llm/tokenizer.rs::unknown_marks`
sert à la réception, à la QA et à la TM. Un texte `⟦…⟧` qui n'est pas une marque (`⟦謎⟧`) n'est jamais concerné.

- [x] **MI-1** Réception : `Tokenized::restore` refuse une marque inconnue (`UnknownPlaceholder`) → nouvel essai, puis découpe, puis échec
  (rien d'écrit). Une source qui contient déjà `⟦ph_0⟧` ne doit pas entrer en conflit avec nos numéros.
- [x] **MI-2** Termes du glossaire (`translator.rs::validate_response`) : même refus que les autres réponses invalides.
- [x] **MI-3** QA : erreur critique `UnknownPlaceholder` ; score, clé, libellés fr/en, rapport HTML, types et textes de `src/`, CLI, docs.
- [x] **MI-4** TM : ni écriture (édition, resync, pack `.h2s`), ni réutilisation (exacte, noms répétés du projet, suggestions).
- [x] **MI-5** Consigne : règle des marques envoyée seulement si le lot en contient.
- [x] **MI-6** Contrôles complets, docs, journal, PR (non fusionnée).

Hors périmètre : `context_leak` (déjà détecté).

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

**Phase 4 — L'app allégée** (à préciser après la phase 3)
- [ ] **CL-11 — Suivi en direct.** Une tâche Rust lit l'état du run toutes les 2 s tant qu'un projet est ouvert, relit les
  segments dont `updated_at` a changé, et envoie l'événement existant `h2s://llm/segments-updated` : grille et recherche
  se mettent à jour sans code nouveau. Relire avec une seconde de recouvrement, car `updated_at` est à la seconde près.
  À la fin, un événement recharge les fichiers et les vues. Bandeau avec « Arrêter ». Verrou libre alors que l'état dit
  « en cours » : le CLI a planté, le bandeau disparaît.
- [ ] **CL-12 — Quatre écrans** : Projets, Textes, Glossaire, Réglages, à partir des écrans actuels. Le reste suit le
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

## Plan — UWD : dialogue de déchiffrement Wolf, arrêt et erreurs (2026-11-19, Claude) — VALIDÉ par l'utilisateur le 2026-11-19 ; fait, PR #44 fusionnée le 2026-11-19 (`8135ac9`)

**Objectif.** Rendre propre le dialogue `WolfUnpackDialog` après un arrêt et une erreur (constats de UWF-V,
`docs/journal/2026-11-18-uwf-v.md`). Front seulement, aucun changement Rust ni de comportement du déchiffrement.
Branche `fix/wolf-unpack-dialog-stop`.

- [x] **UWD-1 — Écran « arrêté ».** Un `wolf_unpack_cancelled` met le store en phase `stopped` (et non `error`),
      progression gardée. Titre « Déchiffrement arrêté » ; texte neutre : où l'arrêt a eu lieu (archive, fichier
      i sur n, ou « avant le premier fichier »), aucune archive déplacée, une reprise refait l'archive interrompue
      et garde celles déjà terminées (`Outcome::AlreadyUnpacked`, test `loose_files_already_there_are_never_
      overwritten`). Pas de message brut. Boutons « Fermer » et « Reprendre » (relance `startWolfUnpack`).
- [x] **UWD-2 — X caché pendant le déchiffrement.** `DialogContent` reçoit `showCloseButton` (défaut `true`, même
      nom que le composant shadcn actuel) ; `false` pendant `running` (le X ne faisait rien : le store refuse la
      fermeture).
- [x] **UWD-3 — Détail des erreurs repliable.** Le message traduit reste visible ; le détail technique passe dans
      un `<details>` « Détails » fermé par défaut, texte sélectionnable.
- [x] **UWD-V — Vérifications.** (2026-11-19 : typecheck OK, lint 0 erreur, Vitest ciblé 10/10 ; suite complète 209/211 en local, les 2 échecs sont des dépassements de 5 s de tests de terminologie qui passent seuls ; essai dans l'app OK : arrêt, reprise, erreur avec « Détails ») Tests Vitest de `WolfUnpackDialog.test.tsx` mis à jour (arrêt, reprise, X,
      détails) ; parité fr/en ; `pnpm typecheck`, `pnpm lint`, `pnpm test` (en local : pas de Rust). Rendu réel :
      à voir par l'utilisateur après compilation.

## Plan — UWF : déchiffrer un jeu Wolf dans l'app avec unwolf (2026-11-18, Claude ; relu par Fable le 2026-11-18) — VALIDÉ par l'utilisateur le 2026-11-18 (UWF-D1 à UWF-D10 telles que recommandées ; UWF-D5, UWF-D8 et UWF-D11 ajustés le même jour à sa demande : unwolf reste une crate indépendante) ; UWF-1 à UWF-6 faits en session cloud, PR #41 fusionnée le 2026-11-18 (`2b61519`) ; UWF-V fait le 2026-11-18 ; UWF-7 fusionné le 2026-11-19 (PR #43, `a8c50fb`) — **plan terminé**

**Objectif.** Ouvrir un jeu Wolf RPG encore empaqueté (archives `.wolf`) sans passer par UberWolf : l'app
extrait les archives de texte avec la bibliothèque `unwolf`, lève si besoin la protection Pro, met de côté ces
archives, puis suit le chemin actuel (ADR-008 : fichiers libres de `Data/MapData/` et `Data/BasicData/`). La
lecture et l'export ne changent pas ; seule la façon d'obtenir les fichiers libres change. Retirer ensuite le
module mort `engines/wolf/decrypt/`.

**Sources** (vérifiées le 2026-11-18 sur `main` @ `00b9269` et `../unwolf` @ `dc663b5` = tag `v0.1.2`, lecture
seule, puis relues par Fable ; chemins Rust relatifs à `src-tauri/src/`, ceux d'unwolf à
`../unwolf/crates/unwolf/src/`).
- **unwolf** 0.1.2 (crate de l'utilisateur, MIT, portage d'UberWolf, `NOTICE` : Sinflower, Takumi Yamada).
  Bibliothèque sans CLI avec `default-features = false`. Entrée : `game::Session`.
  - `init_game(fichier)` accepte tout fichier et garde son dossier ; `data.<ext>` à la racine ⇒ `data_as_file`,
    sinon dossier `Data/` ; renseigne `pro_key_file` (`game.rs:187-209`). 8 extensions d'archive acceptées
    (`pro.rs:13`).
  - `unpack_data_with_progress` extrait **toutes** les archives du dossier de données ;
    `unpack_files_with_progress(&[chemins], …)` (`game.rs:288`, public) seulement celles données. Sortie :
    `X.wolf` → `X/` à côté (`game.rs:714`) ; `Data.wolf` → `Data/`. Dossier temporaire `.<nom>.unwolf-tmp` puis
    renommage (`game.rs:750-781`). **Les archives ne sont jamais modifiées ni déplacées.** Dossier de sortie non
    vide ⇒ `AlreadyUnpacked`, **sans contrôle de complétude** (`game.rs:718-735`). `Options.overwrite = true`
    fusionnerait par-dessus l'existant (`fsutil.rs:48`). `Game`, `List`, `Data2`, `GameFile`, `BasicData2` jamais
    extraits.
  - Pro : `protection_key()` extrait au besoin `BasicData` seul (`game.rs:647-671`) et rend une clé dont
    `version()` vient de `detect_version` (`protkey.rs:50-56`) : `pro_generation(Game.dat)`
    (`crypto/datadecrypt.rs:28`, octet 1 = `0x50`) `0x55` ⇒ V2, `>= 0x57` ⇒ V35, **tout le reste ⇒ V1, y compris
    un `Game.dat` déjà en clair** (commence par `00 57`, `unprotect.rs:169`). `unprotect` V35 : `BasicData`
    déchiffré sur place, originaux dans `BasicData/backup/` (`unprotect.rs:51`), et rend `Ok` même si un fichier
    échoue (`FileStatus::Failed`, `unprotect.rs:54-63`). V1 : copies dans `<data>/unprotected/`. V2 : non pris en
    charge.
  - WolfX : `decrypt_wolfx` traite tous les `*.wolfx` du jeu, sans annulation, écrase un fichier homonyme
    (`wolfx.rs:377-402`).
  - `Session` n'est pas `Send` et son rappel doit être `'static` (`Box<dyn FnMut>`, `game.rs:158-162`) ⇒ créée et
    utilisée dans un seul `spawn_blocking`. `config_path` par défaut **relatif** (`UberWolfConfig.json`,
    `game.rs:59`), où sont écrites les clés Pro ⇒ toujours un chemin absolu.
  - Annulation : le rappel rend `ControlFlow`, testé après chaque fichier ; dossier temporaire retiré, archives
    suivantes non ouvertes (`game.rs:250-287`). Archive en `mmap` (relâcher la `Session` avant de déplacer
    l'archive) ; pic mémoire ≈ 2 à 3 × le plus gros fichier.
  - Erreurs (`error.rs:5-35`) : `Io`, `Format`, `NotDxArchive`, `Unsupported`, `NoMatchingMode`, `Config`,
    `UnsafePath`, `Game`. Comparé à UberWolfCli sur de vrais jeux 2.20, 3.14, 3.31, 3.50, Pro 3.7
    (`docs/details.md:18-25`) ; v5 et ChaCha20 sur données synthétiques seulement.
  - Tests : `dxa::pack_directory(dir, out, &CryptMode)` (`dxa/write.rs:122`) avec
    `modes::default_modes()[3]` (« Wolf RPG v2.225 », DXA v8) fabrique une archive ; les cas Pro et WolfX ne
    peuvent pas être fabriqués.
  - Dépendances déjà dans Hoshi2Star : `thiserror` 2, `encoding_rs`, `lz4_flex` 0.11, `serde_json`
    (`preserve_order` déjà actif), `log`, et `memmap2` (déjà dans `Cargo.lock`, 0.9.11). Édition 2024, Rust ≥ 1.85.
    Publication sur crates.io : supposée (README : `cargo install unwolf`), **à vérifier** (UWF-1).
- **Hoshi2Star.**
  - Un jeu entièrement empaqueté n'est pas détecté : `is_wolf_game_dir` (`engines/detector.rs:301`) exige un
    `BasicData` libre ⇒ `DetectionError::UnknownEngine` ⇒ `projectList.engineNotFound`, qui cite UberWolf (exigé
    par `src/lib/projectError.test.ts:64`). Test : `test_detect_wolf_packed_game_is_not_detected`
    (`detector.rs:524`). `WOLF_LAUNCHERS` est privé (`detector.rs:289`) ; `find_wolf_data_dir` ne connaît que
    `Data` et `data` (`:203`).
  - `wolf_archive_present` (`engines/wolf/sources.rs:24` ; `text_archives` `:86` : `Data.wolf`,
    `Data/MapData.wolf`, `Data/BasicData.wolf`, casse ignorée, extension `.wolf` seule) n'est pas rendu par
    `detect_engine` mais par `guess_wolf_version_from_structure` (`detector.rs:239`), pendant l'extraction
    (`commands/project.rs:937`), donc seulement si fichiers libres et archives coexistent.
  - Ouverture : `open_project` (`commands/project.rs:52`), détection dans un `spawn_blocking` (`:109-123`),
    branche Wolf `:935-970`. Front : `stores/project.ts:90`, appelé par `AppToolbar.tsx:201`,
    `ProjectList.tsx:85` et `:124` ; erreurs via `src/lib/projectError.ts:12`, `:27-29` ; textes
    `src/locales/{en,fr}.json` (`projectList.*` `:505-513`, `toasts.wolf*` `:465-467`).
  - `WolfSources::load` (`sources.rs:124`) lit `MapData/` et `BasicData/` sans sous-dossiers : `BasicData/backup/`
    (Pro V35) n'est pas lu.
  - Police : `find_game_font` (`engines/wolf/layout/mod.rs:29`) ne regarde que la racine du jeu et exige une seule
    police (`:44-50`). とのかじ a **deux** polices chiffrées (`Data/Font00.otf.wolfx`, `Data/Font01.otf.wolfx`) :
    les déchiffrer ne suffirait pas.
  - `engines/wolf/decrypt/` (3 577 lignes) : seule référence extérieure `extractor.rs:19-20` (variante
    `ExtractorError::Decryptor`) ; tests internes seulement (`writer.rs:433` `H2S_WOLF_ARCHIVES`,
    `legacy_xor.rs:2854`, `:2877`). Aucune dépendance libérée. Ne pas confondre avec
    `engines/mv_mz/decryptor.rs` (`DecryptorError` MV/MZ, à garder).
  - Annulation simple existante : `AppState.translation_cancel: Arc<AtomicBool>` (`state.rs:19`). Dossier de
    l'app : `AppState.data_dir` (`app_data_dir`, `lib.rs:54`). Aucune capacité Tauri à ajouter (écriture par
    `std::fs`, choix du dossier par `dialog:default`).
  - ADR libre : ADR-010 (ADR-009 est ajouté par la PR L1 du plan DD).

### Décisions (UWF-D1 à UWF-D11 : recommandations validées par l'utilisateur le 2026-11-18)

- **UWF-D1 — Où déchiffrer.** **Dans le dossier du jeu choisi**, après une confirmation qui liste ce qui va
  changer et conseille de travailler sur une copie (procédure actuelle). Alternative rejetée : copie gérée par
  l'app (jeu `Data.wolf` extrait en entier, export appliqué au dossier du jeu de toute façon).
- **UWF-D2 — Archives extraites.** **Seulement les archives de texte.** Jeu à archives par dossier :
  `unpack_files_with_progress` sur `Data/BasicData.wolf` et `Data/MapData.wolf` ; les archives d'images et de
  sons restent en place, non extraites. Jeu à `Data.wolf` racine : extraction complète (`unpack_data_with_progress`),
  le jeu devant tout lire en fichiers libres. `Options.overwrite` toujours `false`.
- **UWF-D3 — Mise de côté.** Les archives de texte sont **déplacées** (jamais supprimées) dans
  `<jeu>/Hoshi2Star-archives/`, chemin relatif conservé (`Data/BasicData.wolf` →
  `Hoshi2Star-archives/Data/BasicData.wolf`), une fois toutes extraites, la protection levée sans échec et le
  dossier vérifié lisible par l'app. Hypothèse « le jeu ignore ce dossier » **prouvée en jeu dès UWF-0**.
- **UWF-D4 — Jeu déjà partiellement extrait (`AlreadyUnpacked`).** unwolf ne contrôle pas la complétude.
  **Archives par dossier** : déplacement seulement si `is_wolf_game_dir`, une base lisible et au moins un `.mps`
  sont présents. **`Data.wolf` racine avec un `Data/` déjà présent : refus** (`wolf_archive_present` avec
  explication), jamais de déplacement automatique : un `Data/` partiel ferait perdre au jeu ses images et ses sons.
- **UWF-D5 — Wolf Pro.** L'état de protection vient d'**unwolf**, pas d'un test refait dans l'app : la 0.2.0
  (UWF-U) distingue « non Pro », « Pro déjà déprotégé », V1, V2 et V35. Non Pro ou déjà déprotégé ⇒ rien à
  faire ; V35 ⇒ levée ; V1 et V2 ⇒ refus. Refus **avant** l'extraction du reste. Un `FileStatus::Failed` ⇒
  erreur, rien n'est déplacé ; `NotProtected` accepté. Levée V35 **confirmée nécessaire par UWF-0** (sans elle,
  bases et `.project` de とのかじ restent chiffrés).
- **UWF-D6 — Polices WolfX et police d'ajustement : hors plan.** Pas de `decrypt_wolfx` (aucun consommateur :
  とのかじ a deux polices et `find_game_font` en exige une). Lot séparé noté dans `BACKLOG.md` : choisir la
  police d'après le nom lu dans le jeu, puis déchiffrer celle-là.
- **UWF-D7 — Détection.** **`detect_engine` ne change pas** (test `detector.rs:524` toujours vrai). Nouvelle
  fonction `engines::wolf::sources::packed_state(game_dir)`, appelée seulement sur `Err(UnknownEngine)` dans le
  `spawn_blocking` de `commands/project.rs:109-123` : `Packed` = un lanceur + au moins une entrée de
  `text_archives` + `is_wolf_game_dir` faux ⇒ erreur avec le marqueur stable `wolf_packed` ; sinon l'erreur reste
  `UnknownEngine`. Le cas « fichiers libres + archives » reste `wolf_archive_present`, comme aujourd'hui ; le
  front y propose la mise de côté (UWF-D4). `projectList.engineNotFound` garde UberWolf comme recours manuel.
- **UWF-D8 — Dépendance et clés Pro.** **`unwolf = { version = "0.2", default-features = false }`** depuis
  crates.io, jamais un chemin (`../unwolf`) ni une copie du code. Exigence de version au sens de Cargo : les
  correctifs 0.2.x arrivent par `cargo update -p unwolf`, une 0.3 demande de changer la ligne à la main ;
  `Cargo.lock` fige la version entre deux mises à jour. `config_path` = `<data_dir>/unwolf/UberWolfConfig.json`.
- **UWF-D11 — Frontière entre unwolf et l'app.** unwolf reste un projet indépendant (dépôt, versions, tests,
  publication à part). **Tout ce qui relève du format Wolf** (archives, clés, protection Pro, WolfX) vit dans
  unwolf, derrière son API publique ; un manque ou un défaut d'unwolf se corrige dans unwolf, puis l'app monte
  de version (exemple : UWF-U), sans contournement dans l'app. **L'app ne garde que ses règles** : quelles
  archives extraire, où les mettre de côté, quand refuser, commandes, interface. **Un seul module de l'app
  importe unwolf** : `engines/wolf/unpack.rs` (et ses tests) ; le reste ne voit que `UnpackReport` et
  `UnpackError`. Mettre à jour unwolf = changer la version dans `src-tauri/Cargo.toml`, `cargo update -p unwolf`,
  adapter ce seul module, gate complet. Procédure écrite dans ADR-010 et `CONTEXT.md` (UWF-6).
- **UWF-D9 — Retrait de `decrypt/`.** **Lot séparé UWF-7**, PR empilée, après l'essai réel UWF-V (reprend UW-R).
- **UWF-D10 — Exécution.** **Après la fusion des PR DD** (#34 à #40), qui touchent `detector.rs`,
  `engines/wolf/extractor.rs`, `commands/wolf_text_fit.rs` et créent `src/lib/api/`. Si `src/lib/api/` est absent
  de `main`, la session s'arrête. Une session cloud fait UWF-1 à UWF-6 sur `feat/wolf-unwolf` (une PR), puis
  UWF-7 sur `refactor/wolf-remove-decrypt` (PR empilée), sans fusion ; Claude vérifie en local ; l'utilisateur
  fusionne. Aucun build local par Claude (leçons des 2026-10-25 et 2026-10-30). En validant ce plan,
  l'utilisateur autorise ces branches, commits, push et PR ; pas de fusion ni de push forcé, rien sur `main`.

**Hors périmètre.** Polices WolfX et choix de la police (UWF-D6) ; instantané d'origine Wolf (UW-D5,
`BACKLOG.md:74-77`, les archives mises de côté en sont une base possible) ; restauration des archives depuis
l'app ; reconstruction d'archive à l'export (`pack_data`, expérimental) ; `Evtext/*.txt` (UW-D8) ; jeux Bakin.

### Étapes

- [ ] **UWF-0 — Essai préalable, avant tout code** (Claude sans compilation, binaire déjà compilé
      `../unwolf/target/release/unwolf` ; lancement du jeu par l'utilisateur, sous Wine ou Windows). Copies hors
      dépôt dans `../Hoshi2Star-essais/` de とのかじ (Pro, archives par dossier) et de 離れでメイドと療養性活
      (`Data.wolf` racine).
  - Extraire les seules archives de texte (`unwolf <archives>` ; `Data.wolf` entier pour le second), relever
    l'arborescence et `pro_generation` de `BasicData/Game.dat`.
  - とのかじ, deux copies : sans `-u` et avec `-u`. Pour chacune, vérifier à la main les règles de l'app
    (lanceur, `Data/BasicData/*.project` ou `CommonEvent.dat`, base lisible, cartes `.mps` lisibles).
  - Déplacer à la main les archives de texte dans `Hoshi2Star-archives/`, marquer un texte (prototype
    `wolf_v3.py` s'il existe encore, sinon un octet de texte d'une carte en clair), puis l'utilisateur lance le jeu
    et vérifie l'affichage.
  - Conclure : UWF-D3 confirmée ou non ; UWF-D5 « lever » ou « ne pas lever » V35. Un écart ⇒ corriger ce plan
    avant l'implémentation. Résultats au journal. Ces copies servent aussi aux essais V2 à V5 du plan DD.
  - **Partie Claude faite le 2026-11-18** (journal `docs/journal/2026-11-18-plan-uwf.md`) : とのかじ = Pro V35
    (`Game.dat` octets 1 et 5 = `0x50`, `0x57`) ; **sans `-u`, bases et `.project` restent chiffrés** (en-tête
    `57 50 …`, pas `DB_MAGIC_UTF8`) ⇒ l'app refuserait (`wolf_no_database`) ; avec `-u`, magie UTF-8 et
    `pro_generation(Game.dat)` = `None` ⇒ **UWF-D5 « lever V35 » confirmée**. Cartes `.mps` en clair dans les
    deux cas (`WOLFM`, `0x55`). 離れでメイド : `Data.wolf` (Wolf 3.50, non Pro) → `Data/` complet, bases UTF-8
    lisibles. Les deux ont deux polices (UWF-D6 confirmée). Copies prêtes pour l'essai en jeu : 「。」 remplacé par
    « ★ » (même longueur UTF-8) dans les `.mps` et `CommonEvent.dat`, archives de texte déplacées dans
    `Hoshi2Star-archives/`. Copies supprimées le 2026-11-18 à la demande de l'utilisateur ; **essai en jeu non exécuté**
    (aucun résultat communiqué) : UWF-D3 reste à prouver en jeu, au plus tard en UWF-V.
- [x] **UWF-U — unwolf 0.2.0, préparé pour être utilisé comme bibliothèque, dans le dépôt unwolf** (UWF-D11 ;
      avant UWF-1 ; plan détaillé dans `../unwolf/docs/plans/2026-11-18-0.2.0.md`, à valider à part ;
      publication sur crates.io par l'utilisateur). Une seule version incompatible, faite maintenant, pour que les
      évolutions suivantes soient de simples ajouts : `#[non_exhaustive]` sur les enums et structures de résultat
      publics (`Error`, `Event`, `Outcome`, `ProVersion`, `FileStatus`… ; aujourd'hui seul `FileProgress`
      l'a, `game.rs:114`) ; état de protection qui distingue « non Pro », « Pro déjà déprotégé » (`detect_version`
      rend aujourd'hui V1, `protkey.rs:50-56`), V1, V2, V35 ; rappel de progression `Send` ; CI GitHub Actions
      (aucun workflow aujourd'hui) avec `cargo-semver-checks` ; `CHANGELOG.md`. Hoshi2Star attend la
      publication de la 0.2.0 avant UWF-1. **2026-11-18 : U-1 à U-6 faits, PR
      [KATBlackCoder/unwolf#1](https://github.com/KATBlackCoder/unwolf/pull/1) ouverte (CI verte sur le code,
      79 tests) ; PR fusionnée (`4d4e396`), tag `v0.2.0`, **publiée sur crates.io le 2026-11-18** par l'utilisateur.**
- [x] **UWF-1 — Dépendance.** **Fait le 2026-11-18** (`2c14cfc`) : avis de licence dans `src-tauri/resources/licenses/unwolf-NOTICE.txt` (mécanisme existant de lindera), pas de `THIRD_PARTY_NOTICES.md`. `rustc --version` (≥ 1.85) ; vérifier la publication de la 0.2.0 (`cargo search
      unwolf` ou `cargo info unwolf`) ; ajouter la ligne de UWF-D8 ; `Cargo.lock` à jour. Copyright MIT d'unwolf et
      `NOTICE` dans les mentions de licences tierces : chercher d'abord où elles vivent
      (`rg -i 'third.party|NOTICE|licen'`) ; à défaut, `THIRD_PARTY_NOTICES.md` à la racine. Gate.
- [x] **UWF-2 — Module `engines/wolf/unpack.rs`**, seul point d'entrée vers unwolf (UWF-D11). **Fait le 2026-11-18** (`3a55bec`, 10 tests) ; avertissements par `Arc<Mutex<…>>` (rappel `Send` en 0.2), état Pro par `protection_status()`.
  - Interface : `unpack_game(game_dir, config_path, on_progress, cancel: &AtomicBool) -> Result<UnpackReport,
    UnpackError>` (`UnpackError` en `thiserror`, enveloppe `unwolf::Error`) ; `UnpackReport` sérialisable
    (`serde`, `camelCase`) : archives extraites, déjà extraites, ignorées, en échec ; version Pro ; fichiers
    déprotégés ; archives déplacées ; avertissements.
  - Préalables, avant toute écriture : dossier accessible en écriture ; destinations dans
    `Hoshi2Star-archives/` absentes ; cas UWF-D4 (`Data.wolf` + `Data/` ⇒ refus).
  - Ordre : `WOLF_LAUNCHERS` passé en `pub(crate)`, premier lanceur trouvé donné à `init_game` ; extraction de
    `BasicData` si besoin ; contrôle Pro UWF-D5 (refus V1/V2 ici) ; extraction des archives de texte (UWF-D2) ;
    levée V35 si retenue ; contrôle « lisible par l'app » (`is_wolf_game_dir`, base lisible, au moins un `.mps`) ;
    `Session` relâchée ; déplacement des archives. Les avertissements sont collectés dans le rappel `'static`
    (partagé par `Rc<RefCell<…>>` dans le même fil). Archive non `.wolf` en échec (`.bin` racine) ⇒
    avertissement seulement.
  - Déplacement : `rename` un à un ; si l'un échoue (fichier verrouillé sous Windows, jeu lancé), remettre en
    place ceux déjà déplacés et rendre l'erreur.
  - Annulation : vérifiée par le rappel de progression ; après annulation, rien n'est déplacé.
  - Tests, archives fabriquées avec `pack_directory` et `default_modes()[3]` depuis une fixture
    `Data/BasicData` + `Data/MapData` : archives par dossier ⇒ jeu lisible, `refuse_text_archives` vide,
    archives dans `Hoshi2Star-archives/`, archive d'images non extraite ; `Data.wolf` racine ⇒ idem ;
    `Data.wolf` + `Data/` ⇒ refus sans écriture ; archive de texte corrompue ⇒ rien déplacé ; annulation ⇒ rien
    déplacé ; destination déjà présente ⇒ refus avant extraction ; fichier libre préexistant intact
    (`overwrite` faux) ; deuxième passage sur un jeu déjà traité ⇒ `Loose`, rien à faire. Branches Pro : non
    fabricables, couvertes par UWF-0 et UWF-V seulement (à écrire dans le journal). Gate.
- [x] **UWF-3 — Détection de l'état empaqueté** (UWF-D7). **Fait le 2026-11-18** (`3f6d7d5`). `packed_state` et `WOLF_PACKED = "wolf_packed"` dans
      `engines/wolf/sources.rs` ; appel dans `open_project`. Avant de coder : toutes les fixtures qui fabriquent
      un jeu Wolf (`rg 'Game\.ini|Game\.exe|GamePro|MapData|BasicData' src-tauri/tests src-tauri/src`, leçon
      du 2026-10-28) ; aucun test existant modifié. Tests : `Packed` ; jeu non Wolf ⇒ `UnknownEngine`
      inchangé ; `open_project` sur un jeu empaqueté rend `wolf_packed`. Gate.
- [x] **UWF-4 — Commandes.** **Fait le 2026-11-18** (`c2affce`, 5 tests). `unpack_wolf_game(game_path) -> Result<UnpackReport, String>` et
      `cancel_wolf_unpack()`, sur le modèle de `translation_cancel` : `AppState.wolf_unpack_cancel:
      Arc<AtomicBool>` et `AppState.wolf_unpack_running: Arc<AtomicBool>` (un seul déchiffrement à la fois ; un
      second appel est refusé), remis à zéro au début. Travail dans un `spawn_blocking` qui crée la `Session`.
      Événement `h2s://wolf/unpack-progress` (archive, fichier n / total), émis au plus toutes les 100 ms ;
      constante à côté de la commande. Le rapport est la valeur de retour (pas d'événement de fin). `config_path`
      de UWF-D8. Enregistrement dans l'unique `generate_handler!` de `lib.rs`. Gate.
- [x] **UWF-5 — Front.** **Fait le 2026-11-18** (`2cdb0d5`, 9 tests ; API en objet `wolfApi`, aiguillage dans `stores/wolfUnpack.openGameFolder`).
  - `src/lib/api/wolf.ts` : `unpackWolfGame`, `cancelWolfUnpack` ; type `UnpackReport` dans `src/lib/types.ts` ;
    nom d'événement dans `src/lib/events.ts`.
  - `src/lib/projectError.ts` reconnaît `wolf_packed`.
  - `src/components/WolfUnpackDialog.tsx` (à côté des autres dialogues de `AppDialogs.tsx`) : confirmation
    (ce qui change dans le dossier, conseil de copie), progression, annulation, rapport. Ouvert à l'ouverture
    d'un jeu (`AppToolbar.tsx:201`, `ProjectList.tsx:124`) sur `wolf_packed` ou `wolf_archive_present` au lieu du
    toast ; après succès, l'ouverture est relancée avec le même chemin.
  - Clés i18n en/fr sous `wolfUnpack.*` ; `projectList.engineNotFound` inchangé (garde UberWolf, test
    `projectError.test.ts:64`).
  - Tests Vitest du dialogue et de `projectError`. Gate.
- [x] **UWF-6 — Documentation.** **Fait le 2026-11-18** (`e7cd00f`) ; détails et gate de chaque étape : `docs/journal/2026-11-18-uwf-implementation.md`. ADR-010 « Wolf déchiffré dans l'app par unwolf » (complète ADR-008 : lecture
      et export inchangés) ; `docs/engines/wolf-uberwolf.md` réécrit (déchiffrement dans l'app ; UberWolf ou
      unwolf en ligne de commande en recours) ; `ROADMAP.md` ; `BACKLOG.md` (lot police UWF-D6 ; UW-D5 : archives
      mises de côté) ; `CONTEXT.md` (convention UWF-D11 : unwolf importé seulement par `engines/wolf/unpack.rs`, procédure de
      mise à jour) ; ADR-010 décrit aussi cette procédure ; `CHANGELOG.md` (Added). Gate complet, PR décrite
      en français.
- [x] **UWF-7 — Retrait de `engines/wolf/decrypt/`** (fait, PR #43 fusionnée le 2026-11-19, gate cloud 827 / 0 / 12, Vitest 210 ; `docs/journal/2026-11-18-uwf-7.md`) (UWF-D9, PR séparée après UWF-V) : module, déclaration
      `engines/wolf/mod.rs:2`, variante `ExtractorError::Decryptor` (`extractor.rs:19-20`), mentions dans
      `docs/`. Vérifier avant : `rg 'wolf::decrypt|decrypt::legacy_xor|H2S_WOLF_ARCHIVES'` (ne pas toucher
      `engines/mv_mz/decryptor.rs`). Gate ; solde attendu ≈ −3 577 lignes.
- [x] **UWF-V — Vérification réelle** (fait le 2026-11-18, `docs/journal/2026-11-18-uwf-v.md` : validé en jeu sur les deux jeux, en anglais ; accents français à examiner à part) (après UWF-6, utilisateur + Claude). L'utilisateur compile et lance l'app
      en dev (`CARGO_BUILD_JOBS=2 pnpm tauri:linux`) ; Claude la pilote par le MCP Tauri sur des copies encore
      empaquetées de とのかじ et 離れでメイド : déchiffrement depuis l'app, annulation puis reprise, ouverture,
      quelques segments traduits, export appliqué sur la copie. L'utilisateur vérifie en jeu que la traduction
      s'affiche. Résultats au journal.

**Preuves attendues.** Gate complet vert à chaque étape (nombres au journal) ; aucun test existant modifié ;
`detect_engine` inchangé ; `rg 'unwolf::' src-tauri/src` ne rend que `engines/wolf/unpack.rs` ; aucune
dépendance par chemin ou Git vers unwolf dans `src-tauri/Cargo.toml` ; `rg UberWolf src/locales` ne rend que des phrases de recours ; UWF-0 et UWF-V
consignés.

## Plan — DD : mise en commun des doublons, front et back (2026-11-17, Claude ; relu par Fable le 2026-11-17) — VALIDÉ par l'utilisateur le 2026-11-17 (DD-D1 à DD-D8 et points tranchés) ; exécution confiée à une session cloud

**Source.** Audit `docs/audit/2026-11-17-audit-doublons.md` sur `main` @ `1f2b841` (numéros B*, C*, P*, F*, D*). Les
`fichier:ligne` valent pour ce commit ; chemins Rust relatifs à `src-tauri/src/`, sauf mention. Objectif : remplacer
le code répété par des fonctions communes que chaque usage adapte, en commençant par la mise en page du texte.

**Exécution.** Préalable : audit, plan et brief (`docs/plans/2026-11-17-brief-cloud-dd.md`) poussés sur `main`. Une
session cloud (Fable) enchaîne les lots jusqu'aux PR, sans fusion ; Claude vérifie en local (section V) ;
l'utilisateur fusionne. Aucun build ni test sur le poste de l'utilisateur (leçons des 2026-10-25 et 2026-10-30).

### Décisions (DD-D1 à DD-D8 : recommandations validées par l'utilisateur le 2026-11-17)

- **DD-D1 — Ordre et branches.** Deux chaînes empilées : le premier lot vise `main`, chaque PR suivante la branche du
  lot précédent.
  - Back : **L4 → L2 → L1 → L5 → L3**. L4 d'abord : `debug_inject_file` appelle `fitted_lines`, `split_fitted` et
    `with_font_prefix` (`commands/export.rs:1415-1432`) ; la supprimer évite à L1 d'adapter un appel mort. Ces trois
    fonctions restent (`write_export` les appelle). L2 est court et sûr. L5 suit L1, qui retire déjà des
    comparaisons de moteur. L3 suit L2, qui touche aussi `engines/wolf/extractor.rs` (B5).
  - Front : **L6 → L7**. Aucun fichier de code en commun avec la chaîne back ; seul `CHANGELOG.md` est modifié par
    les deux (L4, L6) : petit conflit possible à la fusion.
- **DD-D2 — Comportement.** Aucun changement, sauf deux exceptions voulues : la commande `debug_inject_file` disparaît
  (L4) ; aux 24 sites F1 du front (L6-1), le texte affiché d'une erreur de type `Error` ne commence plus par
  « Error: » (le toast de la terminologie en est l'exemple visible). Les messages d'erreur renvoyés par le back
  restent identiques (`src/lib/projectError.ts` en lit certains). (Point tranché 3.)
- **DD-D3 — Tests existants.** Aucun test existant modifié ni supprimé, lignes `use` comprises. Tout élément déplacé
  que des tests importent ou écrivent en entier garde un `pub use` à son ancien chemin dans `engines/mv_mz/layout/`
  (`fit.rs`, `font.rs`, `plan.rs`…) : par exemple `tests/text_fit.rs:19-20`, `tests/real_game_coverage.rs:61-62`,
  `:102-109`, et `tests/e2e_project_flow.rs:1177`, qui écrit `…::mv_mz::layout::fit::Overflow::NewPage` hors ligne
  `use`. Ajouter des tests est permis et attendu. (Point tranché 4.)
- **DD-D4 — Champs `wolf_*` des réglages.** Gardés tels quels dans `TextFitSettings` et en base, lus par l'adaptateur
  Wolf. Aucun changement d'IPC ; `TextFitDialog.tsx` n'est pas touché par L1.
- **DD-D5 — Forme du `TextBox`.** Trait à dispatch **statique** (génériques, pas de `dyn`), adaptateur choisi par un
  seul `match` sur le moteur dans la couche commande. Compatible avec ADR-006, qui rejette les objets-trait pour le
  dispatch moteur. Nouvel ADR-009.
- **DD-D6 — Hors chantier.** B2 (`engines/wolf/decrypt/` sera supprimé par UW-R). Repli de langue `"fr"`
  (`commands/translate.rs:143`, `:290`) : correctif séparé, non planifié ; L5 le garde tel quel. Second passage
  `jscpd`, B9, B10, B12, type d'erreur commun, VX Ace : non.
- **DD-D7 — Git.** En validant ce plan, l'utilisateur autorise branches, commits, push et ouverture des PR. Pas de
  fusion, pas de push forcé, rien sur `main`.
- **DD-D8 — Suivi.** La session cloud ne modifie ni `tasks/todo.md` ni `tasks/handoff.md`. Elle tient un journal par
  chaîne (modèle `docs/journal/TEMPLATE.md`, une section par lot) : `docs/journal/2026-11-17-dd-back.md` et
  `docs/journal/2026-11-17-dd-front.md`. Claude coche ce plan et met à jour le handoff en local, après relecture.
  `CHANGELOG.md` : seulement L4 (Removed) et L6 (Fixed).
- **Points tranchés par l'utilisateur le 2026-11-17** (relecture Fable, détails et preuves dans
  `docs/journal/2026-11-17-plan-dd.md`) : (1) imports MZ hors du moteur MZ, voir L1-D et les preuves de L1 ;
  (2) correspondance chaîne → adaptateur en L1, voir L1-D, remplacée en L5-4 ; (3) portée de F1, voir DD-D2 et L6 ;
  (4) `pub use` aux anciens chemins, voir DD-D3. Les quatre recommandations de la relecture sont retenues.

### Règles communes

- **Avant chaque lot** : `AGENTS.md`, `CONTEXT.md`, `tasks/lessons.md` (gate cloud et `lindera.dev`, hook
  `PreToolUse`, fichier écrasé par `cat >`, valeur littérale cherchée avant d'être retirée), partie de l'audit du lot.
- **Constat « supposé »** (audit §7, marqué ci-dessous) : le vérifier d'abord ; s'il est faux, le retirer du lot, le
  noter au journal, continuer.
- **Gate complet** (chaque lot back ; une fois en fin de chaîne front) : `cargo fmt --manifest-path
  src-tauri/Cargo.toml -- --check` ; `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked --
  -D warnings` ; `cargo test --manifest-path src-tauri/Cargo.toml --locked --no-fail-fast` ; `pnpm typecheck` ;
  `pnpm lint` ; `pnpm test`. **Gate front** (chaque lot front) : les trois commandes `pnpm`. Nombres au journal
  (tests réussis, en échec, ignorés ; avertissements).
- **Preuve d'un lot** : gate vert ; preuves du lot ; aucun test existant modifié hors DD-D3
  (`git diff --name-status <base>...HEAD -- src-tauri/tests '*.test.ts' '*.test.tsx'` ne montre que des ajouts, et
  le diff des modules `mod tests` est relu) ; solde de production (`git diff --stat`) négatif ou justifié.
- **Commits et PR** : un commit par étape logique, message en anglais (`refactor(...)`), ligne `Co-Authored-By`
  demandée par la session. PR en français : contenu, preuves, nombres du gate, limites.

### Règles d'arrêt

- **Arrêt du lot et de la suite de sa chaîne** si : un test existant doit changer hors DD-D3 ; un test de
  caractérisation (L1-0, L3-1, L5-1) change de résultat ; un comportement change hors DD-D2 ; le gate reste rouge
  après 3 tentatives de correction ; une décision de conception non prévue ici apparaît.
- Après un arrêt : passer à l'autre chaîne si elle n'est pas finie, puis s'arrêter. Au journal : point exact, cause,
  options.
- Accès réseau manquant (par exemple `lindera.dev`) : arrêter et le signaler. Un build `DOCS_RS=1` ne vaut pas gate.

### L4 — Supprimer `debug_inject_file` (back, PR 1 → `main`, branche `refactor/dd-l4-remove-debug-inject`)

- [ ] L4-1. `rg 'debug_inject_file|debugInjectFile' src src-tauri/src src-tauri/tests` ne trouve que la définition
      (`commands/export.rs:1346`) et l'enregistrement (`lib.rs:16`, `:100`). Sinon, arrêt.
- [ ] L4-2. Supprimer la commande, son import, son entrée dans `generate_handler!`, puis le code qui ne servait qu'à
      elle (repéré par `clippy` `dead_code`, chaque cas vérifié avec `rg`).
- [ ] L4-3. `CHANGELOG.md`, `[Unreleased]`, Removed : commande interne sans interface. Les anciens journaux restent.
- [ ] L4-4. Gate complet.
- **Preuves** : `rg debug_inject_file src src-tauri/src src-tauri/tests` = 0 ; tests d'export verts
  (`tests/export_game_update.rs`, `export_debug.rs`, `text_fit.rs`, `e2e_project_flow.rs`).

### L2 — Clones exacts du back (back, PR 2 → L4, branche `refactor/dd-l2-exact-clones`)

- [ ] L2-1. B3 : les deux scissions récursives de `llm/split.rs` (`:121-149`, `:194-222`) → une `async fn` commune
      (`Box::pin` si nécessaire). Le compteur et le log voisins restent en place.
- [ ] L2-2. B5 : `extract_wolf_project` (`engines/wolf/extractor.rs:512-560`) réécrit comme aplatissement
      d'`extract_all_wolf` (`:175`).
- [ ] L2-3. B6 : `utils::time::civil_now()` commun à `unix_timestamp_to_date_str` (`core/report.rs:436-460`) et
      `now_iso8601` (`utils/time.rs:4-26`), chacun gardant son `format!`. Ajouter un test du calcul de date (aucun).
- [ ] L2-4. B11 (supposé) : `commands/coverage.rs:477-487` appelle `insert_source_file` (`commands/project.rs:996`),
      seulement si les deux INSERT sont identiques.
- [ ] L2-5. Gate complet.
- **Preuves** : `test_response_format_triggers_split`, `test_split_partial_success` (`llm/pipeline.rs:1821`, `:1908`)
  et les tests d'`extract_wolf_project` (`extractor.rs:785`, `:809`, `:1070`) verts sans changement ; solde de
  production négatif (environ 100 lignes, estimation de l'audit sans B2).

### L1 — Mise en page du texte commune, `TextBox` (back, PR 3 → L2, branche `refactor/dd-l1-text-box`)

Référence : audit §2. Trois différences que l'adaptateur Wolf **préserve** (§2.3) : « tient déjà » (MZ teste le
texte intact, Wolf recoupe toujours) ; `Overflow::Leave` (MZ rend le texte tel quel, Wolf recoupe quand même) ; quand
réduire (MZ sur tout débordement, Wolf seulement sur trop de lignes).

API appelée par des tests existants, donc gardée (ancien chemin, au besoin par `pub use` : DD-D3 ; nom ; signature) :
`mv_mz::layout::fit::fit_message` et ses types ; `mv_mz::layout::plan::FitOverride` ; `mv_mz::layout::font` ;
`wolf::layout::fit::{fit_message, measure_budget}` ;
`core::text_fit::{TextFitSettings, load_settings_for_engine, enabled_kinds}`, avec `default_for(&str)` et
`validate_wolf` (réexportés par `core/text_fit/mod.rs`). Un module de test suit son fichier déplacé sans changement.

- [ ] L1-0. **Corpus de caractérisation**, commit séparé avant tout déplacement : `src-tauri/tests/text_fit_corpus.rs`
      compare à un attendu versionné (`src-tauri/tests/fixtures/text_fit_corpus/*.json`) ce que rendent les commandes
      (`open_project`, `update_segment`, `set_text_fit`, `scan_text_fit`, `preview_text_fit`, `export_project`) :
      - MZ : fixture `tests/fixtures/mv_mz/mz_fit`, réglages `Reflow`/`Keep` × `Shrink`/`NewPage`/`Leave`, messages et
        descriptions ; texte rendu et issue par `preview_text_fit` ;
      - Wolf : jeu synthétique bâti comme `wolf_export_rewraps_messages_when_text_fitting_is_on`
        (`tests/e2e_project_flow.rs:1102`), un message par carte, sans police, budget fixé (`wolf_width_em`,
        `wolf_max_lines`, `wolf_base_font_size`). Cas : tient déjà, recoupe, réduction `\f[n]`, trop de lignes, mot
        trop large, préfixe `@N⏎`, code de taille sans taille de base, codes de position, `Leave`. `preview_text_fit`
        ne sert que MZ : texte rendu lu dans le `.mps` exporté ; issue lue dans les lignes du scan, qui omettent `Fits`
        et `Rewrapped` (comparer alors texte exporté et traduction) ;
      - le scan des deux moteurs : compteurs, lignes notables, caractères absents.
      Aides privées de `tests/e2e_project_flow.rs` (`wolf_v2_map`, `write_wolf_v2_basic_data`, `mock_app`,
      `zip_entries`) recopiées, sans toucher ce fichier ; UUID remplacés par un rang stable. L'attendu est écrit par le
      test (variable d'environnement, par exemple `H2S_BLESS_CORPUS=1`) sur la base du lot, commité, puis figé.
- [ ] L1-A. **Déplacements purs** vers `core/text_fit/` : `core/text_fit.rs` → `settings.rs` ; `font.rs` (C2),
      `wrap.rs` (C3) ; dans `mod.rs`, `LineBreaks`, `Overflow`, `FitOutcome` (C1, `mv_mz/layout/fit.rs:23-106`) et
      `FitCounts` (C12, `commands/text_fit.rs:392`) ; forme neutre des jetons (C4) dans `token.rs`. Les règles MZ des
      jetons (`\{ \}` ±12, `mv_mz/layout/text.rs:280-287` ; `ICON_ADVANCE`, `:15`) restent dans
      `engines/mv_mz/layout/`. Gate complet, corpus identique.
- [ ] L1-B. **Trait et échelle commune** (`core/text_fit/fit.rs`) : trait `TextBox` (points d'adaptation de l'audit
      §2.5 : `skip_reason`, `as_translated`, `rewrap`, `verdict`, `size_code`, `shrinkable`, `paginate`,
      `leave_keeps_text`, avec des défauts) et une seule fonction d'échelle (C5, C6). Adaptateurs `MzTextBox`
      (`engines/mv_mz/layout/`) et `WolfTextBox` (`engines/wolf/layout/`). Les signatures peuvent s'ajuster, pas les
      points d'adaptation ni les trois différences. Les deux `fit_message` (`mv_mz/layout/fit.rs:731`,
      `wolf/layout/fit.rs:272`) appellent l'échelle ; `fit_description` (`mv_mz/layout/fit.rs:879`) aussi si le corpus
      ne change pas, sinon il reste tel quel (le noter). Gate complet, corpus identique.
- [ ] L1-C. **`MeasuredTextBox`** : `measure_budget` (`engines/wolf/layout/fit.rs:94-119`) généralisé dans
      `core/text_fit/measured.rs`, découpage en jetons fourni par le moteur ; Wolf l'utilise. Tests unitaires avec un
      découpage factice, sans moteur.
- [ ] L1-D. **Couche commande** : boucle de scan et résumé (C8, C12 ; une seule constante `MAX_ROWS`, aujourd'hui
      `commands/text_fit.rs:447` et `commands/wolf_text_fit.rs:20`) ; chargement de la police (C9 ; seule la recherche
      du fichier reste au moteur) ; drapeau « langue sans espaces » (C10) ; réglages reçus ou enregistrés (C11). Un
      seul `match` sur le moteur remplace les `== "wolf"` de `get_text_fit`, `scan_text_fit`, `set_text_fit`
      (`commands/text_fit.rs:344`, `:457`, `:580`) et le `!= "mv_mz"` de `:108`. Retirer de
      `core/text_fit/settings.rs` le `if engine == "wolf"` de `default_for` (`:61`) et le `match` d'`enabled_kinds`
      (`:355-356`) : défauts et catégories viennent de l'adaptateur. `MvTextBox` : **non** (aucun cas réel ; MV reste
      refusé, `commands/text_fit.rs:131-135`).
      - **Correspondance chaîne → adaptateur** (point tranché 2) : `default_for(&str)`, `load_settings_for_engine`
        et `enabled_kinds` gardent leurs signatures (DD-D3) ; elles passent par **une seule** fonction documentée de
        `core/text_fit/settings.rs` qui associe le nom de moteur stocké en base à l'adaptateur. Aucune autre chaîne
        de moteur dans `core/text_fit/`. L5-4 la remplace par `Engine::from_db_str`.
      - **Imports MZ hors du moteur MZ** (point tranché 1) : `FitOverride` et `StoredOverride`
        (`mv_mz/layout/plan.rs`, données neutres faites de `LineBreaks`/`Overflow`) vont dans `core/text_fit/`, avec
        `pub use` à l'ancien chemin (DD-D3) ; `core/report.rs` n'importe plus `is_fitted_segment` de MZ et passe par
        l'adaptateur ; `state.rs` et `commands/wolf_text_fit.rs` n'importent plus que `core/text_fit/`.
        `commands/text_fit.rs` (`:20-28`, géométrie, plan, aperçu MZ) et `commands/qa.rs:8` (`is_fitted_segment`)
        gardent leurs imports MZ, qui relèvent de la couche commande MZ ; le journal les liste.
- [ ] L1-E. **Docs** : `docs/adr/ADR-009.md` (base commune, adaptateurs, dispatch statique, lien avec ADR-006, ajout
      d'un moteur) ; `CONTEXT.md` (module `core/text_fit/`) ; terme `TextBox` dans le vocabulaire de `CLAUDE.md` et
      `CONTEXT.md`.
- [ ] L1-F. Gate complet.
- **Preuves** (depuis la racine du dépôt) :
  - corpus identique au commit L1-0 ;
  - `rg 'mv_mz::layout' src-tauri/src/core src-tauri/src/engines/wolf src-tauri/src/state.rs
    src-tauri/src/commands/wolf_text_fit.rs` = 0, commentaires de doc compris (`engines/wolf/layout/text.rs:4`) ;
    `rg -l 'mv_mz::layout' src-tauri/src --glob '!src-tauri/src/engines/mv_mz/**'` ne liste que
    `commands/text_fit.rs` et `commands/qa.rs` (24 lignes dans 10 fichiers sur `1f2b841` ; point tranché 1) ;
  - `rg 'engine ==|"wolf"|"mv_mz"' src-tauri/src/core/text_fit` ne trouve que la fonction de correspondance de
    L1-D et les modules de test (point tranché 2) ;
  - tests unitaires de `mv_mz/layout/`, `wolf/layout/`, `wolf/line_breaks.rs`, `core/text_fit` verts sans changement
    hors DD-D3.

### L5 — Contexte de projet et moteur typé (back, PR 4 → L1, branche `refactor/dd-l5-project-context`)

- [ ] L5-1. Test de caractérisation des erreurs : projet inconnu, moteur inconnu en base. Messages renvoyés figés (le
      front en lit, `src/lib/projectError.ts`).
- [ ] L5-2. `Engine::from_db_str`, inverse d'`Engine::db_str` (`engines/detector.rs:28`), livré avec ses consommateurs
      (retiré en Phase 8 faute d'usage). Un seul enum pour le moteur de projet ; celui de
      `llm/tokenizer.rs:92` (variantes de tokenisation, dont `WolfMessage`) reste distinct s'il représente autre
      chose, à justifier au journal.
- [ ] L5-3. B7 : `ProjectContext::load(pool, project_id)` (projet, moteur typé, chemins, langues) remplace les
      `… FROM projects WHERE id = ?` de `commands/` (24, recompté) et les copies de la liste des `source_files`. Les
      requêtes de `core/` (5 selon l'audit) ne changent que si le gain est net. Le repli `"fr"` reste (DD-D6).
- [ ] L5-4. B8 : les comparaisons de chaîne du moteur passent par l'enum quand la valeur vient du projet. Les
      `file_type` restent sur `FileClass` (ADR-006). La fonction de correspondance de L1-D
      (`core/text_fit/settings.rs`) passe par `Engine::from_db_str` ; signatures publiques inchangées (DD-D3).
- [ ] L5-5. Gate complet.
- **Preuves** : messages du test L5-1 identiques ;
  `rg '(==|!=) "(wolf|mv_mz|vx_ace)"|"(wolf|mv_mz|vx_ace)" =>' src-tauri/src | wc -l` en forte baisse entre la base du
  lot et la fin (37 sur `1f2b841`, tests en ligne compris ; le motif de l'audit en compte 33).

### L3 — Parcours des commandes Wolf (back, PR 5 → L5, branche `refactor/dd-l3-wolf-sites`)

- [ ] L3-1. Caractérisation, par de nouveaux tests : sur les jeux Wolf synthétiques des tests existants, segments
      extraits (clé, source) et octets de l'injection d'une traduction connue.
- [ ] L3-2. B4 : un itérateur de sites de message (commandes 101 et 102 ; clé `{préfixe}/{cmd}[/choices/{i}]`), pris
      par `engines/wolf/extractor.rs:287-331`, `:451-494` et `engines/wolf/injector.rs:180-220`, `:477-515`, sur le
      modèle de `engines/wolf/integrity.rs:33-50`. `integrity.rs` n'est pas modifié (contrôle indépendant).
- [ ] L3-3. Gate complet.
- **Preuves** : caractérisation L3-1 identique ; tests Wolf de `tests/e2e_project_flow.rs` verts.

### L6 — Front, petits doublons (front, PR 6 → `main`, branche `refactor/dd-l6-front-small`)

- [ ] L6-1. F1 (chemins de L6 relatifs à `src/`) : `String(err)` → `errorMessage` (`lib/utils.ts:9`) hors `lib/`.
      24 sites : `rg 'String\((err|error|e)\)' src --glob '!src/lib/**' --glob '!*.test.*'` en trouve 25, dont
      `hooks/useAppHandlers.ts:149`, qui analyse le texte (`integrityIssuesOf`) et reste tel quel. Changement voulu
      (DD-D2) : à ces 24 sites, une erreur de type `Error` s'affiche sans « Error: » ; une chaîne reste identique.
      Test de régression : le toast de `features/terminology/TerminologyWorkspace.tsx:230` ne commence plus par
      « Error: ». Le journal liste les 24 sites.
- [ ] L6-2. F5 : `openResyncDialog` et `applyResync` (`stores/resync.ts:28-57`) passent par un `runResync(projectId,
      apply)` interne ; `components/ResyncDialog.test.tsx` inchangé.
- [ ] L6-3. F6 : doublons locaux, en fonctions ou composants locaux au fichier (sauf usage dans plusieurs fichiers) :
      section repliable (`components/TextCoverageDialog.tsx`), sélecteur de langue
      (`components/settings/LanguageSettings.tsx`), bouton « ouvrir un jeu » (`components/editor/ProjectList.tsx`),
      `components/AppDialogs.tsx:91-96` et `:132-137`, format `mm:ss` (`components/AppToolbar.tsx:72-73`, `:98-99`).
- [ ] L6-4. F7 (supposé) : `ToolbarButton({ icon, busy })` local à `components/AppToolbar.tsx`.
- [ ] L6-5. F8 (supposé) : supprimer `PipelineBatchMetrics` (`lib/types.ts:443`) s'il n'est importé nulle part ;
      importer `CoverageCoreWarning` (`lib/types.ts:623`) au lieu de sa copie dans `TextCoverageDialog.tsx`.
- [ ] L6-6. D9 : un alias pour `TerminologyScope | "both"` (`features/terminology/api.ts:85`,
      `TermTranslateDialog.tsx:49`, `:162`).
- [ ] L6-7. `CHANGELOG.md`, `[Unreleased]`, Fixed : les messages d'erreur affichés (toasts et bandeaux) ne
      commencent plus par « Error: », par exemple dans la terminologie. Gate front.
- **Preuves** : gate front vert ; test du toast ; tests existants inchangés.

### L7 — Front, API typée et moteur typé (front, PR 7 → L6, branche `refactor/dd-l7-front-api`)

- [ ] L7-1. F2 : modules d'API typée par domaine dans `src/lib/api/` (projet, export, couverture, mise en page,
      réalignement, QA, LLM…), sur le modèle de `src/features/terminology/api.ts`, qui reste en place. Mêmes noms de
      commandes et mêmes arguments : les tests qui simulent `invoke` passent sans changement.
- [ ] L7-2. F3 : type `Engine` et un prédicat par capacité (couverture, mise en page, pilote) dans le nouveau fichier
      `src/lib/engine.ts`, à la place des comparaisons `engine ===` / `!==`. Un test par prédicat, qui reproduit
      exactement les conditions actuelles.
- [ ] L7-3. F4 : hook `useCoalescedSegmentUpdates(apply)` pour `src/components/editor/SegmentGrid.tsx:224-236` et
      `GlobalSearchResults.tsx:77-97`. `applySegmentUpdates` va dans `src/lib/` et reste exporté par
      `SegmentGrid.tsx` (`SegmentGrid.test.tsx:48` l'importe de là). Chemin chaud de la grille : mesure réelle en V5.
- [ ] L7-4. Gate front, puis gate complet (fin de la chaîne front).
- **Preuves** (depuis la racine) : `rg 'invoke(<|\()' src --glob '!*.test.*' --glob '!src/test/**'
  --glob '!src/lib/api/**' --glob '!src/features/*/api.ts'` = 0 (43 lignes dans 20 fichiers sur `1f2b841`) ;
  `rg '(===|!==) "(wolf|mv_mz)"' src --glob '!*.test.*' --glob '!src/lib/engine.ts'` = 0, ou chaque reste justifié au
  journal (16 lignes sur `1f2b841`, dont `lib/constants.ts:93` et `components/AppDialogs.tsx:170`, hors des trois
  capacités).

### V — Vérification locale (Claude, avec l'utilisateur, après la session cloud)

- [x] V1. Relire chaque PR : périmètre, diff, tests existants intacts (hors DD-D3), nombres du gate, journaux.
      Renvoyer les écarts à la session cloud avant toute fusion. Fait le 2026-11-17 (PR #34 à #40) : aucun changement
      de comportement trouvé ; constats de qualité et trous du corpus dans `docs/journal/2026-11-17-dd-verification.md`.
- [ ] V2. Exports de référence **avant**, depuis `main` : un jeu MZ de `test/` et un jeu Wolf déchiffré, mise en page
      active, archives hors Git. Le binaire compilé par l'utilisateur sur `914d871` convient (code inchangé jusqu'à
      `1f2b841`), après vérification (leçons des 2026-10-29 et 2026-10-30).
- [x] V3. Sans objet depuis la fusion du 2026-11-18. ~~Avec l'accord de l'utilisateur, une branche locale de test qui réunit les deux bouts de chaîne.~~
      L'utilisateur compile quand il le décide (leçon du 2026-10-30) ; Claude ne lance l'app qu'ensuite.
- [ ] V4. Exports **après**, mêmes jeux et réglages : fichiers identiques octet pour octet ; scan : mêmes compteurs.
- [~] V5. Grille : 12 423 segments, environ 19 ms par frame, aucune zone blanche, comme le 2026-10-30 (F4). 2026-11-19 : 0 zone blanche ; 61-98 ms p50 sur une autre machine (plancher 33 ms) : non concluant sans mesure d'avant DD sur la même machine (avec V2/V4). `docs/journal/2026-11-17-dd-verification.md`.
- [x] V6. Toast d'erreur de la terminologie sans « Error: » (F1) ; relire au diff de L6 les 23 autres sites. 2026-11-19 : relecture des 29 sites `errorMessage` faite, test vert ; non provoqué dans l'app réelle (voir journal).
- [x] V7. Suivi : cocher ce plan, `tasks/handoff.md`, journal de la vérification. Fusion par l'utilisateur dans l'ordre
      des chaînes, chaque PR repointée vers `main` avant sa fusion. **Fait le 2026-11-18** à la demande de
      l'utilisateur (« fusionne les PR DD dans l'ordre »), par Claude : back #34 (`524fb46`), #36 (`a450f83`), #37
      (`97099d0`), #38 (`3aa1a3d`), #39 (`b421543`) ; front #35 (`5ac3426`), #40 (`e7fe775`) ; fusions sans conflit,
      `CHANGELOG.md` réunit les deux chaînes. V2 à V6 **non exécutées** avant fusion (essais réels) ; les branches
      DD sont gardées (suppression avec l'accord de l'utilisateur).
- [x] V8. **Carte du code** (demandée par l'utilisateur le 2026-11-17) : Claude, en local, documentation seulement,
      après les fusions, depuis `main` à jour ; branche `docs/dd-code-map`, PR avec l'accord de l'utilisateur.
      `docs/architecture.md` réécrit en carte (pas de fichier concurrent) : rôle des modules (`commands/`, `core/`,
      `llm/`, `engines/`, export, `src/stores/`, `src/lib/api/`, `src/features/`), parcours (ouvrir → extraire →
      traduire : pipeline, TM, QA → exporter : intégrité, mise en page, réinjection), points d'entrée, « où changer
      quoi » (moteur, règle QA, commande IPC, adaptateur `TextBox`), règles à ne jamais casser avec renvoi aux ADR ;
      pas de liste de fonctions ; périmé retiré (système de licence, WolfX prévu). `CONTEXT.md` à jour (mise en page,
      resync, terminologie, `WolfSources`, `ProjectContext`, API typée) et pointant vers la carte sans la recopier.
      Carte pointée depuis `CLAUDE.md` et `AGENTS.md`, avec dans `AGENTS.md` la règle : tout lot qui déplace une
      frontière de module met la carte à jour dans la même PR. Vérification : chaque chemin et nom cité existe (`rg`,
      `ls`), relu contre `main`. **Fait le 2026-11-18** (Claude, branche `docs/dd-code-map`) : `docs/architecture.md`
      réécrit en carte (deux cartographies en lecture seule puis vérification de chaque chemin et symbole cités :
      aucun manquant) ; `CONTEXT.md` (section Architecture remplacée par un renvoi et des repères ; ADR-006 et
      ADR-007 ajoutés au résumé) ; renvois dans `CLAUDE.md` et `AGENTS.md`, règle de mise à jour dans `AGENTS.md`.

## Plan — FP : préfixe de visage Wolf `@N⏎` ancré en tête (2026-10-30, Claude) — VALIDÉ par l'utilisateur (« corrige @1 ») ; FP-1 à FP-6 faits en session cloud, PR #33 fusionnée (`914d871`) ; FP-7 vérifié le 2026-10-30 — TERMINÉ

**Défaut constaté (2026-10-30, app réelle, トロイメライ `CommonEvent.dat`).** Un message Wolf v3 commence par
`@N⏎`, le numéro du portrait affiché. Ce préfixe n'est reconnu qu'en tête du message (`RE_FACE_PREFIX`,
`engines/wolf/layout/text.rs:23`). Aujourd'hui, il est tokenisé (`⟦ph_0⟧`, `engines/wolf/placeholders.rs:43`),
puis envoyé au LLM, qui peut le déplacer : `@1⏎「\cself[8]」⏎を失った。` est devenu
`Lost \cself[8]「@1⏎」.`. `Tokenizer::validate` ne vérifie que la présence, `rebreak` n'est pas appliqué
(nombre de blocs différent), et la QA donne 100 : le placeholder est présent, mais pas à sa place.
Concerne Wolf seulement : aucun autre moteur n'a de code ancré en tête.

**Principe.** Le LLM ne voit plus jamais le préfixe : il est détaché avant la tokenisation, puis remis en
tête après la restauration. Une règle QA critique couvre les cibles écrites autrement (saisie manuelle,
suggestion TM appliquée à la main, anciennes traductions).

**Vérifié avant le plan (grep)**
- Un seul chemin de restauration hors tests : `llm/split.rs:178` (`Tokenized::restore`).
- La relance sémantique (`semantic_retry.rs`) passe par `llm_translate_with_split`, donc par ce même chemin.
- Aucun appel à `Tokenizer::restore` ni à `Tokenizer::validate` hors des tests.
- La TM du pipeline ne s'applique que sur une correspondance exacte du hash de la source, préfixe compris
  (`pipeline.rs:506`). Une source `@2` ne reçoit donc jamais une cible `@1`.
- Le run LLM du 2026-10-30 n'a rien écrit dans la TM.
- Données existantes : les trois projets ont 0 segment traduit. Aucune migration ni réparation n'est nécessaire.

**Étapes**
- [x] **FP-1 — Tokenizer (`llm/tokenizer.rs`).** Fait (2026-10-30, cloud). `Tokenized::face_prefix`,
  détaché par `split_face_prefix` avant tout le reste pour `Wolf`/`WolfMessage`, remis en tête après
  `rebreak`. Une réponse vide reste vide (sinon `@1⏎` seul passait le filtre « cible vide » du pipeline).
  Alternative `^@\d+\n` de `RE_WOLF` **retirée** : seul `tokenize` l'utilise, elle aurait fait d'un second
  `@N⏎` un placeholder, et le `PH_RE_WOLF` du front ne l'a jamais contenue (justification dans le journal).
  Seul chemin de restauration revérifié par grep : `llm/split.rs:178`.
  Plan d'origine : Ajouter un champ `face_prefix: String` à `Tokenized`
  (vide si aucun).
  - Dans `Tokenizer::tokenize`, pour `Engine::Wolf` et `Engine::WolfMessage`, appeler `split_face_prefix`
    **avant** tout le reste (protection des bords, retours souples, regex), puis tout traiter sur le corps.
  - `Tokenized::restore` : restaurer et appliquer `rebreak` sur le corps, puis préfixer `face_prefix`.
  - L'alternative `^@\d+\n` de `RE_WOLF` devient inatteignable par `tokenize`. La garder avec un commentaire
    qui le dit (elle sert de référence pour `PH_RE_WOLF` côté front), ou la retirer : à décider et justifier.
  - Effet de bord voulu : `protect_edge_decoration` voit désormais le corps, donc `@1⏎-----エネミー` protège
    ses tirets.
  - Mettre à jour toutes les constructions littérales de `Tokenized`.
- [x] **FP-2 — Tests du tokenizer.** Fait : 5 tests ajoutés dans `tokenizer.rs` (dont la réponse vide et
  `@1⏎-----エネミー`), 1 adapté ; 2 tests de `placeholders.rs` réécrits (préfixe dans `face_prefix`, `map`
  vide, restauration identique), 1 assertion ajoutée. `line_breaks.rs` inchangé (ses tests passent).
  - Le préfixe n'apparaît ni dans `text` ni dans `map`.
  - Une réponse sans préfixe est restaurée avec le préfixe en tête.
  - Message à retours souples avec préfixe : `rebreak`, puis préfixe, sur le cas `@2⏎魚淫さん：⏎…`.
  - `@10⏎` (deux chiffres).
  - Message sans préfixe : comportement inchangé.
  - Adapter `placeholders.rs` (vers les lignes 160-185, qui attendent `@2⏎` dans la map), les tests
    `WolfMessage` de `tokenizer.rs` et ceux de `line_breaks.rs` si besoin.
- [x] **FP-3 — Règle QA (`core/qa.rs`).** Fait : `check_face_prefix`, segments Wolf seulement ; 6 tests
  (un par cas, cas sans erreur, MV/MZ, champ de base, clé, pénalité, criticité, libellés). Branché dans
  `report.rs` (+1 test), `types.ts`, `QAPanel` (+4 cas Vitest), i18n fr/en (`qaPanel`, `llmRun.qaTypes`,
  `pilot.qaError`). Nouveau `QaError::MisplacedFacePrefix { expected, found }`, critique,
  pénalité 25 (comme `MissingPlaceholder`), pour les projets Wolf. Cas couverts :
  - préfixe de la source absent de la tête de la cible ;
  - préfixe présent ailleurs que en tête ;
  - `N` différent ;
  - préfixe dans la cible alors que la source n'en a pas.

  Tests unitaires pour chacun. Brancher partout où `MissingPlaceholder` l'est déjà : `type_key`, `penalty`,
  `is_critical`, `report.rs` (libellé, couleur, filtre), union TS de `src/lib/types.ts`, libellé `QAPanel`,
  clés i18n fr et en.
- [x] **FP-4 — Pipeline.** Fait : 3 tests avec faux fournisseur et base SQLite (sans préfixe → persisté
  `@1⏎…`, `translated` ; `@1⏎` au milieu → `needs_review` + `MisplacedFacePrefix` ; réponse vide → échec,
  rien d'écrit). Test WR-E6 adapté (sa réponse simulée n'a plus de `⟦ph_0⟧`). Test d'intégration d'un run Wolf avec un faux fournisseur qui renvoie une
  traduction sans préfixe : le segment persisté commence par `@1⏎`, et la QA ne signale rien. Second cas :
  un faux fournisseur qui renvoie un texte contenant `@1⏎` au milieu (ancien comportement) déclenche la
  règle FP-3.
- [x] **FP-5 — Docs.** Fait : `CHANGELOG.md` (Fixed), `docs/journal/2026-10-30-wolf-face-prefix.md`,
  leçon dans `tasks/lessons.md`. Une ligne `CHANGELOG.md` (Corrigé) et un journal
  `docs/journal/2026-10-30-wolf-face-prefix.md`.
- [x] **FP-6 — Gate (cloud).** Vert le 2026-10-30 sur l'arbre final : `cargo fmt --check` propre ;
  `cargo clippy --all-targets -- -D warnings` 0 avertissement ; `cargo test --no-fail-fast` 841 OK /
  0 échec / 15 ignorés (lib 768) ; `pnpm typecheck` OK ; `pnpm lint` 0 erreur (10 avertissements, tous
  dans des fichiers non touchés) ; `pnpm test` 195/195 (42 fichiers). PR vers `main`, sans fusion.
  Plan d'origine : `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
  `pnpm typecheck`, `pnpm lint`, `pnpm test`. Branche `fix/wolf-face-prefix` et PR vers `main`, sans fusion.
- [x] **FP-7 — Essai réel (Claude en local, pont MCP, après fusion).** Fait le 2026-10-30 : lignes 2 à 4 de `CommonEvent.dat` retraduites par Ollama `gemma4:e4b`. Les trois cibles commencent par `@1⏎`, sans autre `@N⏎` dans le texte. QA à 100, 90 et 90 : les 10 points perdus viennent d'une ligne trop large, aucune erreur de préfixe. Les lignes ont été remises vides (12 423 « untranslated »), et la TM est inchangée (6 entrées, en lecture seule). L'app a été compilée par l'utilisateur avec `CARGO_BUILD_JOBS=2`, sans gel.
  - Retraduire les lignes 2 à 4 de `CommonEvent.dat` (トロイメライ) : chaque cible doit commencer par `@1⏎`,
    avec une QA cohérente.
  - Remettre les lignes vides.
  - Vérifier en lecture seule que la TM n'a rien gagné.

## Plan — FE : lots P2, P3, P5, P6 de l'audit front-end (2026-10-29) (Claude, session cloud)

**Source.** `docs/audit/2026-10-29-audit-frontend.md` (§4, §5, §7, §8, §9, §11). Validé par l'utilisateur le
2026-10-29 : une branche et une PR par lot, empilées, aucune fusion par Claude. Journal :
`docs/journal/2026-10-29-fe-lots.md`.

**Hors périmètre.** P1 (grille), P4 (CSS, polices, chargement différé : validation visuelle requise), G1
(`useFlushSync: false`, mesuré sans gain, abandonné). Configuration du virtualiseur de `SegmentGrid` inchangée
(`useFlushSync`, `overscan`, `estimateSize`). `src/components/ui/` non modifié. Aucun Rust prévu.

**Preuve des gains (leçon du 2026-10-29).** Pas de durée : des comptages déterministes en Vitest (rendus de
`App`, appels IPC), écrits d'abord, rouges sur `main`, verts après le lot.

**Gate de chaque lot.** `pnpm typecheck`, `pnpm lint` (0 erreur), `pnpm test`. Base `main` @ `a7141e4` :
typecheck OK, lint 0 erreur / 10 avertissements, Vitest 158/158.

### P2 — re-rendus globaux (`perf/fe-p2-rerenders`, depuis `main`)

- [x] Tests de comptage d'abord (9 rouges sur `main`) : rendus de `App` sur des événements LLM, un clic de ligne
  et un changement de réglages ; commits de la grille et de la recherche sur l'état LLM ; écritures de la
  recherche ; colonnes de la grille ; cartes du pilote.
- [x] R1 : `useAppHandlers` lit `startTranslation`/`startTranslateAll` par sélecteur fin, `providerConfig` via
  `getState()` dans les handlers.
- [x] R2 : idem dans `SegmentGrid` et `GlobalSearchResults`.
- [x] R3 : `QAPanel` lit lui-même le segment actif ; `App` et `InspectorRail` ne reçoivent plus les textes.
- [x] R4 : suppression de `requestMetrics`, `pipelineMetrics`, de leurs actions, sélecteurs et écouteurs
  (aucun lecteur hors deux tests de cet état, supprimés avec lui).
- [x] R5 : `App` lit `loadSettings` par sélecteur ; `TextFitDialog`, `TextCoverageDialog`, `ResyncDialog` par
  `useShallow`.
- [x] R6 : `handleTabNext` et colonnes stables pendant un filtre ou une recherche ; sélection remise à zéro sans
  nouvel objet quand elle est vide.
- [x] R7 : `GlobalSearchResults` regroupe les `segments-updated` par frame et ne fait rien si aucun résultat
  n'est touché.
- [x] R8 : cartes du pilote mémoïsées (callback stable).
- [x] Gate P2 (2026-10-29) : typecheck OK ; lint 0 erreur / 10 avertissements ; Vitest 165/165. Comptages
  avant/après : `docs/journal/2026-10-29-fe-lots.md`.
- [x] Push, PR vers `main` : [#29](https://github.com/KATBlackCoder/Hoshi2Star/pull/29) (`e166ffa`).

### P3 — IPC (`perf/fe-p3-ipc`, depuis P2)

- [x] Tests de comptage d'abord (9 rouges sur la base) : `get_source_files` / `get_project_stats` /
  `get_segments` après resync, import et `llm/completed` (avec et sans écriture) ; `get_project_stats` aux
  montages de `ProjectList` et à l'ouverture d'un projet restauré ; `get_qa_report` après une sauvegarde ;
  `qa_check_segment` par segment ; lectures parallèles des réglages.
- [x] I1 : suppression de `activeProjectStats` (état, action, sélecteur, appels) ; `get_project_stats` gardé
  pour le toast d'extraction seulement (pas pour un projet restauré).
- [x] I2 : un seul rafraîchissement par événement, centralisé dans `useProjectDataSync` ; suppression des appels
  directs dans `resync.ts`, `PackImportWizard`, `SegmentGrid` et `GlobalSearchResults`.
- [x] I3 : pas de rechargement après un `completed` sans écriture ; sinon resynchronisation sans démonter la
  liste (le backend écrit aussi `qa_score` et répare d'autres lignes, vérifié dans `llm/pipeline.rs`).
- [x] I4/I5 : stats de `ProjectList` sous React Query (un seul résultat, cache jusqu'à une écriture) ;
  `loadAllProjects` ne remplace plus une liste inchangée ; fichiers gardés dans le store.
- [x] I6 : `invalidateSegmentViews` après chaque écriture ; `activeSegmentId` dans la clé `qa-check`.
- [x] I7 : `loadSettings` lit ses clés en parallèle.
- [x] Gate P3 (2026-10-29) : typecheck OK ; lint 0 erreur / 10 avertissements ; Vitest 174/174.
- [x] Push, PR vers `perf/fe-p2-rerenders` : [#30](https://github.com/KATBlackCoder/Hoshi2Star/pull/30) (`0287ff7`).

### P5 — doublons et code mort (`refactor/fe-p5-duplicates`, depuis P3)

- [x] D1 `runTranslation` + `errorMessage` dans `lib/utils.ts`.
- [ ] D2 non fait : aucun gain de lignes (essayé puis annulé), blocs visuels différents d'un dialogue à l'autre.
- [x] D3 `EVENTS`, `scheduleFrame/cancelFrame`, `useTauriEvent` (abonnements liés au montage).
- [ ] D4 non fait : en-têtes et états vides aux classes différentes ; pas de réduction sans changement visible.
- [x] D5 classes de colonnes de la grille dans `columnDef.meta` (recherche et terminologie : colonnes différentes).
- [x] D6 `useExportToFile` réutilisé par `PackExportDialog`, `H2S_FILTER`.
- [x] D7 `renderWithQuery`.
- [x] D8 `ensureModelConfigured`.
- [x] D9 types de terminologie dans `lib/types.ts`.
- [x] D10 fait par P3.
- [x] D11 `StatusBadge` (avec `count`) dans le pied de grille.
- [x] §8 : prop `highlightPlaceholders`, sélecteurs jamais importés, `llmModal.*` et 11 autres clés i18n sans
  lecteur (préfixes dynamiques vérifiés) ; `getProjectLangPair` gardé pour F4.
- [x] Gate P5 (2026-10-29) : typecheck OK ; lint 0 erreur / 10 avertissements ; Vitest 174/174 ; diff −155
  lignes (−107 hors `locales/`).
- [x] Push, PR vers `perf/fe-p3-ipc` : [#31](https://github.com/KATBlackCoder/Hoshi2Star/pull/31) (`ff0a1f2`).

### P6 — défauts fonctionnels (`fix/fe-p6-defects`, depuis P5), un test de régression chacun

- [x] F1 seuils QA : `lib/qaScore.ts` seule source ; filtres inchangés (100/70), couleurs alignées sur eux
  (raison et décision produit restante : journal).
- [x] F2 message d'erreur de « Tout traduire ».
- [x] F3 thème de l'app passé à `<Toaster>` par prop (sans toucher `ui/sonner.tsx`).
- [x] F4 `getProjectLangPair` partout.
- [x] F5 une seule `formatDurationMs` (format du panneau de fichiers gardé, pilote légèrement changé).
- [x] F6 `relativeDate` et l'`aria-label` de `ScanProgress` en i18n fr/en.
- [x] F7 textes du segment actif complétés par la grille (ouverture depuis l'ajustement du texte).
- [x] Gate P6 (2026-10-29) : typecheck OK ; lint 0 erreur / 10 avertissements ; Vitest 187/187 (test
  existant de `ScanProgress` restauré, voir journal).
- [x] Push, PR vers `refactor/fe-p5-duplicates` : [#32](https://github.com/KATBlackCoder/Hoshi2Star/pull/32).
- [x] Corrections après relecture (2026-10-30, demandées par la session de relecture, sur `fix/fe-p6-defects`) :
  - [x] stats de la Bibliothèque rafraîchies après un run qui a écrit puis émis `llm/error` ;
  - [x] `qa-report` rafraîchi une fois, 1,5 s après la dernière sauvegarde (stats et TM tout de suite) ;
  - [x] sauvegarde faite pendant la resynchronisation après un run réappliquée sur son résultat ;
  - [x] gate : typecheck OK ; lint 0 erreur / 10 avertissements ; Vitest 191/191.
- [ ] Après fusion (utilisateur, en local) : essai de 5 minutes listé dans la PR P6.

## Plan — WF : skipper les textes Wolf non traduisibles, règles dans `engines/wolf/filter.rs` (2026-10-29, Claude) — PLAN VALIDÉ le 2026-10-29 (WF-D1 à WF-D6 = recommandations) ; WF-1 à WF-6 faits, PR #27 fusionnée le 2026-10-29 (`585f05b`) ; WF-7 à faire

**Objectif.** Séparer à l'extraction les textes Wolf traduisibles de ceux qui ne le sont pas. Un texte non
traduisible est **skippé** : aucun segment n'est créé, il n'apparaît pas dans l'éditeur, il ne part pas au
LLM, et l'export laisse sa valeur d'origine dans le jeu. Toutes les règles propres à Wolf sont regroupées
dans un nouveau fichier, `src-tauri/src/engines/wolf/filter.rs` (demande de l'utilisateur, 2026-10-29).
`extractor.rs` ne fait plus que les appeler.

**Preuves (2026-10-29, `RAE-PLAN/essais/wolf-filtres-proposes.md`, hors Git).**
- Données : les trois projets en base, à savoir le 3.658 (24 956 segments, classés un par un), とのかじ
  (12 274) et ポンコツ (12 696). Ces deux derniers sont classés par règle, donc leurs étiquettes sont en
  partie circulaires. Tous ont été extraits avec l'ancien `main` `e95bb38`.
- Sur le 3.658, **344 groupes sur 352 sont purs** : un champ de base, un événement commun ou une carte est
  soit entièrement à traduire, soit entièrement à exclure. Les règles décident donc par champ, par
  événement et par carte.
- Règles retenues, sans aucun texte affiché touché dans les trois jeux :

  | Règle | 3.658 | とのかじ | ポンコツ |
  |---|---|---|---|
  | Carte ou événement de débogage | 288 | 82 | 36 |
  | Champ de noms d'événements communs | 0 | 63 (6 champs) | 0 |
  | Doublon « système » | 0 | 230 (9 champs) | 0 |
  | Message d'erreur, motif strict | 0 | 95 | 0 |

- Le motif large des messages d'erreur (`警告` seul) touche deux répliques de l'histoire dans とのかじ
  (`警告、彼女の魔力が急激に上昇しています。`). C'est pourquoi le motif strict est retenu.
- Règles mesurées et **non retenues dans ce lot** :
  - mot-clé dans le nom du champ : 77 textes affichés touchés dans とのかじ ;
  - table de ressources d'après le nom du type : 107 textes touchés dans ポンコツ ;
  - noms repris d'un autre champ : 371 textes touchés dans le 3.658 ;
  - faible diversité : `妊娠率` est affiché ;
  - type de débogage.

**Décisions à valider (recommandation en gras).**
- **WF-D1 — Skip à l'extraction.** Pas de segment, pas d'état « exclu » en base (décision de l'utilisateur,
  2026-10-29). L'export ne touche que les segments existants, donc la valeur d'origine reste.
- **WF-D2 — Seulement les règles fiables à 100 %.** Débogage (cartes et événements), messages d'erreur
  (motif strict), champs de noms d'événements communs, doublons « système ». Les deux règles moins fiables
  (mot-clé dans le nom du champ, table de ressources) viendront dans un lot à part, avec un réglage par
  projet pour réinclure un champ.
- **WF-D3 — Les noms qui servent de clés** (recettes, compétences requises) : **aucun skip automatique**.
  Aucune règle fiable n'a été trouvée ; ils restent extraits.
- **WF-D4 — Un seul fichier de règles.** Les règles Wolf existantes sont **déplacées** dans
  `wolf/filter.rs`, sans changer leur comportement :
  - `is_translatable`, avec les chemins seuls d'UW-4 (`is_resource_path`, `is_lone_path`) ;
  - le saut des événements `X[` et `zz` ;
  - `自動ｼｽﾃﾑ初期化` ;
  - `is_known_translatable_field` ;
  - `contains_japanese`.

  Le module commun `engines/filter.rs`, partagé par tous les moteurs, ne change pas.
- **WF-D5 — Motifs et seuils exacts.**
  - Nom de débogage, sans tenir compte de la casse : `sample`, `debug`, `test`, `ﾃﾞﾊﾞ`, `デバ`, `ﾃｽﾄ`,
    `テスト`, `使用禁止`, ou un nom qui commence par `[D]` ou `※`. Il s'applique au nom de la carte et
    au nom de l'événement commun.
  - Message d'erreur : `ｴﾗｰ`, ou `エラー`/`警告` suivi d'espaces éventuels puis `!`, `！`, `:` ou `：`.
    Il s'applique aux messages et aux choix des cartes et des événements communs.
  - Champ de noms d'événements communs : parmi les valeurs non vides du champ (tout le type), **au
    moins 50 %** sont, une fois découpées sur `,`, `、`, `|` et le retour à la ligne, des noms
    d'événements communs ou des nombres.
  - Doublon « système » : au moins 3 lignes, et le champ a **la même valeur** qu'un autre champ de la
    même ligne dans **au moins 80 %** des lignes. Son nom contient `ｼｽﾃﾑ`, `システム` ou `Sys`, et
    celui de l'autre champ ne le contient pas.
- **WF-D6 — Projets existants.** Les règles ne s'appliquent qu'à l'extraction. **Recréer** les trois projets
  d'essai, qui n'ont aucune traduction.

**Étapes.** Branche depuis `main` (worktree). Pas de build local ; gate en cloud.

- [x] **WF-0.** WF-D1 à WF-D6 validées telles que recommandées (utilisateur, 2026-10-29).
- [x] **WF-1 — Création de `engines/wolf/filter.rs`** et déclaration dans `engines/wolf/mod.rs`. Les
      règles existantes y sont déplacées (WF-D4), avec leurs tests. `extractor.rs` appelle
      `filter::…`. Aucun changement de comportement : les tests existants passent sans modification.
      Fait (session cloud, 2026-10-29) : `is_translatable`, `skip_common_event` (`X[`, `zz`) et
      `skip_database_value` (chemins, `自動ｼｽﾃﾑ初期化`, champ connu ou japonais) ; trois tests déplacés
      tels quels ; `.unwrap()` de la regex des extensions remplacé par `.expect(…)`. Gate vert : fmt,
      typecheck, Vitest 158/158, lint 0 erreur (10 avertissements connus), clippy `--all-targets` 0,
      `cargo test --locked --no-fail-fast` 808 OK / 0 échec / 15 ignorés (même total qu'avant).
- [x] **WF-2 — Règles de nom et de message.** `skip_map(name)`, `skip_common_event(name)` (`X[`, `zz` et
      débogage) et `skip_message(text)` (`!is_translatable` ou message d'erreur). Branchement dans
      `extract_map_segments` et `extract_common_events`. Tests unitaires dans `filter.rs` : chaque motif
      de WF-D5, plus les deux répliques de とのかじ, qui doivent rester traduisibles (`警告、彼女の…`,
      `…警告柵の奥に…`).
      Fait (session cloud, 2026-10-29). La carte est lue avant d'être sautée : une carte de débogage
      illisible refuse toujours le projet, comme avant. Tests : 5 dans `filter.rs` (motifs de débogage,
      `X[`/`zz`, messages d'erreur, les deux répliques de とのかじ, règles de `is_translatable`
      conservées) et 2 dans `extractor.rs` (carte `SampleMapA`, événements `[D]…`/`ﾃﾞﾊﾞ…`, clés
      inchangées). Gate vert : fmt, typecheck, Vitest 158/158, lint 0 erreur (10 avertissements
      connus), clippy `--all-targets` 0, `cargo test --locked --no-fail-fast` 815 OK / 0 échec /
      15 ignorés (+7).
- [x] **WF-3 — Règles par champ.**
  - `skipped_fields(type, common_event_names) -> HashSet<usize>`, qui sert les deux règles de champ de
    WF-D5.
  - `extract_database_segments` reçoit la liste des noms d'événements communs et saute les champs rendus.
  - `extract_all_wolf` et `extract_wolf_project` lisent **d'abord** `CommonEvent.dat` pour obtenir ces
    noms. Ses segments gardent leur place dans le résultat.
  - Tests : un type avec un champ `[ｺﾓﾝｲﾍﾞﾝﾄ]呼び出しｲﾍﾞﾝﾄ名` ; un type `ｼｽﾃﾑ名` + `ｴﾝﾁｬﾝﾄ名`, où
    seul `ｼｽﾃﾑ名` est sauté ; un champ de noms affichés qui reste.
  - Fait (session cloud, 2026-10-29). `extract_common_events` est découpé en lecture
    (`parse_common_events`) et segments (`common_event_segments`) : `CommonEvent.dat` n'est lu qu'une
    fois, ses noms (sans espaces autour, non vides) servent aux bases, son entrée reste la dernière.
    Précisions de lecture de WF-D5, à valider : (1) champ de noms d'événements : il faut aussi
    **au moins une valeur qui nomme un événement**, sinon un champ moitié nombres, moitié texte
    affiché serait sauté ; (2) doublon « système » : les lignes comptées sont celles où le champ
    système n'est pas vide (au moins 3), l'égalité est exacte et l'autre champ est le même sur toutes
    ces lignes. Constructeur de test `dat_parser::make_string_database_pub` (base à N champs texte).
    Tests : 5 dans `filter.rs`, 2 dans `extractor.rs`. Gate vert : fmt, typecheck, Vitest 158/158,
    lint 0 erreur (10 avertissements connus), clippy `--all-targets` 0, `cargo test --locked
    --no-fail-fast` 822 OK / 0 échec / 15 ignorés (+7).
- [x] **WF-4 — Test d'intégration.** Un jeu fabriqué (dans le style des fixtures e2e Wolf) avec une carte
      `SampleMap`, un événement `[D]…`, un message `ｴﾗｰ!!!`, un champ de noms d'événements et un doublon
      `ｼｽﾃﾑ名`. Vérifier qu'aucun de ces textes n'est extrait et que les autres le sont toujours.
      Vérifier aussi que l'export laisse les valeurs skippées intactes.
      Fait (session cloud, 2026-10-29). Les fixtures publiques d'e2e ne savent pas fabriquer
      `CommonEvent.dat` ni une base à plusieurs champs (formats `pub(crate)`) : le jeu complet est
      testé dans `extractor.rs` (`test_extract_all_wolf_skips_non_translatable_texts`, ordre des
      entrées et `extract_wolf_project` compris ; `test_export_leaves_skipped_texts_untouched` par
      `inject_all_to_memory`, contrôle d'intégrité vide), et les cartes passent aussi par la vraie
      couche de commandes (`tests/e2e_project_flow.rs`, `wolf_non_translatable_texts_are_skipped_at_open` :
      `SampleMapA` et une carte `ｴﾗｰ!!!` sans fichier source, zip limité à `Map001.mps`). Gate vert :
      fmt, typecheck, Vitest 158/158, lint 0 erreur (10 avertissements connus), clippy `--all-targets`
      0, `cargo test --locked --no-fail-fast` 825 OK / 0 échec / 15 ignorés (+3).
- [x] **WF-5 — Documentation.** `CONTEXT.md` ou `docs/engines/` (où sont les règles, comment en ajouter
      une), `CHANGELOG.md`, journal, handoff. `BACKLOG.md` : les deux règles mises de côté, avec le
      réglage de réinclusion, et le choix sur les noms qui servent de clés.
      Fait (2026-10-29) : `docs/engines/wolf-filter.md` (règles, motifs, ajout d'une règle), renvoi dans
      `CONTEXT.md`, `CHANGELOG.md` (Changed), `BACKLOG.md` (suites WF et risques relevés en relecture),
      journal `docs/journal/2026-10-29-wf-implementation.md`, handoff.
- [x] **WF-6 — Gate cloud** : fmt, typecheck, Vitest, lint, clippy `--all-targets -D warnings`,
      `cargo test --locked`. Relecture indépendante du diff.
      Fait (2026-10-29). Relecture par un sous-agent : rien de bloquant. Corrigé : un champ homonyme
      d'un champ sauté placé avant lui est sauté aussi (sinon sa traduction irait dans le champ sauté,
      clé par nom) ; test « carte de débogage illisible ⇒ erreur » ; deux assertions e2e toujours vraies
      remplacées ; doc d'`extract_common_events`. Non corrigé (toucherait WF-D5, noté dans `BACKLOG.md`) :
      `デバフ`, `コンテスト`, `Contest` sautés par les fragments de débogage ; répliques `警告！…` ; pas de
      log des textes sautés. **Gate final vert** : fmt, typecheck, Vitest 158/158, lint 0 erreur
      (10 avertissements connus), clippy `--all-targets` 0, `cargo test --locked --no-fail-fast`
      **826 OK / 0 échec / 15 ignorés**.
- [ ] **WF-7 — Essai (utilisateur, en local).** Recréer les trois projets, puis comparer leurs segments à
      ceux d'aujourd'hui. Gain attendu : 288 textes en moins pour le 3.658, 469 pour とのかじ et 36 pour
      ポンコツ. Les 51 de とのかじ étiquetés « à traduire » sont `ｼｽﾃﾑ効果名`, doublon de `ｽﾃｰﾀｽ効果名`
      (mon étiquette était fausse). Aucun texte à traduire ne doit être perdu. Puis export et essai en jeu (UW-9).

**Hors périmètre.**
- Les deux règles moins fiables et le réglage de réinclusion d'un champ.
- Les noms qui servent de clés.
- Le texte jamais extrait : commandes 122, 150, 210, 300 et Evtext.
- La protection des lignes de script au moment de la traduction.
- Les codes de contrôle non protégés.

## Plan — UW : Wolf lu depuis le `Data/` déchiffré par UberWolf (2026-10-28, Claude) — PLAN VALIDÉ le 2026-10-28 (UW-D1 à UW-D8 = recommandations) ; implémentation confiée à une session cloud

**Objectif.** Une seule façon d'ouvrir un jeu Wolf, quelle que soit sa version (2.x, 3.x, 3.31+, Pro,
WolfX) : l'utilisateur déchiffre le jeu avec UberWolf, l'app lit et exporte les fichiers libres de
`Data/`. L'app ne lit plus les archives `.wolf`. Pas de moteurs séparés par variante : le moteur reste
`wolf`, seul l'encodage (`WolfVersion`) dépend du jeu.

**Preuves (2026-10-28).**
- Jeux Pro déchiffrés par UberWolf, sans aucun `.wolf` : とのかじ 3.723 (`GamePro.exe`, chiffrement
  Pro 1020) et ポンコツ 3.714 (`GamePro.exe`, chiffrement 0 avec clé propre au jeu) **se lancent**.
- Copies marquées (`RAE-PLAN/wolf/*-essai-marque`, hors Git) où le prototype `wolf_v3.py` a préfixé
  chaque message et choix par « ★ » : **affiché en jeu** (message « ★初期設定を行います。 » dans
  とのかじ, choix « ★プロローグを見る » dans ポンコツ). Les jeux Pro lisent donc les cartes et
  événements libres modifiés.
- Le prototype relit à l'identique, octet par octet, les 27 fichiers de とのかじ et les 306 de ポンコツ :
  même format de cartes (`WOLFM`, 0x55) et de `CommonEvent.dat` (0xCC) que le 3.658.
- Déjà prouvé en octobre : sans archive, Wolf 3.658 lit les fichiers libres ; avec archive, l'archive
  passe en premier (`RAE-PLAN/essais/RESULTATS.md`).
- **Non prouvé** : les lignes `Evtext/*.txt` de ポンコツ (prologue non regardé) ; un export fait par
  l'app (et non par le prototype) sur ces jeux.

**Défauts constatés que le lot corrige.**
- `is_wolf_game_dir` (`engines/detector.rs:322`) exige `Game.exe` ou `Game.ini` : les jeux Pro
  (`GamePro.exe` seul) sont refusés (« moteur non détecté »).
- `guess_wolf_version_from_structure` (`detector.rs:218`) ne lit que `BasicData/SysDatabase.dat`,
  puis l'archive, puis **retombe sur v2 (Shift-JIS)** : ポンコツ (pas de `SysDatabase.dat`, bases en UTF-8)
  serait exporté en Shift-JIS dans des fichiers UTF-8.
- `is_resource_path` (`engines/wolf/extractor.rs:330`) ne teste que la fin du texte entier : les 19
  chemins `bg/xxx.png⏎0⏎0⏎0` de `SysDatabase` (champ `遠景ﾌｧｲﾙ名`, jeu 3.658) sont extraits comme
  textes à traduire ; les traduire ferait disparaître les fonds (`RAE-PLAN/essais/wolf-3658-analyse-textes.md`).

**Décisions à valider (recommandation en gras).**
- **UW-D1 — Régression acceptée.** Aujourd'hui, les jeux 2.x (DXA v6) et 3.x jusqu'à 3.30 (DXA v8,
  clé « v3.14 ») s'ouvrent directement depuis leur `Data.wolf`. Après UW, **tous** les jeux passent par
  UberWolf. **Accepter** : un seul chemin, prouvé sur 3.658, 3.714 et 3.723.
- **UW-D2 — Archives présentes.** Si `Data.wolf`, `Data/BasicData.wolf` ou `Data/MapData.wolf` existe,
  **refuser** l'ouverture et l'export avec un message « déchiffrer avec UberWolf, puis retirer les
  `.wolf` » (le jeu lirait l'archive et ignorerait la traduction). Les autres `.wolf` (images, sons) ne
  contiennent pas de texte : **ignorés**.
- **UW-D3 — Lanceur.** Accepter **`Game.exe`, `GamePro.exe` ou `Game.ini`**, avec `Data/BasicData/`
  (ou `BasicData/`) contenant au moins un `.project` ou `CommonEvent.dat`.
- **UW-D4 — Encodage.** Lire l'en-tête de **n'importe quelle base** trouvée (`SysDatabase.dat`,
  `DataBase.dat`, `CDataBase.dat`) ; sans base lisible, **refuser** avec un message, sans repli sur v2.
- **UW-D5 — Source = destination.** Une fois l'export appliqué, `Data/` contient des traductions.
  L'export par position reste juste, mais un segment remis à vide garderait l'ancienne traduction, et une
  réextraction lirait des traductions comme source. **Reporter** à un lot « instantané d'origine Wolf »
  (copie des `.mps`/`.dat`/`.project` à la création, `core/originals.rs` existe pour MV/MZ), avec ce
  risque écrit dans `docs/` et le ROADMAP. Alternative : l'inclure ici (lot plus gros).
- **UW-D6 — Retrait du code d'archive.** Le module public `decrypt/` (`legacy_xor.rs`, `writer.rs`,
  `wolfx.rs`) : **lot séparé UW-R** après l'essai en jeu d'un export de l'app. Le code privé qui perd son
  appelant dans UW est retiré **dans UW** (sinon Clippy `-D warnings` échoue) : voir UW-3.
- **UW-D7 — Projet 3.658 existant.** Ses `source_files.file_path` sont déjà `…/Data/MapData/*.mps` et ses
  clés ne dépendent pas de l'origine : il reste valide après UberWolf. **Le recréer quand même** (0
  traduit) pour profiter du nouveau filtre des chemins.
- **UW-D8 — Fichiers texte propres à un jeu** (`Evtext/*.txt` de ポンコツ, ~9 740 lignes) : **hors
  périmètre**, ligne ajoutée dans `BACKLOG.md`.

**Étapes.** Branche depuis `main` (worktree), pas de build local, gate cloud après accord de push.

- [x] **UW-0.** UW-D1 à UW-D8 validées telles que recommandées (utilisateur, 2026-10-28) : UW-D5 reporté.
- [x] **UW-1 — Détection** (`engines/detector.rs`) : lanceurs `Game.exe` / `GamePro.exe` / `Game.ini`
      (UW-D3) ; encodage par n'importe quelle base (UW-D4) ; `guess_wolf_version_from_structure` rend une
      erreur au lieu de v2 ; appelants à adapter : `commands/project.rs:936`, `commands/export.rs:724`,
      `:1200`, `:1466`. Retirer `guess_wolf_version_from_archive` (privée) et ses tests
      (`detector.rs:677-815`). Tests : `GamePro.exe` seul détecté ; encodage depuis `DataBase.dat` seul ;
      sans base ⇒ erreur ; ancien test `test_guess_wolf_version_no_signal_defaults_to_v2` remplacé.
      **Fait le 2026-10-28 (Claude, cloud)** : `is_wolf_game_dir` (lanceurs `WOLF_LAUNCHERS`, `.project` ou
      `CommonEvent.dat` dans `Data/BasicData/` ou `BasicData/`), `guess_wolf_version_from_structure` →
      `Result<WolfVersion, WolfVersionError>` ; code d'archive retiré du détecteur. Écart d'interprétation :
      l'erreur « sans base » porte un marqueur stable `wolf_no_database` (`WOLF_NO_DATABASE`) pour que
      l'interface affiche un message (UW-D4 « refuser avec un message ») ; reconnu côté interface en UW-5.
      Tests e2e Wolf (`e2e_project_flow.rs`, `export_debug.rs`) : fixture `write_wolf_v2_basic_data`
      (`SysDatabase.dat` Shift-JIS + `DataBase.project`). Gate vert : fmt, typecheck, Vitest 157/157, lint,
      clippy `--all-targets -D warnings`, cargo test 804 OK / 0 échec / 15 ignorés.
- [x] **UW-2 — Sources** (`engines/wolf/sources.rs`) : `WolfSources::load` lit seulement `Data/MapData` et
      `Data/BasicData` ; archive de texte présente ⇒ erreur avec un marqueur stable
      `wolf_archive_present` (UW-D2) ; `Origin` et `display_path` retirés s'ils n'ont plus d'usage ;
      marqueur `wolf_unreadable_archive` retiré. Tests de `sources.rs:262-390` réécrits sans `test_archives`.
- [x] **UW-3 — Export** (`engines/wolf/injector.rs`, `integrity.rs`) : `inject_all_to_memory` livre seulement
      des fichiers libres `Data/...` ; retrait de `by_archive`, de l'appel à `rebuild_archive` et de
      `verify_archive_rebuild` (`pub` dans le module `pub(crate)` `integrity` : code mort sinon) et de ses
      tests. `inject_all` (export de debug) inchangé hors commentaire.
      **UW-2 et UW-3 faits le 2026-10-28 (Claude, cloud), un seul commit** : retirer `Origin` des sources
      retire aussi la livraison en archive de l'injecteur (sinon variante jamais construite, Clippy rouge).
      `WolfSources::load` lit `Data/MapData` et `Data/BasicData` seuls, refuse `Data.wolf`,
      `Data/MapData.wolf`, `Data/BasicData.wolf` (toute casse) avec `wolf_archive_present`
      (`WOLF_ARCHIVE_PRESENT`) ; `text_archives` remplace `archive_paths` (la note d'export l'utilise
      jusqu'à UW-5) ; `stem()` garde la casse du disque. Injecteur : `deliver`, `by_archive`,
      `InjectorError::Archive` et l'appel à `rebuild_archive` retirés ; `verify_archive_rebuild` et ses
      tests retirés d'`integrity.rs` ; `write_zip` ne range plus les `.wolf` en « stored » (plus jamais
      livrés). Tests remplacés : sources (fichiers libres, refus des 3 archives, autres `.wolf` ignorés),
      injecteur (`test_export_delivers_loose_data_files_only`, `test_export_with_a_text_archive_is_refused`,
      `test_inject_all_does_not_overwrite_wolf` → `ArchivePresent`), extracteur réel Honoka `(.wolf)` → refus,
      e2e (`wolf_game_with_a_text_archive_is_refused_at_open`, `wolf_pro_game_is_exported_as_loose_files`,
      partie « archivée » de la note d'export retirée). Restent pour UW-R : variante publique
      `ExtractorError::Decryptor` (référence `decrypt/`). Gate vert : fmt, typecheck, Vitest 157/157, lint,
      clippy, cargo test 806 OK / 0 échec / 15 ignorés.
- [x] **UW-4 — Filtre des chemins** (`extractor.rs:330`). Règle : un texte est un chemin si **chaque ligne**
      (après retrait du `\r` et des espaces de fin) est vide, un nombre, ou un chemin seul, **et** qu'au moins
      une ligne est un chemin seul. Chemin seul : finit par une extension connue, sans espace (normal ou
      pleine chasse) ni ponctuation de phrase (`。、！？「」『』（）…：`), et contient `/` ou `\`, ou est
      entièrement ASCII. Tests :
      `bg/スラム.png⏎0⏎0⏎0` écarté ; `bg/スラム.png\r\n0\r\n0\r\n1` écarté ; `icon.png` écarté ;
      `ファイル名はicon.png` gardé ; `「…icon031.pngみたいな…` gardé ; `画像はこちら：pic.png` gardé ;
      `セリス⏎見てbg.png` gardé ; les cas existants (`test_is_resource_path`) inchangés.
      **Fait le 2026-10-28 (Claude, cloud)** : `is_resource_path` + `is_lone_path` (`extractor.rs`) ; « un
      nombre » = `filter::is_pure_number`, signe `-` admis. **Écart à valider** : le plan exige à la fois
      « sans espace » et `test_is_resource_path` inchangé, qui contient `MS Gothic.ttf` ; règle retenue :
      l'espace ASCII n'est admis que dans une ligne entièrement ASCII (`MS Gothic.ttf`, `icon.png`), jamais
      dans une ligne non ASCII (`bg/スラム 2.png` gardé comme texte) ; l'espace pleine chasse jamais.
      Test ajouté `test_is_resource_path_with_numeric_lines` (cas du plan + `\`, `-1`, espaces).
      Gate vert : fmt, typecheck, Vitest 157/157, lint, clippy, cargo test 807 OK / 0 échec / 15 ignorés.
- [x] **UW-5 — Interface** : `src/lib/projectError.ts` (+ test) reconnaît `wolf_archive_present` ; clés fr/en
      (`projectList.*`, `toasts.*`) ; retrait de `wolfUnreadableArchive` ; texte du moteur non détecté
      (« Wolf RPG 2.x et 3.x » ⇒ mention du `Data/` déchiffré par UberWolf) ; `ExportWolfNotes.tsx`
      (+ test) : plus d'archives annoncées (`preflight_export`, `commands/export.rs:713-742`).
      **Fait le 2026-10-28 (Claude, cloud)** : `projectError.ts` reconnaît `wolf_archive_present`,
      `wolf_no_database` (marqueur ajouté en UW-1) et `wolf_unreadable_files` ; clés fr/en
      `projectList.*`/`toasts.*` `wolfArchivePresent`, `wolfNoDatabase` ; `wolfUnreadableArchive` et
      `exportWolf.archives` retirés ; `engineNotFound` mentionne le `Data/` déchiffré par UberWolf ;
      `WolfExportPreflight.archives` retiré (Rust et TS), `ExportWolfNotes` sans ligne d'archive ; test e2e
      renommé `wolf_export_preflight_announces_folding`. Gate vert : fmt, typecheck, Vitest 158/158, lint,
      clippy, cargo test 807 OK / 0 échec / 15 ignorés.
- [x] **UW-6 — Tests d'intégration** (`src-tauri/tests/e2e_project_flow.rs:1228-1430`, et tout test qui pose
      un `.wolf`) : remplacer « jeu livré en `Data.wolf` ouvert et réexporté » par « jeu avec `Data.wolf`
      refusé avec `wolf_archive_present` » et « jeu `GamePro.exe` + `Data/` ouvert et exporté en fichiers
      libres ». Chercher toute chaîne littérale d'ancien comportement (leçons du 2026-10-26, RW-4 et RW-5).
      **Fait le 2026-10-28 (Claude, cloud)**, en partie dès UW-1 à UW-3 (chaque étape a réécrit les tests
      qu'elle cassait) : fixture `write_wolf_v2_basic_data` dans `e2e_project_flow.rs` et `export_debug.rs` ;
      `wolf_archive_game_is_exported_as_a_rebuilt_archive` → `wolf_game_with_a_text_archive_is_refused_at_open`
      + `wolf_pro_game_is_exported_as_loose_files` ; ajout `wolf_game_without_database_is_refused_at_open`
      (marqueur importé de `engines::detector`). Recherche des valeurs littérales (`wolf_unreadable_archive`,
      `UnreadableArchive`, `UnplacedMaps`, `archive_paths`, `rebuild_archive`, `Data.wolf`…) : ne restent que
      les tests qui affirment leur absence et le module `decrypt/` (UW-R). Texte `engineNotFound` précisé
      (`Data/BasicData/` et `Data/MapData/` en clair). Gate vert : fmt, typecheck, Vitest 158/158, lint,
      clippy, cargo test 808 OK / 0 échec / 15 ignorés.
- [x] **UW-7 — Documentation** : ADR au prochain numéro libre (« Wolf : lire le `Data/` déchiffré par
      UberWolf », remplace la livraison en archive de RW) et correction de la ligne du ROADMAP qui réserve
      ADR-008 ; `CONTEXT.md` (Wolf) ; `docs/engines.md` ou `docs/engines/` (procédure UberWolf) ;
      `ROADMAP.md` (tableau des moteurs, F5) ; `BACKLOG.md` (UW-D8, et UW-D5 si reporté) ; `CHANGELOG.md` ;
      handoff et journal.
      **Fait le 2026-10-28 (Claude, cloud)** : `docs/adr/ADR-008.md`, `docs/engines/wolf-uberwolf.md`,
      `CONTEXT.md` (vocabulaire, résumé ADR-008), `ROADMAP.md` (tableau des moteurs, F5, consolidation : la
      ligne qui réservait ADR-008 renvoie aux ADR suivants), `BACKLOG.md` (UW-D5, UW-D8), `CHANGELOG.md`,
      journal `docs/journal/2026-10-28-uw-implementation.md`, leçon du 2026-10-28.
      **Écarts notés, hors périmètre UW** : `docs/architecture.md` décrit encore la lecture d'archives Wolf
      (lignes `wolf/extractor.rs`, `wolf/injector.rs`, `decrypt/`) — à corriger avec l'item ROADMAP
      « `docs/architecture.md` » ou UW-R ; `inject_all` (export de debug) crée `Data/MapData` et
      `Data/BasicData` avant le refus d'une archive ; les chemins livrés sont `Data/...` même si le dossier du
      jeu s'appelle `data/` (antérieur à UW).
- [x] **UW-8 — Gate cloud** (accord de push) : fmt, typecheck, Vitest, clippy `--all-targets -D warnings`,
      `cargo test --locked --no-fail-fast`, lint.
      **Fait le 2026-10-28 (Claude, cloud)** : relecture indépendante du diff complet par un sous-agent.
      Corrigé : les archives de textes sont vérifiées avant l'encodage (`refuse_text_archives`, appelée par
      `guess_wolf_version_from_structure` et `WolfSources::load`), donc un `Data/` à moitié déchiffré reçoit
      `wolf_archive_present` et non `wolf_no_database` ; seuls les 10 octets d'en-tête des bases sont lus ;
      `inject_all` refuse avant de créer des dossiers ; message anglais au pluriel ; commentaires périmés ;
      test de ponctuation `見て：bg/a.png` ; `engineNotFound` demande aussi de retirer les archives.
      **Laissé, à valider par l'utilisateur** : (1) `BasicData/` à la racine est détecté (UW-D3) mais pas
      lu (UW-2) : refus `wolf_no_database`, documenté ; (2) le filtre UW-4 extrait `決定.ogg` (non ASCII
      sans dossier) et `Picture/立ち絵（笑顔）.png` (ponctuation pleine chasse), contrepartie de
      « `ファイル名はicon.png` gardé » : à surveiller en UW-9 ; (3) pas d'e2e ポンコツ (UTF-8 via
      `DataBase.dat` seul), couvert en unitaire seulement (pas de générateur de carte UTF-8 dans les tests).
      Gate final vert : fmt, typecheck, Vitest 39 fichiers / 158 tests, lint, clippy `--all-targets -D
      warnings`, cargo test 808 OK / 0 échec / 15 ignorés.
- [ ] **UW-9 — Essai réel par l'utilisateur** : とのかじ, ポンコツ et le 3.658 (déchiffré) ouverts dans l'app,
      quelques segments traduits, export zip appliqué sur une copie, textes traduits vus en jeu ; Evtext du
      prologue de ポンコツ regardé sur la copie marquée.
- [ ] **UW-R (lot séparé, après UW-9)** : retrait de `decrypt/` (`legacy_xor.rs` 3 035 lignes, `writer.rs`,
      `wolfx.rs`), des tests réels `H2S_WOLF_ARCHIVES` et des mentions restantes.

**Hors périmètre.** Evtext (UW-D8) ; instantané d'origine si UW-D5 est reporté ; les autres textes
« inutiles » repérés dans l'analyse du 3.658 (cartes d'exemple, débogage, commentaires de l'auteur).

## Analyse complète de l'app (2026-10-25) — SESSIONS 1 À 3 FAITES, Wolf (2 bis) à faire

Session dédiée, à lancer à part. Prompt prêt : `docs/plans/2026-10-25-analyse-complete-app.md`
(méthode « deeper, not bigger » de Felix Rieseberg). Aucun code avant la fin de l'analyse.

- [x] Outillage : `.mcp.json` corrigé, MCP `tauri` cassé supprimé, Context7 ajouté,
      skills Tauri de Codex liés pour Claude (vérifié : `claude mcp list` connecté, 2026-10-25).
- [ ] Plugin officiel `code-review` : installé par l'utilisateur ? À vérifier en début de session.
- [x] Lancer l'analyse en 3 sessions (découpage dans le plan) ; livrable `docs/audit/2026-10-analyse-complete.md`.
      Sessions 1, 2 (MV/MZ) et 3 faites le 2026-10-25. Reste : session 2 bis (Wolf, après REA).
- [ ] **À corriger, demande utilisateur du 2026-10-25 (constat P-6 / S-L2) :** quand Ollama ou un autre fournisseur tombe pendant
      une traduction, afficher **une seule** notification, pas un toast par segment. La rafale a
      saturé WebKitGTK (8,7 Go), qui s'est tué lui-même. À traiter avec S-L2 : arrêter l'exécution sur échec
      du fournisseur, ne pas écrire la source comme cible. **Rattaché au lot R1** (ci-dessous). Aucun code avant son plan.

## Lots de fiabilisation R (analyse complète, session 3, 2026-10-25) — NON DÉMARRÉ

Détail, preuves et critères : `docs/audit/2026-10-analyse-complete.md`, « Lots proposés ».
Un plan détaillé par lot avant tout code. Ordre conseillé : R1, R2, R3, R4, R5, puis R6 à R10.
Les cases sportsfan30 (A–D) ci-dessous restent la liste détaillée de R4, R8, R9, R10.

- [x] **R1 — Panne du fournisseur : arrêt propre et une seule notification** (majeur, priorité 1, M) — fait, fusionné le 2026-10-25 (PR #10, `af0c08e`) ; plan ci-dessous :
      S-L2 / audit B, P-6, S-L4, demande utilisateur (une seule notification) ; ne jamais écraser
      une cible non vide sur échec technique (retraduction par sélection, `translate.rs:34-41`). `split.rs:155-161`,
      `pipeline.rs:315`, `:577-593`, `stores/llm.ts:224-230`, `translate.rs:241`.
- [ ] **R2 — Export sûr après une mise à jour du jeu** (bloquant, M–L) — **fait (R2a, E2, R2b), gate cloud vert, PR ouverte ; étape 7 reportée** : S-X1 / audit F, P-2 ; inclut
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
- [~] **RW — Wolf** : plan détaillé validé le 2026-10-26 (« Plan détaillé — RW », plus bas) ; branche `feat/rw-wolf` (worktree `../Hoshi2Star-rw`).
- [ ] Plus tard : S-C1, S-C2, S-C3, S-E3, S-E4, S-X6, S-X8 ; mineurs S-L6–L8, S-U5, S-U6, S-E10, S-E12. Non fait : S-E9 (VX Ace désactivé), S-D3.

### Plan détaillé — R1 : panne du fournisseur, arrêt propre et une seule notification (2026-10-25, Claude) — IMPLÉMENTÉ sur `fix/r1-provider-outage` (étapes 1–10, essai réel compris) ; PR #10 ouverte ; gate cloud du 2026-10-25 sur `98236f1` (R1 + `main` avec RW0) : fmt OK, typecheck OK, Vitest 133 OK (35 fichiers), clippy `--locked -D warnings` OK, `cargo test --locked` 695 OK / 0 échec / 12 ignorés, lint 0 erreur (10 avertissements, les mêmes que sur `main`) ; tests R1 ciblés et tests RW0 tous verts

**Constats couverts.** S-L2 / audit B (P-6, `PROBE B`), demande utilisateur du 2026-10-25 (une seule
notification), écrasement en retraduction par sélection (`translate.rs:34-41`, relecture session 3).
S-L4 (annulation) : étape 7, **incluse dans R1** (décision utilisateur du 2026-10-25).
Preuves et lignes : `docs/audit/2026-10-analyse-complete.md` (P-6, « Seconde relecture », R1).

**Comportement actuel (vérifié dans le code de `main` @ `fb6be51`).**
- `provider.rs:447-459` : 3 essais sans délai sur toute erreur, y compris 401 ; puis `LlmError::Http`
  ou `TranslationFailed`. `LlmError::Unavailable` (`:136`) n'est jamais produit par `translate`.
- `split.rs:155-161` : toute erreur autre que `ResponseFormat` rend `(i, "", true)` pour tout le lot.
- `pipeline.rs:577-593`, `:661-666` : cible vide ⇒ source copiée en cible, `needs_review` ; la QA tourne
  sur cette copie (`unchanged_source`). Le lot est enregistré sans garde de statut (`pipeline.rs:153-163`).
- `pipeline.rs:313-326` : un événement `h2s://llm/placeholder-warning` par segment `needs_review`.
- `stores/llm.ts:224-230` et `:294-300` : un `toast.warning` par événement, sans `id` ni regroupement.
- `translate.rs:313-316` (et `:141`) : `h2s://llm/completed` même si tout a échoué ; seul
  `health_check` (`:76-83`, `:213-220`, au démarrage) émet `h2s://llm/error`.
- `translate.rs:241-245` : « Tout traduire » ne reprend que `untranslated` ou cible vide.

**Comportement visé.**
1. Panne globale du fournisseur (connexion refusée, délai dépassé, 401/403, 404 modèle, 5xx ou 429
   persistants) ⇒ l'exécution s'arrête, **un seul** message d'erreur, avec le nombre de segments déjà
   traduits et restants.
2. Échec technique, global ou limité à un lot ⇒ **aucune écriture** pour les segments concernés : cible
   et statut restent ceux d'avant. Un segment non traduit reste `untranslated` ; une traduction existante,
   même `reviewed`, n'est jamais remplacée par la source.
3. Fin d'exécution ⇒ **un seul** toast récapitulatif : traduits, à réviser (par type d'erreur QA),
   échecs techniques. Plus aucun toast par segment.
4. « Tout traduire » relancé après la panne reprend exactement les segments non traités.

**Décisions de conception — validées par l'utilisateur le 2026-10-25 (D1 à D7, D6 = oui).**
- D1. Classement des erreurs dans `provider.rs` (`translate`) :
  - global, sans relance : 401, 403, 404 ⇒ `LlmError::Unavailable` ;
  - global, après relances avec attente croissante (1 s, 2 s, 4 s ; `Retry-After` respecté, plafonné à 30 s) :
    connexion refusée, délai dépassé, 429, 5xx ⇒ `LlmError::Unavailable` ;
  - limité au lot : 400, 413, 422 (prompt trop long, requête refusée) ⇒ `TranslationFailed` ;
  - réponse illisible ⇒ `ResponseFormat` (inchangé : relances puis découpage).
  `chat()` (`:548-581`) suit déjà en partie ce modèle : aligner les deux sur une même fonction de classement.
- D2. `split.rs` : `Unavailable` remonte (le `SplitOutcome` porte une erreur d'arrêt) au lieu d'être
  absorbé ; `TranslationFailed` et l'échec final de `ResponseFormat` sur un segment deviennent des
  résultats « échec technique » distincts de `needs_review`.
- D3. `pipeline.rs` : un résultat « échec technique » n'est ni passé à la QA, ni enregistré, ni compté
  comme traduit. Sur `Unavailable`, le pipeline renvoie `Err(PipelineError::Provider…)` après avoir
  enregistré les lots déjà terminés (comportement actuel de `persist_batch_results`, conservé).
  Nouvelle variante `PipelineError::ProviderUnavailable` pour que la commande distingue panne et erreur de base.
- D4. Événements : supprimer l'émission par segment de `h2s://llm/placeholder-warning` ; le récapitulatif
  part dans la charge de `h2s://llm/completed` (`{ count, translated, needsReview, failed, qaErrorsByType }`)
  ou de `h2s://llm/error` (`{ message, translated, remaining }`). Évite aussi ~1 000 événements IPC.
  Les autres écouteurs de `llm/completed` (`SegmentGrid.tsx:277`, `GlobalSearchResults.tsx:91`)
  n'utilisent pas la charge : compatibles.
- D5. Frontend `stores/llm.ts` : retirer `onWarning` et ses toasts ; un `toast` récapitulatif à
  `completed` (succès simple si 0 à réviser et 0 échec, avertissement sinon) ; un `toast.error` unique
  à `error`, avec un `id` fixe pour qu'une erreur répétée remplace la précédente. Textes dans
  `src/locales/fr.json` et `en.json`.
- D6. **Décidé : oui.** « Tout traduire » reprend aussi les anciennes lignes `needs_review` avec cible = source
  (`status = 'needs_review' AND target_text = source_text`), laissées par les versions actuelles.
  Le comptage initial (`translate.rs:181`) et la requête par fichier (`translate.rs:241-245`) doivent
  utiliser la même condition. Test : une ligne `needs_review` cible = source est reprise ; une ligne
  `needs_review` avec une vraie cible ne l'est pas.
- D7. `health_check` : vérifier aussi que le modèle choisi figure dans `/models` quand la liste n'est pas
  vide (`provider.rs:518-519`), pour échouer au démarrage plutôt qu'au premier lot.

**Étapes (chacune testée avant la suivante).**
- [x] 1. Classement des erreurs HTTP dans `provider.rs` (D1). Tests httpmock (`provider.rs:812+`) :
      401 ⇒ 1 seul appel puis `Unavailable` ; 503 ×3 ⇒ `Unavailable` après attentes ; 503 puis 200 ⇒ succès ;
      429 avec `Retry-After: 1` respecté ; 400 ⇒ `TranslationFailed` ; port fermé ⇒ `Unavailable`.
      Les attentes doivent être injectables (durées nulles en test) pour ne pas ralentir la suite.
- [x] 2. `split.rs` : propagation de `Unavailable`, résultat « échec technique » (D2). Tests unitaires avec
      un fournisseur simulé : `Unavailable` ⇒ arrêt sans découpage ; `TranslationFailed` ⇒ échec des seuls
      indices du lot ; `ResponseFormat` inchangé (relances, découpage, échec isolé).
- [x] 3. `pipeline.rs` : pas de repli sur la source, pas de QA ni d'écriture pour un échec technique,
      `ProviderUnavailable` (D3), récapitulatif compté. Tests d'intégration (base temporaire, comme
      `PROBE B`) :
      - fournisseur toujours en panne ⇒ `Err`, 0 ligne modifiée, segments `untranslated` ;
      - panne après le 1er lot ⇒ 1er lot enregistré, le reste `untranslated` ;
      - retraduction d'un segment `reviewed` avec panne ⇒ cible et statut inchangés ;
      - `TranslationFailed` sur un lot ⇒ exécution `Ok`, `failed = taille du lot`, segments inchangés ;
      - vraie erreur QA critique ⇒ toujours `needs_review` avec la cible du modèle (non-régression).
      Inverser l'attente de la probe `b_provider_failure` (`docs/audit/…session3.probes.rs`) dans un vrai test.
- [x] 4. Commandes `translate.rs` : sur `ProviderUnavailable`, arrêt de toute la boucle de fichiers, une seule
      émission de `h2s://llm/error` avec le récapitulatif ; `refresh_stats` du manifeste appelé aussi en cas
      d'arrêt ; `completed` porte le récapitulatif (D4). Reprise D6 selon la décision. D7.
      Vérifier `pilot.rs:379`, `:401` (même pipeline) : une panne doit y donner une erreur claire.
- [x] 5. Frontend `stores/llm.ts` (D5) : tests Vitest (`src/stores/llm.test.ts`) :
      1 000 avertissements simulés ⇒ 0 toast ; `completed` avec récapitulatif ⇒ 1 toast ;
      `error` ⇒ 1 `toast.error`, `isTranslating = false` ; textes fr/en présents.
- [x] 6. Nettoyage : retirer `PlaceholderWarningPayload` (`progress.rs:15`) et les commentaires
      `pipeline.rs:13`, `:212`, `:367` s'ils ne servent plus ; mettre à jour `CONTEXT.md` (liste des
      événements `h2s://llm/*`) si elle les cite.
- [x] 7. Annulation (S-L4, incluse dans R1) : bouton « Arrêter » sans toucher à Ollama ; arrêt vérifié entre deux lots, le lot en cours se termine d'abord ; commande `cancel_translation` + jeton d'annulation vérifié
      entre deux lots ; bouton « Arrêter » ; même récapitulatif unique. Tests : annulation après le 1er lot
      ⇒ 1er lot enregistré, reste `untranslated`, `completed` ou `cancelled` émis une fois.
- [x] 8. Gate complet : `pnpm typecheck && pnpm test && cargo clippy --manifest-path src-tauri/Cargo.toml
      -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml` ; `cargo fmt`.
- [x] 9. Vérification réelle (reprise de P-6) — faite le 2026-10-25, résultats dans `docs/journal/2026-10-25-r1-panne-fournisseur.md` (« Essai réel ») ; écart corrigé ensuite : le récapitulatif compte les réparations de noms canoniques (`repaired`), sur la copie de la session 2 (`XDG_DATA_HOME=…/test/_session2/xdg-data
      pnpm tauri:linux`, jamais la base originale) : « Tout traduire » sur un projet jetable, arrêt d'Ollama
      en cours (`sudo systemctl stop ollama`, par l'utilisateur). Attendu :
      - un seul toast d'erreur, aucun toast par segment ;
      - segments restants `untranslated`, aucune cible = source nouvelle (requête SQL avant/après) ;
      - mémoire du processus WebKit stable (relevé `ps` comme `sl2-03`) ;
      - Ollama relancé, « Tout traduire » reprend exactement les segments restants et termine.
      Même essai en retraduction par sélection de segments déjà traduits : cibles inchangées.
- [x] 10. Suivi : journal, `tasks/handoff.md`, CHANGELOG (skill `update-changelog`), leçon si correction.

**Écarts et précisions de l'implémentation (2026-10-25).**
- D2 étendu : l'échec final de validation des placeholders est aussi un « échec » (rien d'écrit), pas un
  `needs_review` avec la source. Même raison : ne jamais remplacer une cible par la source.
- D6 appliqué aussi à « Traduire » sur un fichier (même condition `RESUMABLE_SEGMENT`, `translate.rs`).
  La boîte « Tout traduire » affiche le nouveau compteur `resumableCount` (`get_project_stats`, même règle) ;
  `untranslatedCount`, qui bloque l'export, est inchangé (R4).
- D7 limité au préréglage Ollama (`require_listed_model`) : le routeur Hugging Face accepte des ids
  (`model:provider`, `:fastest`) absents de sa liste `/models`, la vérification bloquerait une configuration valide.
- « Arrêter » interrompt aussi une pause de refroidissement (`CooldownState::maybe_rest`), sans test automatique
  (dépend d'un `AppHandle`).
- Délai dépassé ⇒ panne globale (D1) : un lot trop long pour le délai de 180 s arrêterait l'exécution à
  chaque relance. Visible et reprenable ; à surveiller à l'étape 9.
- Gate du 2026-10-25 : typecheck, 129 tests Vitest, clippy `-D warnings`, 705 tests Rust (12 ignorés),
  lint 0 erreur (10 avertissements déjà présents). Relancé à l'identique après la correction de la pause, `resumableCount` et D7 limité à Ollama : tout vert.

**Critère de sortie.** Les 4 points du « comportement visé » vérifiés par tests automatiques (étapes 1 à 5)
et par l'essai réel (étape 9), gate vert.

**Hors périmètre.** Qualité des relances (lot 2 du 2026-07-14), fuites de contexte (R6), filtres QA (R8),
Pas de nouveau statut de segment en base (pas de migration) : un échec
technique laisse simplement la ligne telle qu'elle était.

**Risques.**
- Les tests existants qui attendent le repli sur la source (`needs_review`, cible = source) vont échouer :
  les relire un à un, n'inverser que ceux qui décrivent le défaut.
- Un 400 dû à un prompt trop long pourrait se répéter sur tout le projet : il reste limité au lot, mais le
  récapitulatif doit le rendre visible (`failed` élevé).
- Attente croissante : ne pas bloquer l'interface ; les durées restent côté backend, la progression continue.

**Effort estimé.** M, 1,5 à 2 jours (annulation comprise).

### Plan détaillé — R2 : export sûr après une mise à jour du jeu (2026-10-25, Claude) — PLAN VALIDÉ le 2026-10-25 (E1 = a, E2 oui, E3 = a, E4 oui, E5 oui) ; R2a (étapes 1–6) implémentée le 2026-10-26 sur `fix/r2a-export-source-guard`, gate complet en attente (réseau) ; R2b en attente de validation

**Constats couverts.** S-X1 / audit F (P-2 : traduction écrite dans le nom de visage d'une commande 101,
partie MV bloquée en jeu ; MZ : export qui échoue avec `key not found in JSON`), aggravé par la relecture
de la session 3 (copie de référence qui remet du japonais sans dérive). Preuves : rapport, P-2 et
« Seconde relecture ».

**Comportement actuel (lu dans le code de `main` @ `af0c08e`).**
- Les segments MV/MZ sont adressés par pointeur JSON (`/events/6/pages/0/list/5/parameters/0`). Un patch
  du jeu qui insère une commande décale tous les pointeurs suivants de la page.
- Export : la requête lit `source_text` (`export.rs:369-372`), puis le jette (`:396-398`). `inject_to_bytes`
  n'accepte qu'un pointeur existant sur une chaîne (`injector.rs:30-40`). `verify_json_edit`
  (`integrity.rs:80-124`) compare la sortie à la copie de référence, jamais à `source_text`. Le contrôle
  équivalent existe pour `plugins.js` seulement (`OriginalChanged`, `integrity.rs:287-293`).
- Copie de référence : `ensure_fresh_mv_mz_snapshot` (`core/originals.rs:83`, appelé par l'export) relit
  le jeu. Si le fichier a changé, `reconstruct_json` (`engines/mv_mz/originals.rs:310-370`) remet la
  source sous chaque ancien pointeur dont la valeur « n'a plus de japonais » (`stale_export`, `:331-337`).
  Après une insertion, un nom de visage `Actor1` sous un ancien pointeur de dialogue devient donc une
  réplique japonaise, **sans être compté en dérive**. `update_snapshot` (`core/originals.rs:277-310`)
  adopte la reconstruction avec un simple `log::warn`.
- La dérive n'apparaît que dans la boîte de couverture (`coverage.rs:383-398`), sans bloquer quoi que ce soit.
- L'export d'un seul fichier (`debug_inject_file`, `export.rs:1052+`) suit le même chemin, et écrit en
  place (S-X5, traité par R4).

**Comportement visé.**
1. Aucune traduction n'est jamais écrite sous un pointeur dont la valeur d'origine n'est plus la source
   enregistrée. L'export refuse et liste les segments concernés (fichier, emplacement, attendu, trouvé),
   avec le dialogue d'intégrité qui existe déjà. Rien n'est écrit.
2. La reconstruction de la copie de référence ne modifie plus une valeur dont le rôle a changé (un nom de
   visage, un choix…) : elle la signale en dérive.
3. Après une mise à jour du jeu, l'utilisateur peut **réaligner** son projet : les traductions suivent
   leurs répliques à leur nouvel emplacement, les répliques nouvelles arrivent non traduites, celles qui
   ont disparu sont listées. Sans cela, le point 1 bloquerait l'export pour toujours.

**Décisions — validées par l'utilisateur le 2026-10-25 : E1 = (a), E2 oui, E3 = (a), E4 oui, E5 oui.**
- E1. Écart source / jeu à l'export :
  - (a) **recommandé** : refuser tout l'export, avec la liste. Même règle que la porte d'intégrité
    actuelle, qui ne produit jamais d'archive partielle ;
  - (b) exporter le reste en ignorant les segments en écart, avec un avertissement.
- E2. Reconstruction : la règle `stale_export` ne s'applique plus que si le **rôle** de la valeur est le
  même. Pour une commande d'événement, le `code` de la commande et l'index du paramètre doivent
  correspondre au type du segment (dialogue = 401 ou 405, `parameters/0` ; locuteur = 101,
  `parameters/4` ; choix = 102, `parameters/0/n`). Dans les autres fichiers, le chemin est inchangé par
  construction. Sinon, la valeur est laissée telle quelle et signalée en dérive. Recommandé : oui.
- E3. Réalignement (point 3) :
  - (a) **recommandé** : dans R2, en seconde partie (R2b), car sans lui une mise à jour bloque l'export ;
  - (b) dans un lot séparé, plus tard.
- E4. Règle d'appariement du réalignement (si E3 = a) : par fichier et par page d'événement. On apparie
  d'abord les répliques à source identique dans l'ordre (plus longue sous-suite commune, comme un `diff`),
  puis rien d'autre : pas d'appariement approximatif d'une source modifiée. Une source modifiée devient
  « nouvelle », non traduite, et l'ancienne traduction est proposée dans la mémoire de traduction.
  Recommandé : oui.
- E5. Vérification : le gate en cloud, plus des tests d'intégration qui reproduisent P-2 sur un jeu
  synthétique. L'essai en jeu sur la copie de la session 2 (`test/_ingame/MV_SX1`) demande de lancer l'app
  en local : il n'est fait que si tu l'acceptes.

**Étapes — R2a : refuser l'écart (M).**
- [x] 1. `integrity.rs` : nouvelle variante `IntegrityIssue::SourceChanged { file, pointer, expected, found }`,
      avec son libellé dans `summarize`. Tests unitaires.
- [x] 2. `export.rs` (`export_project`, branche JSON MV/MZ) : avant `inject_to_bytes`, comparer pour chaque
      ligne la valeur d'origine (copie de référence parsée une fois par fichier) à `source_text`. Tout écart
      donne `SourceChanged`. Les lignes de mise en page (`split_fitted`) gardent leur pointeur, donc le contrôle
      se fait avant. Les étiquettes Keke et `plugins.js` ont déjà leurs propres contrôles.
- [x] 3. Même contrôle dans `debug_inject_file` (export d'un seul fichier).
- [x] 4. Frontend : le dialogue d'intégrité (`integrityIssuesOf`, `useAppHandlers.ts`) affiche ces écarts
      lisiblement, avec fichier, emplacement, attendu et trouvé, plus une phrase « le jeu a changé depuis
      l'extraction » et le lien vers le réalignement (R2b). Textes fr/en.
- [x] 5. Tests d'intégration (fait dans `tests/export_game_update.rs`, jeu synthétique écrit par le test) reproduisant P-2 :
      - insertion d'un 401 avant une ligne traduite ⇒ export refusé, `SourceChanged` listé, aucune archive ;
      - même chose en MZ, avec un nom de locuteur et un choix (fin de `key not found in JSON`) ;
      - jeu inchangé ⇒ export identique à aujourd'hui (non-régression des allers-retours).

**Étapes — R2a bis : reconstruction sans changement de rôle (S–M).**
- [x] 6. `reconstruct_json` : règle E2 (contrôle du `code` et de l'index de paramètre à partir de
      `segment_kind`, déjà en base). Tests : nom de visage sous un ancien pointeur de dialogue ⇒ laissé tel
      quel et compté en dérive ; ancienne cible exportée au même rôle ⇒ toujours remise à la source.
  **Fait le 2026-10-26 (Claude)** — étapes 1 à 6, détail et preuves : `docs/journal/2026-10-26-r2a-garde-source-export.md`.
  - Test rouge puis vert (`tests/export_game_update.rs`) ; la garde seule (1–3) laissait passer P-2 en MV
    (copie de référence reconstruite avec le japonais sous le pointeur décalé), d'où l'étape 6 dans R2a.
  - Rôle (étape 6) déduit du pointeur et du `code` de la commande sur disque, affiné par `segment_kind` ;
    appliqué aussi à `was_exported`. Le lien vers le réalignement (étape 4) viendra avec R2b (étape 9) :
    le dialogue dit pour l'instant de remettre la version du jeu utilisée à l'extraction.
  - Vérifié avec un dictionnaire lindera factice (`DOCS_RS=1`, `lindera.dev` refusé par le réseau cloud) :
    gate complet **à refaire** avec le vrai dictionnaire. Faux positifs sur jeux réels : non vérifiés.
  - Relecture indépendante : décalage vers une commande de même code (`♪～`) corrigé par comparaison de la
    page avec la copie précédente (`same_page`) ; refus sur un ancien export non reconnu (cible CJK, mise en
    page) **conservé** (E1), message élargi — décision utilisateur attendue.
- [ ] 7. **Reportée** (décision utilisateur du 2026-10-26 : le refus de l'étape 2 suffit à empêcher l'écriture décalée). `update_snapshot` : la dérive est rendue à l'appelant (pas seulement dans le journal), pour que
      l'export puisse dire « le jeu a changé » même avant le contrôle de l'étape 2.

**Étapes — R2b : réaligner après une mise à jour (L, si E3 = a).**
- [x] 8. Commande `resync_project` : ré-extraction des fichiers changés depuis la copie de référence, avec
      la même extraction qu'à l'ouverture. Appariement E4, puis, dans une transaction :
      - déplacement des traductions (cible, statut, score, contexte) vers les nouveaux pointeurs ;
      - insertion des nouvelles répliques en `untranslated` ;
      - segments disparus conservés à part, jamais supprimés en silence (statut ou table d'orphelins :
        à préciser au moment du code) ;
      - copie de référence remplacée par la nouvelle version.
- [x] 9. Interface : action « Réaligner après une mise à jour du jeu », proposée quand l'export signale un
      écart ou que la couverture voit une dérive. Récapitulatif unique : déplacés, nouveaux, disparus,
      sources modifiées.
- [x] 10. Tests : insertion, suppression, modification d'une réplique, page réordonnée, plusieurs fichiers ;
      un export après réalignement passe et chaque traduction est à sa nouvelle place.

**Plan détaillé R2b (2026-10-26, Claude) — constat 2 de la relecture R2a : refus conservé (E1), décision utilisateur du 2026-10-26.**
Lu dans le code : `open_project` / `visit_extracted_files` / `insert_segments` (`commands/project.rs`), `scan_project` /
`enable_category` (`commands/coverage.rs`), `SnapshotStore` (`engines/mv_mz/originals.rs`), `tm::insert`.
- Source de vérité : la copie de référence **après** `ensure_fresh_mv_mz_snapshot` (elle suit déjà la nouvelle version
  du jeu, exports défaits). Rien n'est relu ailleurs ; la copie n'est pas réécrite, seule sa dérive est effacée.
- Nouvelles répliques attendues :
  - segments de base : `dispatch_extract` sur la copie, exactement comme à l'ouverture ;
  - catégories optionnelles qui ont des segments (dont Keke et `plugins.js`) : candidats du même `coverage::scan`
    que l'activation.
- Appariement (E4), fichier par fichier :
  - pointeur dans une liste de commandes (`…/list/N/parameters/…`) : groupe = la liste. Plus longue sous-suite
    commune sur `(source, type compatible)` ; `unknown` est compatible avec tout. Préfixe et suffixe communs
    retirés d'abord ; au-delà de 16 M cases, repli glouton dans l'ordre (sous-suite valide, pas forcément maximale) ;
  - autre pointeur (base de données, `displayName`, notes Keke, `plugins.js`) : même clé et même source.
  - Une source modifiée devient nouvelle et non traduite ; l'ancienne ligne part aux orphelins.
- Application, dans une transaction :
  - lignes appariées mises à jour sur place : `json_key` et contexte d'extraction ; `id`, cible, statut, score et
    catégorie conservés. L'`id` gardé préserve les occurrences terminologiques (FK en cascade) ;
  - clés passées d'abord par une valeur temporaire unique (index unique partiel des catégories) ;
  - `rowid` renuméroté dans le nouvel ordre du fichier, car `get_segments` trie par `rowid` ;
  - nouvelles lignes `untranslated` ;
  - fichier JSON nouveau dans le jeu : `source_files` + segments, puis capture de sa copie de référence ;
  - lignes disparues traduites copiées dans une nouvelle table `orphaned_segments` (migration 0012), puis supprimées ;
    les non traduites sont simplement supprimées ;
  - traductions des lignes disparues ou à source modifiée ajoutées à la mémoire de traduction (`tm::insert`).
- Après validation de la transaction : dérive effacée dans la copie de référence (`SnapshotStore::clear_drift`).
- Commande : `resync_project(project_id, apply)`. `apply = false` donne l'aperçu, sans écriture. Sinon on recalcule
  et on applique. Retour : `ResyncSummary`, avec par fichier les déplacés, nouveaux, disparus et sources modifiées,
  plus des exemples bornés. MV/MZ seulement.
- Interface : bouton « Réaligner le projet… » dans le dialogue d'intégrité quand le jeu a changé, et dans l'avis de
  dérive de la couverture. `ResyncDialog` montre l'aperçu, puis « Appliquer », puis le récapitulatif. Textes fr/en.
- Hors périmètre, à lister : réglages de mise en page par message (`text_fit_overrides`, clé = pointeur du 101) et
  catégories désactivées (`parked_segments`). Ils deviennent caducs, sans risque : chacun n'est réutilisé que si la
  source est identique. Les fichiers disparus du jeu restent exportés depuis la copie, comme aujourd'hui.

**R2b fait le 2026-10-26 (Claude)**, détail : `docs/journal/2026-10-26-r2b-realignement.md`.
- Commits : `d897f54` (appariement), `fe5f9df` (commande, migration 0012, tests), `e7cb87f` (interface).
- Tests : 9 tests d'intégration dans `export_game_update.rs` (5 pour R2b : insertion MV, locuteurs et choix MZ,
  suppression + réécriture, nouveau fichier, argument de commande de plugin) ; page réordonnée couverte en
  unitaire (`engines/mv_mz/resync.rs`).
- Gate complet réel vert le 2026-10-26 sur `608bdbe` : 717 tests Rust, 142 Vitest, clippy, fmt, typecheck, lint.
- Relecture indépendante : catégorie plus proposée laissée intacte, mémoire de traduction jamais écrasée, 4 mineurs
  corrigés ; gate réel ensuite : 719 tests Rust, 142 Vitest. Suivis listés ci-dessous.
- Limites : une catégorie optionnelle n'est pas proposée dans un fichier ajouté par la mise à jour avant une
  nouvelle activation ; `text_fit_overrides` et `parked_segments` deviennent caducs (sans risque).

**Suivis R2b (relecture du 2026-10-26, mineurs non bloquants, à planifier) :**
- [ ] Repli glouton de `pair_list` (au-delà de 16 M cases) : une source répétée lointaine peut rendre orphelines les
      lignes intermédiaires (jamais mal placées). Piste : diff de Myers en O(ND).
- [ ] Fichier sans ligne déplacée : contexte (`speaker`, `context_json`, `segment_kind` `unknown`) non rafraîchi.
- [ ] `text_fit_overrides` : clé = pointeur du 101 ; avec des messages répétés identiques, un réglage peut passer au
      mauvais message après un décalage. Piste : migrer les pointeurs avec les paires déplacées.
- [ ] `orphaned_segments` : ni lecture ni restauration dans l'interface.
- [ ] Pas de garde serveur contre un réalignement pendant une traduction (seul le bouton est désactivé).
- [ ] Récapitulatif : expliquer les limites d'E4 (page insérée avant les autres, étiquette Keke insérée, ligne que
      l'extracteur actuel ne produit plus).

**Étapes communes.**
- [x] 11. Gate complet **en session cloud** (règle du 2026-10-25) : vert le 2026-10-26 sur `608bdbe`. Essai en jeu selon E5 : **non fait** (accord de l'utilisateur requis).
- [x] 12. Suivi : journal, handoff, CHANGELOG, et fermeture de S-X1 / F dans le rapport d'audit (2026-10-26). Contrôle des faux positifs de la garde R2a sur les jeux réels de la session 2 (2026-10-26, Claude, script Python en lecture seule sur la base copiée et les copies de jeux, sans build) : **0 écart** sur 37 543 lignes de 4 projets (MV 15 498, StandGirl ancien 1 191, StandGirl neuf 1 191, 借金JK 19 663), y compris 1 294 lignes traduites ; aucune différence d'espaces ni de fins de ligne. Limite : comparaison au fichier du jeu sur disque (équivalent à la copie de référence sur ces copies jamais exportées) ; `plugins.js` et étiquettes Keke non couverts. Sortie : `test/r2-false-positives.txt` (hors Git).

**Critère de sortie.** Le scénario P-2 (401 inséré) ne peut plus produire d'archive décalée, en MV comme en
MZ. La copie de référence ne met plus de japonais dans un champ non textuel. Après réalignement, l'export
remet chaque traduction à sa nouvelle place. Gate cloud vert.

**Hors périmètre.** Wolf (RW), écriture en place de l'export d'un fichier (R4), appariement approximatif
des sources modifiées (pourra s'appuyer plus tard sur la mémoire de traduction), mise en forme JSON (S-X10).

**Risques.**
- Faux positifs du contrôle de l'étape 2 : un segment dont la source enregistrée a été normalisée à
  l'extraction (espaces, fins de ligne) ne serait plus égal. Le vérifier sur les 3 jeux de la session 2 avec
  un test d'aller-retour sans changement (0 écart attendu sur 36 352 pointeurs).
- Le réalignement touche la base sur beaucoup de lignes : une transaction unique, et un aperçu du
  récapitulatif avant d'appliquer.
- Les étiquettes Keke et les catégories optionnelles ont leurs propres clés : à couvrir dans le réalignement,
  ou à exclure explicitement et à lister.

**Effort estimé.** R2a + R2a bis : M, environ 1 jour. R2b : L, 2 à 3 jours.

### Plan — RW0 : retirer `wolfrpg-map-parser` (2026-10-25, Claude) — PLAN VALIDÉ le 2026-10-25 (W1 = a, W2–W4 oui) ; étapes 1–7 faites, gate cloud vert ; fusionné (PR #11, `252bcff`)

**Pourquoi.** Décision utilisateur du 2026-10-25 : la méthode (fork d'un crate tiers, branche Git
`fix/wolf-v3-format`) est incorrecte ; une meilleure solution sera cherchée avec REA (lot RW). Le fork
`KATBlackCoder/wolfrpg-map-parser` n'existe plus sur GitHub : un clone neuf (cloud, Codex, autre poste)
ne compile plus Hoshi2Star ; seul le cache Cargo local (`21f4f76`) permet encore la compilation ici.
Bloque aussi la vérification en cloud de R1 (PR #10).

**Ce qui dépend du crate (lu dans le code, `main`).**
- Extraction : `engines/wolf/extractor.rs` — `extract_map_segments` (branche non-LZ4, `Map::parse`, l.509-581),
  `normalize_wolf_command_signatures` (l.26), `extract_common_events` (branche non-LZ4, l.832-899).
- Injection : `engines/wolf/injector.rs` — `inject_map` (branche non-LZ4, `Map::parse` + `patch_mps_strings`,
  l.122-176, l.178-243), `inject_common_events` (branche non-LZ4 + `patch_common_events_strings`, l.560-652).
- Tests : ceux qui fabriquent ou relisent des `.mps`/`CommonEvent.dat` v2 (`make_v2_common_event*`,
  `test_v2_common_event*`, `test_real_honoka_*`, relecture `Map::parse` l.992, l.1217).
- `Cargo.toml:44` (`wolfrpg-map-parser = "0.6"`) et `:61-62` (`[patch.crates-io]` vers le fork).
- **Non touché** : `v3_format/` (cartes et `CommonEvent.dat` v3.x compressés LZ4), `dat_parser.rs`
  (bases `.dat`, maison), `decrypt/`, détection.

**Conséquence pour l'utilisateur.** Toute carte `.mps` ou tout `CommonEvent.dat` **non compressé LZ4 v3**
n'est plus lisible : Wolf v2 (Honoka) en entier, et peut-être des v3.x non compressés (non vérifié).
Aujourd'hui, une carte illisible est **ignorée en silence** (`extract_all_wolf`, `eprintln!("warn: skipping")`) :
le projet s'ouvrirait avec les seules bases `.dat`, sans prévenir. À éviter.

**Décisions à valider.**
- W1. Jeu Wolf dont des cartes ou `CommonEvent.dat` ne sont pas au format v3 LZ4 :
  - (a) **recommandé** : refus d'ouvrir le projet, avec un message clair (« Wolf RPG v2 : cartes et
    événements communs pas encore pris en charge ») ;
  - (b) ouverture avec les bases `.dat` seulement, et un avertissement visible listant les fichiers ignorés.
- W2. Projet Wolf v2 déjà en base : l'export refuse avec le même message clair (pas d'écriture partielle).
- W3. Branche dédiée `chore/remove-wolfrpg-map-parser` depuis `main`, PR à part, fusionnée **avant** R1 :
  aucune branche ne compile en cloud tant qu'elle n'est pas fusionnée. Puis R1 rebasé et vérifié en cloud.
- W4. Vérification **en cloud uniquement** (règle du 2026-10-25 : le gate fait geler le poste).

**Étapes.**
- [x] 1. `extractor.rs` : erreur dédiée `ExtractorError::UnsupportedWolfFormat` pour les branches non-LZ4 ;
      `extract_all_wolf` remonte ces erreurs au lieu de les ignorer (W1).
- [x] 2. `injector.rs` : même erreur pour `inject_map` / `inject_common_events` non-LZ4 (W2) ; supprimer
      `patch_mps_strings`, `patch_common_events_strings`, `normalize_wolf_command_signatures` et les helpers
      devenus inutiles (garder `splice_wolf_strings`/`write_wolf_string` s'ils servent encore à `serialize_dat`).
- [x] 3. Message dans l'interface : erreur d'ouverture (`openProjectErrorKey`) et d'export, textes fr/en.
- [x] 4. Tests : retirer ceux qui reposent sur le crate ; ajouter « carte v2 ⇒ erreur explicite » (extraction,
      injection) et « projet v2 ⇒ ouverture refusée » ; les tests v3 et `.dat` restent inchangés.
- [x] 5. `Cargo.toml` : retirer la dépendance et le `[patch.crates-io]` ; `Cargo.lock` mis à jour (en cloud).
- [x] 6. Docs : CHANGELOG (« Removed »), `docs/references/wolfrpg-format-compatibility.md`,
      `v3_format/mod.rs` (commentaire l.7-11), règle de `tasks/lessons.md` du 2026-06-11 (v2 n'utilise plus
      le crate), rapport d'audit (S-D5 résolu par le retrait), lots R3/RW ci-dessus.
- [x] 7. Gate complet **en session cloud** sur la branche — gate cloud du 2026-10-25 sur `32d36ad` : fmt OK, typecheck OK, Vitest 124 OK (35 fichiers), clippy `--locked -D warnings` OK, `cargo test --locked` 681 OK / 0 échec / 12 ignorés, lint 0 erreur (10 avertissements préexistants), `Cargo.lock` cohérent ; il ne reste que des commentaires mentionnant `wolfrpg`. Puis PR ; fusion par l'utilisateur.

**Fait le 2026-10-25 (non compilé localement, règle « gate en cloud »).**
- `ExtractorError::UnsupportedWolfFormat` / `InjectorError::UnsupportedWolfFormat`, marqueur `WOLF_V2_UNSUPPORTED`
  (`wolf_v2_unsupported`) ; `extract_all_wolf` et `extract_wolf_project` refusent le projet entier (3 fichiers
  cités au plus) au lieu d'ignorer les cartes en silence ; ouverture annulée par la transaction (aucun projet partiel).
- Retirés : `normalize_wolf_command_signatures`, `patch_mps_strings`, `patch_common_events_strings`,
  `splice_wolf_strings`, tests v2 du crate ; `Cargo.toml` et `Cargo.lock` édités à la main (dépendances
  `encoding_rs`/`lz4_flex` déjà directes).
- Interface : `openProjectErrorKey` ⇒ `projectList.wolfV2Unsupported` ; export ⇒ `toasts.wolfV2Unsupported` ;
  « Supportés : … Wolf RPG v3 ». Nouveaux tests : extracteur (refus, liste), injecteur (carte, événements
  communs, export), e2e `wolf_v2_game_is_refused_at_open`, Vitest `projectError.test.ts`.

**Critère de sortie.** `rg wolfrpg` ne trouve plus que l'historique (CHANGELOG, journaux) ; un clone neuf
compile en cloud ; un jeu Wolf v2 donne un message clair, jamais un projet partiel silencieux ; tests v3 verts.

**Effort estimé.** S à M (environ une demi-journée), vérification en cloud comprise.

## Plan — EX : export d'essai, segments traduits seulement (2026-10-27, Claude) — ABANDONNÉ le 2026-10-27 (décision utilisateur), aucun code

**Abandon (2026-10-27, décision de l'utilisateur, après la fusion de RW).** La règle produit est maintenue :
l'export n'est autorisé que si tout ce qui doit être traduit l'est. Pas d'export d'essai pour l'utilisateur final.
Le besoin de test en jeu sera couvert par un **outil de debug** (un bouton qui extrait ou injecte pour le test).
Pistes, non validées : `debug_inject_file` (`commands/export.rs`, refuse aujourd'hui les non-traduits) et
`export_debug_json` existent déjà, sans bouton (les clés i18n `debugInject*` restent dans `fr.json` / `en.json`) ;
emplacement possible : section « Diagnostic » de `src/components/settings/DeveloperSettings.tsx`.
Ce bouton demande son propre plan. Les constats C1 à C7 ci-dessous restent valables comme référence.

**But.** Tester en jeu pendant la traduction. Aujourd'hui l'export est refusé tant qu'un segment est
`untranslated`. Le 2026-10-27, pour essayer l'export Wolf en jeu, il a fallu réduire un projet de test
à une seule carte dans la base.

**Prérequis bloquant.**
- Le lot RW (`feat/rw-wolf`, tête `9d28ae2`) **n'est pas fusionné et n'a pas de PR** (vérifié le 2026-10-27 :
  `gh pr list --state all` s'arrête à #12).
- Ce plan est écrit sur le code de `feat/rw-wolf`, qui modifie `export.rs`, `useAppHandlers.ts` et `AppDialogs.tsx`.
- L'implémentation attend la fusion de RW. Branche de travail `feat/ex-trial-export`, à créer depuis `main` après cette fusion.
- La session « Retour à la ligne des textes Wolf à l'export » travaille sur le chemin d'export Wolf
  (`collect_wolf_zip_entries`, injecteur). Il faut convenir de l'ordre des deux lots avant de toucher `export.rs`.

### Constats (lus sur `feat/rw-wolf`, non exécutés)

- **C1. L'export injecte déjà seulement les cibles non vides.**
  - MV/MZ : `export.rs:370-373`, plus `plugin_rows` `:935-947` et `linked_skill_type_renames` `:854-874`.
  - Wolf : `export.rs:1025-1028`, et l'injecteur cherche chaque clé une par une (`wolf/injector.rs:195`).
  - Un segment non traduit garde donc déjà le texte d'origine. Rien ne recopie la source dans la cible :
    `UnchangedSource` et `SourceScriptRemaining` ne sont pas déclenchés.
- **C2. L'audit QA d'export ne lit déjà que les segments qui ont une cible**, ou le statut `translated`,
  `reviewed` ou `needs_review` (`core/report.rs:97`). Il bloque sur `critical_count > 0` (`export.rs:286-295`).
  La liste des erreurs critiques est large (`qa.rs:694-713`) : fuite de contexte, expansion suspecte,
  répétition incohérente, terminologie critique… Après l'audit, une cible non vide est en `needs_review`
  **si et seulement si** elle a une erreur critique (`report.rs`, `next_status`).
- **C3. La mise en page MZ saute un message incomplet** (« not fully translated yet », `layout/plan.rs:154`,
  `:201`). Les lignes traduites d'un tel message partent sans mise en page.
- **C4. Les portes d'intégrité ne contrôlent que les valeurs prévues.**
  - MV/MZ : `verify_sources` et `verify_json_edit`.
  - Wolf : `PlannedValueMissing` ne porte que sur les clés prévues (`wolf/integrity.rs:127-151`).
  - Un segment non traduit n'est donc jamais signalé. Ces portes restent intactes.
- **C5. Le seul refus « non traduit » est dans le frontend** : `useAppHandlers.ts:66`
  (`untranslatedCount > 0` ouvre la boîte « blocked »). Hors périmètre, `debug_inject_file` refuse aussi (`export.rs:1181`).
- **C6. Mémoire des fichiers écrits (R2).**
  - Chaque export retient le sha de chaque fichier écrit, 16 au plus par fichier (`KNOWN_DISK_LIMIT`, `mv_mz/originals.rs:96`).
  - Un fichier du jeu au sha inconnu est reconstruit : l'export est défait là où la cible courante correspond
    (`core/originals.rs:164`). Sinon, R2 refuse l'export (`SourceChanged`).
  - Des essais fréquents rendent ce cas plus probable. Le risque est un refus, pas une corruption silencieuse.
- **C7. Wolf n'a pas de copie d'origine** : l'export relit le jeu (RW-6). Après décompression d'un essai,
  un segment dont on efface ensuite la traduction garde l'ancienne traduction sur disque.
  C'est le même cas, déjà connu, que pour l'export complet.

**Conséquence.** L'essai ne demande ni de recopier la source ni de nouvelle logique QA pour les non-traduits.
Il faut :
1. une commande d'export d'essai, qui partage le code de l'export complet ;
2. une règle pour les segments traduits en erreur critique (D1) ;
3. un zip marqué comme essai (D2) ;
4. le parcours dans l'interface.

### Décisions à prendre (recommandation en premier)

- **D1. Segments traduits en erreur critique, en mode essai.**
  - **(a) Recommandé : les écarter.** Ils restent d'origine, leur nombre est affiché après l'export, et l'essai n'est pas bloqué.
    - En pratique : en mode essai, filtre unique `target_text != '' AND status != 'needs_review'`, appliqué
      après l'audit (C2) à **toutes** les sources de cibles : lignes MV/MZ, `plugin_rows`,
      `linked_skill_type_renames`, `project_targets` (mise en page), segments Wolf.
    - Une cible écartée est vue comme vide par la mise en page : le message passe en « incomplet ».
  - (b) Refuser comme l'export complet. Plus simple, mais une seule fuite de contexte bloque l'essai.
  - (c) Les injecter avec un avertissement. Déconseillé : `MissingPlaceholder` et les contraintes de plugin
    peuvent casser le jeu.
- **D2. Marquage du zip.**
  - **(a) Recommandé :** nom distinct `hoshi2star-trial.zip`, plus un commentaire de zip
    (« Hoshi2Star trial export: N/M segments »). Un essai n'écrase jamais `hoshi2star.zip` et ne se confond pas avec une livraison.
  - (b) Un fichier témoin dans le zip. Déconseillé : il atterrit dans le dossier du jeu à la décompression.
  - Nom français (`hoshi2star-essai.zip`) possible : à toi de choisir.
- **D3. Changement de langue du jeu (`System.json` `locale`) en essai : recommandé, autorisé.**
  C'est la même option, décochée par défaut.
- **D4. Aucun segment exportable : recommandé, refus explicite**, sans zip vide. Dans l'interface, le bouton
  d'essai est grisé si aucun segment n'est traduit.
- **D5. Limite de 16 sha (C6) : recommandé, la noter sans la changer.** Hors périmètre, et l'échec est un refus.
  Autre choix : la porter à 64 dans ce lot, avec un test.
- **D6. Où proposer l'essai.**
  - **(a) Recommandé :** un bouton « Exporter un essai » dans la boîte « export bloqué », qui mène à une confirmation propre à l'essai.
  - (b) En plus, une entrée permanente dans la barre d'outils.

### Étapes (si D1 = a, D2 = a, D3 = oui, D4 = oui, D5 = noter, D6 = a)

- [ ] 0. RW fusionné. Créer `feat/ex-trial-export` depuis `main`. Ordre convenu avec le lot « retour à la ligne Wolf ».
- [ ] 1. **Rust, portée d'export.**
  - Factoriser le corps de `export_project` en `export_with_scope(scope: ExportScope, …)`, avec
    `ExportScope::{Full, Trial}` et un seul fragment SQL de sélection des cibles par portée.
  - `export_project` garde sa signature et son comportement (`Full`).
  - Nouvelle commande `export_trial_project(project_id, font_size, replace_existing, set_locale)
    -> TrialExport { zip_path, exported, untranslated, skipped_critical }`, enregistrée dans `generate_handler!`.
  - En `Trial` :
    - pas de refus sur `critical_count` ; les segments critiques sont écartés (D1) ;
    - refus si `exported == 0` (D4) ;
    - zip `hoshi2star-trial.zip` avec commentaire (D2) ;
    - `remember_written` comme en export complet. Il est indispensable : le jeu reçoit ces fichiers.
  - Portes d'intégrité MV/MZ et Wolf, et garde R2 : **inchangées**.
- [ ] 2. **Rust, sources de cibles.**
  - Passer la portée à `plugin_rows`, `linked_skill_type_renames`, `fitted_lines`/`project_targets`
    (une cible écartée devient vide) et `collect_wolf_zip_entries`.
  - `wolf_preflight` compte les accents sur les seules cibles exportées.
- [ ] 3. **Frontend.**
  - `useAppHandlers.ts` : état `exportTrial` ; `handleTrialExport`, qui charge le préflight et la mise en page
    puis ouvre la confirmation d'essai ; `doExport` appelle `export_trial_project` en mode essai.
  - Toast de succès propre à l'essai : chemin, plus « N exportés, M laissés d'origine, K écartés (erreur critique) ».
  - `AppDialogs.tsx` : bouton d'essai dans la boîte « blocked », grisé si rien n'est traduit ; variante d'essai
    de la confirmation, qui explique que :
    - les non-traduits restent en japonais ;
    - les erreurs critiques sont écartées ;
    - le zip est à essayer, pas à distribuer.
  - Clés i18n `fr.json` et `en.json` ; type `TrialExport` dans `types.ts`.
- [ ] 4. **Tests Rust** (`src-tauri/tests/`, sur le modèle de `export_game_update.rs` et `e2e_project_flow.rs`) :
  - a. MV, projet mixte : les traduits sont injectés, chaque valeur non traduite est identique à l'original,
    on obtient `hoshi2star-trial.zip` et non `hoshi2star.zip`, les comptes sont justes ;
  - b. segment critique (placeholder manquant) : écarté, laissé d'origine, compté ; l'export complet refuse toujours ;
  - c. mise en page MZ activée et message dont une ligne est écartée : message non mis en page, aucune ligne d'origine modifiée ;
  - d. `plugins.js` et renommage Keke d'un type de compétence écarté : non appliqués, porte Keke verte ;
  - e. R2 : jeu modifié sur disque, l'essai est refusé (`SourceChanged`) comme l'export complet ;
  - f. Wolf (archive e2e sans clé de RW) : projet mixte exporté, intégrité RW-6 verte ; second essai sur la sortie décompressée du premier ;
  - g. aucun segment exportable : refus explicite, aucun fichier écrit.
- [ ] 5. **Tests Vitest :**
  - la boîte « blocked » propose l'essai, et le grise si rien n'est traduit ;
  - l'essai appelle `export_trial_project` avec les bons arguments ;
  - le toast d'essai s'affiche ;
  - l'export complet est inchangé ;
  - l'erreur d'intégrité ouvre toujours `ExportIntegrityDialog`.
- [ ] 6. **Suivi :** CHANGELOG (Added), journal `docs/journal/`, `tasks/handoff.md`.
- [ ] 7. **Gate cloud** sur la branche poussée (push après ton accord) : fmt, clippy `--all-targets -D warnings`,
  `cargo test --locked`, typecheck, Vitest, lint. Aucun build ni test local.
- [ ] 8. **Essai en jeu** (avec ton accord) : un projet MV/MZ et un projet Wolf à moitié traduits ;
  zip d'essai décompressé sur une copie.

### Limites assumées (à écrire dans l'interface ou dans la doc)

- Wolf : effacer une traduction après avoir décompressé un essai ne remet pas le japonais (C7).
- MV/MZ : un fichier dont toutes les cibles ont été effacées n'est pas dans le zip, et le jeu garde la version d'un essai précédent.
- MV/MZ : un message partiellement traduit mélange japonais et traduction, sans mise en page (C3).
- Les références croisées propres aux plugins (noms cherchés par chaîne) peuvent échouer en jeu tant que
  tout n'est pas traduit : c'est justement ce que l'essai sert à révéler.

**Critère de sortie.**
- Un projet à moitié traduit produit `hoshi2star-trial.zip` sans toucher aux segments non traduits.
- Portes d'intégrité et R2 inchangées ; export complet inchangé.
- Tests Rust et Vitest verts au gate cloud.

**Effort estimé.** M (environ une journée), gate cloud compris.

## Plan — DX : export de debug pour tester en jeu (2026-10-27, Claude) — PLAN VALIDÉ le 2026-10-27 (DX-1 à DX-3 = défauts) ; implémentation en cours sur `feat/dx-debug-export`

**En bref.**
- Un bouton **« Export de debug »**, visible seulement quand « Afficher les outils de diagnostic » est coché
  (réglages, `developerTools`, désactivé par défaut), pour les projets MV/MZ et Wolf.
- Il écrit `hoshi2star-debug.zip` : traductions présentes injectées, le reste laissé d'origine.
- **Ce qu'il ne touche jamais :**
  - l'export normal (`export_project`, sa boîte, sa règle « tout traduit » et son refus sur erreur critique) ;
  - les portes d'intégrité MV/MZ et Wolf ;
  - la garde R2.

**Pourquoi c'est sûr, et en quoi c'est différent d'EX.**
- Le moteur est le même que celui du plan EX abandonné : les constats C1 à C7 de « Plan — EX » restent valables.
  L'export injecte déjà seulement les cibles non vides, les portes ne contrôlent que les valeurs prévues,
  et la mise en page saute les messages incomplets.
- Ce qui change :
  - l'emplacement : outil de diagnostic, rien dans le parcours d'export normal ;
  - une commande séparée ;
  - un zip marqué debug.

**Pourquoi pas les commandes debug existantes.**
- `debug_inject_file` et `export_debug_json` (`commands/export.rs:1156`, `:1359`) ne sont appelées par aucun écran
  et n'ont aucun test.
- `debug_inject_file` est inadaptée :
  - elle écrit **dans le dossier du jeu** ;
  - elle ne traite qu'un fichier ;
  - elle refuse les non-traduits ;
  - pour Wolf, elle écrit des fichiers libres que le jeu ignore, puisqu'il lit ses archives.
- On les laisse telles quelles. Leur retrait éventuel fera l'objet d'un suivi séparé.

### Décisions (défaut recommandé en premier)

- **DX-1. Segments traduits en erreur QA critique : les écarter** (laissés d'origine, nombre affiché).
  - Le filtre `target_text != '' AND status != 'needs_review'`, appliqué après l'audit, doit couvrir toutes les sources
    de cibles (détail dans « Plan — EX », D1) : lignes MV/MZ, `plugin_rows`, `linked_skill_type_renames`,
    `project_targets` (mise en page), segments Wolf.
  - Autre choix : tout injecter. Déconseillé : `MissingPlaceholder` et les contraintes de plugin peuvent casser le jeu.
  - **Effet de bord accepté :** l'audit écrit les statuts et scores QA, comme avant un export normal.
- **DX-2. Aucune option** (pas de taille de police, pas de changement de langue). La mise en page MZ s'applique
  d'après les réglages du projet, comme à l'export.
- **DX-3. Laisser `debug_inject_file`, `export_debug_json` et les clés `debugInject*` en place** (suivi à part).

### Étapes (avec les défauts)

- [x] 0. Branche `feat/dx-debug-export` depuis `main` (`2d9ecd7` ou plus récent).
  - WR est reporté (« Plan — WR ») : DX passe avant.
  - WR touche `apply_font_prefix` et `collect_wolf_zip_entries` ; il se mettra à jour sur DX à sa reprise.
- [x] 1. **Rust, sélection des cibles.**
  - Extraire de `export_project` le cœur commun : lecture des cibles, injection, portes d'intégrité, écriture du zip,
    `remember_written`.
  - Ajouter un paramètre `ExportScope::{Release, Debug}` et un fragment SQL unique par portée, transmis à
    `plugin_rows`, `linked_skill_type_renames`, `fitted_lines`/`project_targets` (cible écartée = vide)
    et `collect_wolf_zip_entries`.
  - `export_project` garde sa signature et son comportement (`Release`) ; ses tests existants doivent rester verts sans modification.
- [x] 2. **Rust, commande** `export_debug_project(project_id) -> DebugExport { zip_path, exported, untranslated, skipped_critical }`,
  ajoutée au `generate_handler!` unique de `lib.rs`.
  - Audit QA, sans refus sur `critical_count` : les segments critiques sont écartés (DX-1).
  - Refus explicite si `exported == 0`.
  - Pas de préfixe de police, pas de `locale`.
  - Écrit `hoshi2star-debug.zip` à la racine du jeu, avec le commentaire de zip
    « Hoshi2Star DEBUG export — not for distribution (N/M segments) ».
  - `remember_written` reste appliqué comme à l'export normal.
- [x] 3. **Frontend.**
  - Dans `AppToolbar.tsx`, bouton « Export de debug » à côté du Pilote A/B, si `developerTools` est coché et que
    le moteur est `mv_mz` ou `wolf`.
  - Boîte de confirmation en une étape :
    - les non-traduits et les segments en erreur critique restent d'origine ;
    - à décompresser sur une **copie** du jeu ;
    - à ne pas distribuer ;
    - pour Wolf : sans copie d'origine, un zip décompressé sur le vrai jeu devient la base des exports suivants.
  - Toast de succès avec le chemin et les trois nombres.
  - Une erreur d'intégrité ouvre `ExportIntegrityDialog` comme à l'export normal.
  - Ajouter les clés i18n `fr`/`en`, le type `DebugExport` dans `types.ts`, et une phrase dans `settings.developer` sur l'export de debug.
- [x] 4. **Tests Rust** (`src-tauri/tests/`, sur le modèle de `export_game_update.rs` et `e2e_project_flow.rs`) :
  - projet MV/MZ mixte : traduits injectés, valeurs non traduites identiques à l'original, `hoshi2star-debug.zip` écrit,
    `hoshi2star.zip` absent, nombres justes ;
  - segment critique (placeholder manquant) : écarté et compté ;
  - projet Wolf mixte (archive e2e sans clé) : intégrité RW-6 verte ;
  - R2 : jeu modifié sur disque ⇒ refus `SourceChanged` ;
  - aucun segment exportable ⇒ refus, aucun fichier écrit ;
  - `export_project` refuse toujours un projet avec erreur critique (inchangé).
- [x] 5. **Tests Vitest :**
  - bouton absent si le réglage est décoché ;
  - bouton présent pour `mv_mz` et `wolf` si coché, absent pour les autres moteurs ;
  - appel de `export_debug_project` ;
  - toast de debug ;
  - la boîte d'export normale est inchangée (refus « bloqué » si des segments sont non traduits).
- [x] 6. **Suivi :** CHANGELOG (Added, outil de diagnostic), journal `docs/journal/`, `tasks/handoff.md`.
- [ ] 7. **Gate cloud** (non exécuté ; code écrit sans compilation locale) sur la branche poussée (push après ton accord) : fmt, clippy `--all-targets -D warnings`,
  `cargo test --locked`, typecheck, Vitest, lint. Aucun build ni test local.
- [ ] 8. **Essai en jeu** (avec ton accord) : un projet Wolf et un projet MV/MZ à moitié traduits, zip décompressé sur une copie.

**Suivi séparé (non autorisé par ce plan) :** retirer `debug_inject_file`, `export_debug_json` et les clés `debugInject*` inutilisées.

**Critère de sortie.**
- Avec le réglage de diagnostic coché, un projet à moitié traduit produit `hoshi2star-debug.zip`.
- L'export normal est strictement inchangé.
- Gate cloud vert.

**Effort estimé.** M (environ une journée), gate cloud compris.

## Plan — WR : retour à la ligne des textes Wolf à l'export (2026-10-27, Claude) — PLAN VALIDÉ le 2026-10-27 (WR-E0 à WR-E6 = recommandations) ; repris le 2026-10-27 ; WR-1 à WR-9 faits, gate final vert sur `4221f9e`, PR ouverte

**But.** Wolf ne coupe pas les lignes. Constaté en jeu le 2026-10-27 (Wolf 2.23, essai RW-9) : une traduction
plus longue que l'original sort du cadre (« Thank you for downloading th… »), et des choix débordent.
Les traductions LLM ajoutent aussi des retours à la ligne parasites. Mise en page **à l'export seulement** ;
les cibles en base ne changent pas, comme pour le text fitting MZ.

**Prérequis.**
- RW (`feat/rw-wolf`, tête `9d28ae2`) **n'est pas fusionné et n'a pas de PR** (vérifié le 2026-10-27,
  `gh pr list --state all` s'arrête à #12). Ce plan est lu sur le code de `feat/rw-wolf`.
- Le lot EX (plan validé, ci-dessus) touche aussi `collect_wolf_zip_entries` : ordre à convenir (WR-E0).
- La livraison par archive reconstruite (RW-3/RW-5) n'est pas modifiée.

### Constats (lus ou mesurés le 2026-10-27, sans build)

- **K1. Modèle Wolf.**
  - Un message (commande 101) est **un seul segment**, lignes séparées par `\n` ; préfixe de visage `@N\n` en tête.
  - Chaque choix (102) est un segment (`…/choices/i`). Clés = index de commande (`extractor.rs:276`, `:455`).
  - Les champs de base de données sont dessinés par le 基本システム, à des largeurs propres à chaque écran.
- **K2. Rien à réutiliser côté Wolf, beaucoup côté MZ.**
  - `mv_mz/layout/font.rs` : `GameFont` (TTF/WOFF1), `Metrics::Estimated` (demi-chasse = ½ em, pleine chasse = 1 em,
    exact pour ＭＳ ゴシック) ; `wrap.rs` : coupures UAX #14, codes jamais coupés, coupe équilibrée.
  - `text.rs::TokenKind` (`Text`, `Newline`, `Color`, `Icon`, `Position`, `FontSize`, `Inserted{sample}`, `Control`,
    `Unknown`) suffit à décrire les codes Wolf.
  - La géométrie et le tokenizer MZ restent propres à MZ.
- **K3. Police réelle.**
  - `Game.dat` 2.23 est en clair. Format WolfTL (`GameDat.hpp`) : police principale `M+ 2c medium`,
    sous-polices `Arial Black`, `ＭＳ ゴシック`. Le fichier `mplus-2c-medium.ttf` est à la racine du jeu
    (latin proportionnel : 0,49 em par lettre anglaise en moyenne).
  - Jeu 3.658 : polices `font*.ttf.wolfx` chiffrées WolfX (non lisibles, `decrypt/wolfx.rs`) ⇒ `Metrics::Estimated`.
  - Autres jeux de `RAE-PLAN/` : polices `.ttf`/`.otf` livrées dans le dossier.
  - Les réglages numériques de `Game.dat` (taille de police par défaut, espacement, résolution) sont dans
    `m_unknown1`, un tableau de 22 octets que WolfTL ne nomme pas. Pour 2.23 :
    `10 04 08 01 3c 01 01 03 00 01 00 06 09 00 00 04 04 01 01 00 00 01`. **Non décodé.**
- **K4. Largeur des lignes d'origine, jeu 2.23** (18 cartes + `CommonEvent.dat`, en colonnes demi-chasse) :
  - messages avec visage : 1 717 messages, **3 lignes au plus** ; largeur p99 45, max 52 ;
  - messages sans visage : 4 lignes au plus (5 pour un message d'erreur système) ; largeur p99 48 ;
  - choix : p99 20, max 34.
  - Ce sont des **bornes basses** de la largeur utile, pas la largeur de la fenêtre.
- **K5. Une donnée en jeu ne colle pas au modèle simple.**
  - Le texte coupé, exporté avec `\f[18]`, mesure environ **276 px** dans la vraie police : « ※Thank you for downloading th ».
  - Les lignes japonaises d'origine de la même fenêtre mesurent **320 à 336 px** si la taille par défaut est 16 px.
  - Elles s'affichaient pourtant en entier.
  - Avec une taille par défaut de 16 px et sans espacement entre caractères, il faudrait environ 7 px d'espacement
    par caractère pour réconcilier les deux mesures : peu plausible.
  - Deux lectures restent possibles :
    - **taille par défaut d'environ 13 px ou moins** : le `\f[18]` choisi à l'export agrandissait alors le texte
      d'environ 40 % et causait à lui seul une bonne part du débordement. Un export sans préfixe peut déjà aider ;
    - **police remplacée sous Wine** : le jeu ne dessinerait pas avec `mplus-2c-medium.ttf`.
  - ⇒ **Pas de constante de largeur sans calibrage en jeu** (étape WR-1).
- **K6. Retours parasites : cause trouvée.**
  - Dans le projet `APP`, on voit par exemple « …River~" ⏎ ⏎! », « including ⏎, and may differ », « …the work ⏎. ».
  - Le tokenizer envoie chaque `\n` au LLM comme un jeton `⟦ph_n⟧` (`placeholders.rs`, motif `\n`). Une réponse
    où il manque un jeton est rejetée (`llm/tokenizer.rs:250`, `MissingPlaceholder`).
  - Le modèle doit donc les replacer quelque part, et il les jette en fin de phrase.
  - Pour un message Wolf, la position d'un `\n` dans une cible LLM n'a donc **aucun sens**, sauf cas protégés (R3).
- **K7. Ordre dans l'export** (`export.rs::collect_wolf_zip_entries`) :
  - `apply_font_prefix` s'applique d'abord, à **tous** les segments Wolf, choix et base de données compris ;
  - puis `wolf_to_memory`, qui replie les caractères hors Shift-JIS (`œ`→`oe`, `«`→`"`), compte `folded_texts`
    et contrôle chaque fichier produit (RW-6).
- **K8. Réglages MZ verrouillés sur MZ.**
  - `text_fit::enabled_kinds`, `set_text_fit` (via `support`), `qa.rs:133` (`drop_line_width`) et `report.rs:116`
    ne s'appliquent qu'à `mv_mz`.
  - Dernière migration : `0012`.
- **K9. Point de calibrage tiré de l'essai DX** (2026-10-27, captures de l'utilisateur, zip de debug **sans** `\f`) :
  - méthode : largeurs mesurées avec `fontTools` sur `mplus-2c-medium.ttf`, avancées divisées par `unitsPerEm` ;
  - texte visible avant le bord de l'écran (~595 px de capture), sur trois messages :
    - « ※Thank you for downloading the trial version of » : 23,45 em ;
    - « You can select the difficulty level for the fishing » : 23,64 em ;
    - « The difficulty level can be changed anytime by ir » : 23,32 em ;
  - les trois donnent **25,2 à 25,5 px/em** : le jeu dessine bien avec les métriques de la police livrée, sans
    substitution visible sous Wine. Cela lève en partie K5, dont la mesure était faite avec `\f[18]` ;
  - les lignes japonaises d'origine de la carte titre mesurent **22 em au plus**.
  - ⇒ **Budget mesuré en em** : la taille de police s'annule. Le budget d'un jeu vaut la largeur de ses lignes d'origine
    dans sa propre police, par type de fenêtre ; aucune mesure de fenêtre en pixels n'est nécessaire. Ici :
    ~22 em sûrs ; débordement constaté au-delà de ~23 em.
  - Reste à vérifier avec WCAL : fenêtre avec visage, choix, effet d'un `\f[n]`, police chiffrée (WolfX, estimation).
  - Capture A (WCAL) recoupe K9 : 16,0 px par chiffre de 0,63 em, soit **25,4 px/em**.
- **K10. Largeur des lignes d'origine en em, dans la vraie police, sur tout le jeu 2.23** (2026-10-27, fontTools ;
  codes retirés ; textes à `\ax`/`\ay`/`\mx`/`\my`/`<C>`/`<R>` exclus) :
  - sans visage, cartes : 409 lignes, p99 21 em, **max 22 em** ⇒ conforme à K9 ;
  - sans visage, `CommonEvent.dat` : max 32,9 em ; 29 lignes au-delà de 23 em. Ce sont surtout les messages
    d'erreur du 基本システム (événement 143), qui débordent sans doute aussi en japonais ;
  - avec visage, cartes : p99 22 em, **max 25 em** ; 4 lignes au-delà de 23 em, dont la ligne de 25 em reprise dans
    l'écran L de WCAL ;
  - avec visage, `CommonEvent.dat` : p99 24 em, max 28 em.
  - ⇒ Deux conséquences :
    - le budget (WR-3) doit être une statistique robuste par type, et non le maximum : il faut écarter les messages
      système, qui débordent probablement eux-mêmes ;
    - **les lignes avec visage dépassent celles sans visage** : la fenêtre avec visage n'est peut-être pas plus
      étroite. C'est le point clé à vérifier en jeu.

### Décisions à prendre (recommandation en premier)

- **WR-E0. Base de travail.**
  - (a) Recommandé : attendre la fusion de RW, puis `feat/wr-wolf-wrap` depuis `main`, après EX ou avant selon ton choix.
    EX ne touche que le filtre des cibles, WR le texte : le conflit est petit, mais il faut un ordre.
  - (b) Brancher depuis `feat/rw-wolf` tout de suite. À éviter : deux lots empilés sur une PR non ouverte.
- **WR-E1. Largeur utile.**
  - (a) Recommandé : **par jeu et par type** (message avec visage / sans visage). Le budget en em vaut le p99 des
    largeurs des lignes d'origine, mesurées avec la police du jeu ; il est corrigé par le facteur trouvé au calibrage
    (WR-1) et modifiable par projet (WR-E4). Sans police lisible : `Metrics::Estimated`.
  - (b) Constantes par résolution. Rejeté : chaque 基本システム dessine sa fenêtre à sa manière.
- **WR-E2. Retours à la ligne.**
  - (a) Recommandé : `Reflow` par défaut pour Wolf. Chaque message est nettoyé (R3), rejoint puis recoupé, **même
    s'il tient déjà** : les `\n` des cibles LLM sont mal placés par construction (K6).
  - `Keep` reste possible : on garde les retours de la cible, on retire les seuls parasites évidents (R3.4) et on
    coupe les lignes trop larges.
- **WR-E3. Trop de lignes pour la fenêtre.** Wolf n'a pas de code de nouvelle page connu. Ajouter des commandes 101
    changerait la structure de l'événement (clés par index, contrôle RW-6) : **exclu**.
  - (a) Recommandé : réduire la police du message (`\f[m]` en tête, après `@N\n`) jusqu'à `min_font_size`, puis
    laisser le message tel quel et le signaler.
  - (b) Laisser et signaler seulement.
  - Nouvelle page seulement si le calibrage trouve un code qui le fait.
- **WR-E4. Réglages.**
  - (a) Recommandé : réutiliser `project_text_fit` (`enabled_dialogue`, `line_breaks`, `overflow`, `min_font_size`)
    en levant le verrou `mv_mz` pour Wolf. `Overflow::NewPage` est refusé pour Wolf.
  - Migration `0013` : colonnes nullables `wolf_width_em`, `wolf_face_width_em`, `wolf_max_lines`,
    `wolf_face_max_lines` (`NULL` = valeur mesurée).
  - Activé par défaut pour les projets Wolf ? Recommandé : **non**, comme MZ ; la boîte d'export le propose.
- **WR-E5. Périmètre v1.**
  - (a) Recommandé :
    - messages 101 des cartes et de `CommonEvent.dat` ;
    - choix 102 signalés seulement : largeur cible > largeur d'origine, surtout s'ils sont collés à un bord (`<R>`).
      Ils sont réduits seulement si le calibrage montre que `\f` agit sur un choix ;
    - **base de données hors v1** : largeurs inconnues, dessin propre au 基本システム.
- **WR-E6. Cause des parasites (K6).** Ne plus exiger du LLM le nombre exact de `\n` dans un message Wolf :
    recommandé comme **lot séparé** (pipeline LLM, hors export). WR nettoie à l'export dans tous les cas.

### Règles (si E1 = a, E2 = a, E3 = a)

- **R1. Tokenizer Wolf** (`engines/wolf/layout/text.rs`, nouveau), produit des `mv_mz::layout::text::Token` :
  - `@N\n` en tête : retiré, recollé tel quel en sortie ; il impose la largeur « avec visage » ;
  - `\c[n]` → `Color` ; `\f[n]` → `FontSize(n)` ;
  - `\i[n]` → `Inserted { sample }`, fait d'espaces pleine chasse de la largeur mesurée en WR-1.
    `TokenKind::Icon` vaut la constante MZ de 36 px (`text.rs:293`). Si l'échantillon ne suffit pas, WR-4 ajoute
    un petit paramètre de largeur d'icône, signalé dans la PR ;
  - `\r[base,ruby]` → `Inserted { sample: base }` ;
  - valeurs insérées : `\v[n]`, `\v?[n]`, `\self`, `\cself`, `\sys` → échantillon « 0000 » ; `\s[n]`, `\sysS`,
    `\udb`/`\cdb`/`\sdb` → échantillon de 6 caractères pleine chasse, valeur prudente signalée comme estimée ;
  - `\E`, `\!`, `\.`, `\^`, `\>`, `\<`, `\A±` → `Control` (sans largeur) ; `\\` → barre visible ;
  - texte contenant `\ax`, `\ay`, `\mx`, `\my`, `\space[n]`, `\-[n]`, `<L>`, `<C>`, `<R>` : **laissé tel quel**, compté comme « non ajusté (codes de position) ».
- **R2. Mesure.**
  - Largeur d'un caractère : celle du texte **replié** quand le fichier est Shift-JIS (`fold_for_shift_jis`),
    plus l'espacement trouvé en WR-1.
  - La sortie garde le texte non replié : l'injecteur replie ensuite et `folded_texts` reste juste.
  - Le budget venu des lignes d'origine est exprimé en em **à la taille par défaut du jeu S0**.
    Pour mesurer à une autre taille (préfixe `\f[n]` d'export, réduction R5), il faut connaître S0 : budget en px
    = budget em × S0, puis mesure de la cible à la taille `n` ou `m`.
  - S0 inconnu (ni `Game.dat` décodé, ni champ manuel rempli) :
    - mise en page à la taille du jeu seulement, sans préfixe ;
    - pas de réduction ;
    - avec un préfixe d'export, la mise en page est indisponible et la boîte d'export le dit.
- **R3. Nettoyage avant recoupe (mode Reflow).**
  1. Toujours gardés : le préfixe `@N\n` ; les lignes vides (paragraphe) ; une ligne qui commence par un code
     d'alignement ou par une indentation pleine chasse (`　`) ; une première ligne « nom : » quand la ligne
     d'origine en est une (`魚淫さん：`).
  2. Tous les autres `\n` deviennent une espace ; aucun séparateur pour une langue cible sans espaces (zh/ja/ko,
     comme `no_space_join` en MZ).
  3. Les espaces sont normalisées : pas de doublon, pas d'espace avant `. , ! ? ; : … ) 」 』`, ni après `( 「 『`.
     Espaces en début et en fin de ligne retirées.
  4. En `Keep`, seul R3.3 s'applique, plus la suppression des `\n` suivis uniquement de ponctuation (« \n. »).
- **R4. Recoupe.**
  - Avec `wrap::pieces` et `wrap::wrap` (UAX #14, coupe équilibrée), sur la largeur du type de message.
  - Une ligne trop large même seule (un mot très long) est laissée et signalée.
- **R5. Lignes en trop** (E3 = a ; seulement si S0 est connu, voir R2) :
  - essayer `\f[m]` pour m allant de la taille de départ vers `min_font_size`, en recoupant à chaque essai ;
  - le code s'écrit en tête du message, après `@N\n`. S'il y a déjà un préfixe d'export, on le **remplace**
    (même règle que `apply_font_prefix` avec `replace_existing`), sans l'empiler ;
  - si rien ne tient : message laissé nettoyé et recoupé, puis signalé.
- **R6. Choix** (E5 = a) : pas de changement, mesure seulement. Ils sont signalés au rapport et en contrôle qualité.

### Étapes

- [ ] **WR-0.** Décisions E0–E6 **validées le 2026-10-27 (recommandations)**. Reste : branche `feat/wr-wolf-wrap`
  depuis `main` après la fusion de RW, ordre avec EX à convenir. WR-1 à WR-3 n'en ont pas besoin (hors dépôt).
- [ ] **WR-1. Calibrage en jeu** (avant tout code ; ton accord, ~15 min de ton côté).
  - Variante `RAE-PLAN/essais/wolf-v223/WCAL` (hors Git), construite comme W1/W3 avec `wolf_v2.py` et `dxa6.py`.
    Elle contient, dans des messages de `sys＿タイトル.mps` :
    - des règles graduées (`0123456789` numérotées par dizaines, `MMMM…`, `iiii…`), avec et sans `@2`, à la
      taille par défaut puis à `\f[18]` ;
    - un message de 6 lignes, pour la capacité par fenêtre ;
    - une ligne avec `\i[1]` ;
    - un choix centré long, un choix `<R>` long, et un choix précédé de `\f[12]`.
  - Tu lances le jeu et tu fais des captures avec spectacle `-a`.
  - Résultats attendus : largeur utile en px (avec et sans visage), lignes par fenêtre, espacement entre
    caractères, taille par défaut, effet de `\f` sur un choix. Ils expliquent K5.
  - **Contrôle de validité** : dans la vraie police, le rapport de largeur `MMMM` / `iiii` vaut environ 0,8 / 0,3.
    Une police de repli à chasse fixe donne environ 1 / 1. Dans ce cas, Wine remplace la police : le calibrage
    ne vaut pas pour les joueurs Windows, et il faut d'abord faire charger la police du jeu.
  - Même chose sur 3.658 (`Metrics::Estimated`), facultatif.
  - **WCAL construite le 2026-10-27** (`RAE-PLAN/wolf/_outils/build_wolf_wcal.py`, hors Git) : 16 textes de
    `SYS＿タイトル.mps` (écrans A à M), relecture conforme ; archive reconstruite (204 388 312 octets),
    1 373 fichiers relus conformes, clé et page de codes inchangées. Fiche : `RAE-PLAN/essais/wolf-v223/WCAL.FICHE.md`.
    - Essai du 2026-10-27 : seule la capture **A** a été faite (`WCAL-captures/A.png`). Elle montre :
      - les choix `<R>` du menu titre partent de x ≈ 233 et sortent de l'écran, en 640 × 480, sans agrandissement ;
      - le pas est de 16,0 px par chiffre, identique avec `\f[12]` : `\f` n'agit pas sur un choix ;
      - le 3e choix, laissé d'origine, n'est plus visible. Non vérifié sur `W0` ;
      - indice, à confirmer par l'écran B : taille de police des choix de 24 à 26 px.
    - **Reprise WR, ajustée par K9/K10 (2026-10-27)** : la largeur sans visage est connue. WCAL n'est pas
      reconstruite : on capture **6 écrans**, et on fait défiler les autres sans les capturer.
      - **B** : bord intérieur de la fenêtre sans visage, en em. La règle est lue contre le cadre, pas contre
        le bord de l'écran (K9 mesurait au bord de l'écran).
      - **C** : `\f[18]` ⇒ correspondance entre `\f[n]` et px/em. Nécessaire pour combiner le budget au préfixe
        d'export et pour la réduction R5.
      - **D** et **K** : capacité en lignes et comportement de la fenêtre (6 lignes), sans puis avec visage.
      - **I** : bord de la fenêtre avec visage, en em, par la règle.
      - **L** : la ligne d'origine de 25 em avec visage tient-elle ? (K10).
      - Écrans non capturés : E (icônes, rares en dialogue), F et J (redondants avec C), G (lignes système hors
        budget), H (les choix centrés s'agrandissent, vu en W2), M (redondant avec C).
      - Police WolfX (3.658) : pas de variante maintenant. `Metrics::Estimated` reste une limite signalée.
  - [x] **Résultats WR-1 (2026-10-27).** L'utilisateur a capturé A à L ; les captures sont dans `WCAL-captures/`
    (`A-2`, `B`, `C`, `D`, `E`, `F`, `GH`, `I`, `J`, `K`, `L`). Mesures en Python (PIL) :
    - **Rendu.** La fenêtre de 640 × 480 est le jeu natif en 320 × 240 agrandi 2 fois. Les mots 320 et 240 sont dans
      `Game.dat`, données après les chaînes.
      - Avances arrondies au pixel, à la taille par défaut : chiffre 16 px, `M` 21 px, pleine chasse 26 px,
        soit **25,4 à 26 px/em**.
      - C'est la vraie police : le rapport `M` / `i` est conforme, sans police de repli.
    - **Taille par défaut = `\f[12]`** : F (`\f[12]`) est identique à B au pixel près.
      - **`\f[18]`** (C, J) : 25 px par chiffre, 39 px en pleine chasse, soit environ 39 px/em = **1,5 fois**.
      - La taille est donc proportionnelle à n, environ 2,17 px/em par unité de n (rendu agrandi 2 fois compris).
      - ⇒ **K5 expliqué** : l'export RW-9 en `\f[18]` agrandissait le texte de 50 %.
    - **Fenêtre de message.** Cadre de x = 21 à 614, texte dès x = 41 (marge de 20 px), soit 573 px jusqu'au cadre
      (≈ 22,3 em) et environ 553 px avec une marge symétrique à droite (≈ 21,5 em).
      - Le texte n'est **pas coupé au cadre** : il continue jusqu'au bord de l'écran.
    - **Avec visage (`@N`), même largeur** (cadre de 27 à 619, texte dès 47). Dans ce jeu, le portrait est un buste
      derrière la fenêtre et le nom est dans un onglet au-dessus : aucun rétrécissement.
    - **4 lignes par fenêtre**, avec ou sans visage (D, K). La 5e est dessinée sous le cadre et coupée par l'écran ;
      la fenêtre ne grandit pas.
    - **L** : la ligne d'origine de 25 em (avec visage) **déborde** jusqu'au bord de l'écran, « ね。 » coupés. C'est un
      défaut du jeu d'origine : le budget ne peut pas être le maximum.
    - **Icône `\i[n]`** : 20 px à la taille par défaut (≈ 0,78 em).
    - **Choix.**
      - Centrés (H, 60 chiffres) : la fenêtre grandit et sort de l'écran des deux côtés.
      - `<R>` du titre (A) : débordement à droite.
      - Effet de `\f` sur un choix : **non tranché**, car `\f[12]` vaut la taille par défaut.
      - Le 3e choix du titre est invisible avec de longs choix, vu deux fois.
    - ⇒ **Budget de ce jeu : 22 em, 4 lignes**, avec ou sans visage. Il concorde avec K9 (débordement au-delà de
      ~23 em) et avec K10 (lignes d'origine des cartes : max 22 em sans visage, p99 22 em avec visage).
- [x] **WR-2. Taille par défaut du jeu** (2026-10-27) : **non lisible dans les fichiers ⇒ champ manuel** (R2).
  - `基本フォントサイズ` n'est qu'un *nom* de variable système (type 6 `システム変数名` de `SysDatabase`, sans valeur).
  - `CDataBase` type 18 `基本ｼｽﾃﾑ用変数` : « システム基本フォントサイズ » vaut 0, avec la note « valeur posée par
    l'initialisation automatique du système » : la valeur n'existe qu'à l'exécution.
  - `Game.dat` (format WolfTL relu en Python) : les mots 320 et 240 (résolution) sont présents, mais aucun 12.
    `m_unknown1` reste non décodé.
  - Conséquence (R2) : la taille du jeu est un champ du projet, vide par défaut. Sans elle, pas de réduction, et
    un texte qui contient `\f[n]` (dont le préfixe d'export) est laissé tel quel et signalé.
    **Pour le jeu 2.23 : 12** (WR-1).
  - Scripts de lecture (hors Git) : `sysdb.py`, `cdb.py` dans le dossier de travail de la session.
- [x] **WR-3. Règle de budget** (2026-10-27).
  - Mesure sur les messages des cartes (`MapData/`, sans les choix, sans `CommonEvent.dat`, K10) dans la police du jeu :
    - largeur = p99 des largeurs de lignes en em ;
    - lignes = le maximum de lignes d'un message ;
    - textes à codes de position ou à `\f` exclus ;
    - au moins 20 lignes, sinon pas de mesure et réglage manuel ;
    - **pas de marge**.
  - 2.23 (fontTools) : p95 21,0, **p99 22,0**, p99,5 23,0, max 25,0 em ; nombre de lignes : 561 × 1, 769 × 2, 80 × 3,
    **1 × 4**. ⇒ **22 em, 4 lignes**, soit exactement la mesure en jeu (cadre à 22,3 em).
  - Un seul budget pour tous les messages, avec ou sans visage : le visage ne rétrécit pas la fenêtre de ce jeu (WR-1).
    Pour un jeu où il la rétrécirait, il reste le réglage manuel. Un budget par type sera ajouté si un jeu le demande.
- [x] **WR-4. Rust, mise en page** (2026-10-27, **non compilé**) : `engines/wolf/layout/`.
  - `text.rs` : jetons Wolf vers les `Token` MZ (R1).
    - `\i` : échantillon d'un caractère pleine chasse ;
    - `\s`, `\sysS`, bases de données, `\cself[5-9]` : 6 caractères pleine chasse ;
    - nombres : « 0000 » ;
    - le ruby est mesuré par sa base ;
    - codes de position et alignements : texte marqué « positionné ».
  - `fit.rs` :
    - `measure_budget` (WR-3) ;
    - `fit_message` : R3 (nettoyage), R4 (`wrap::pieces`/`wrap`), R5 (réduction par `\f[m]` en tête, qui remplace
      un `\f` de tête), sortie « encore trop long » recoupée.
  - `mod.rs` : `is_fitted_key`, `is_budget_key`, `find_game_font`. La police est le **seul** `.ttf`/`.otf` du
    dossier du jeu ; sinon les largeurs sont estimées. **Écart** : pas de lecture du nom de police dans `Game.dat`.
  - **Écart R2** : la largeur est mesurée sur le texte **non replié** Shift-JIS. Les écarts de largeur du repli
    (é/e, «/") sont négligeables, et le compte `folded_texts` de l'injecteur reste exact.
- [x] **WR-5. Branchement dans l'export** (2026-10-27, **non compilé**).
  - `WolfExportFit` (`commands/wolf_text_fit.rs`) est chargé dans `write_export` quand `enabled_dialogue` est actif.
  - Il est appliqué dans `collect_wolf_zip_entries` après `apply_font_prefix`, avant `wolf_to_memory`, pour les
    portées Release et Debug. RW-6 relit le texte ajusté.
  - Résumé et clés « trop long / non ajusté » journalisés. Le résumé chiffré est aussi dans la boîte d'export, via le
    `scan_text_fit` déjà appelé quand la mise en page est active.
  - **Écarts** : pas de champ dans `WolfExport` ni dans `preflight_export` ; **les choix ne sont pas signalés**
    (R6 reporté : aucune règle fiable de largeur pour les choix, WR-1). La boîte de dialogue le dit.
- [x] **WR-6. Réglages et contrôle qualité** (2026-10-27, **non compilé**).
  - Migration `0013` : `wolf_width_em`, `wolf_max_lines`, `wolf_base_font_size` dans `project_text_fit`.
  - `TextFitSettings` :
    - les mêmes champs (`serde(default)`) ;
    - `default_for("wolf")` : réduire, minimum 8 ;
    - `validate_wolf` : refus de `new_page` et des descriptions.
  - Commandes :
    - `get_text_fit` : branche Wolf, avec `wolf: WolfFitInfo` et des notes ;
    - `scan_text_fit` : comptes par message ;
    - `set_text_fit` : valide pour Wolf.
  - `enabled_kinds` ouvert à Wolf, sans descriptions. QA (`qa.rs`, `report.rs`) : la largeur de ligne n'est plus
    signalée pour les messages Wolf ajustés.
  - Interface :
    - bouton « Mise en page » aussi pour Wolf ;
    - `TextFitDialog` en variante Wolf : pas de descriptions ni de nouvelle page ; taille du jeu, largeur et lignes
      (vides = mesurées) ; fenêtre mesurée affichée ;
    - textes fr/en.
- [x] **WR-7. Tests écrits** (2026-10-27, **non exécutés**).
  - Unitaires Rust :
    - `layout/text.rs` : 4 tests ;
    - `layout/fit.rs` : 12 tests (budget p99 et police synthétique, parasites K6, préfixe de visage, nom, lignes
      vides, indentation, Keep, CJK, espace français, codes insécables, ruby, positionné, `\f` sans taille, réduction) ;
    - `layout/mod.rs` : 2 tests + `wolf_real_budget` `#[ignore]` (`H2S_WOLF_FIT_MAPS`, `H2S_WOLF_FIT_FONT` : attend
      21 à 22,5 em et 4 lignes sur 2.23) ;
    - `core/text_fit.rs` : réglages Wolf.
  - Intégration : `wolf_export_rewraps_messages_when_text_fitting_is_on` (e2e). Les tests Wolf existants couvrent
    l'export sans mise en page.
  - Vitest : variante Wolf de `TextFitDialog`.
  - Écart : le test du repli Shift-JIS est sans objet (voir WR-4).
- [x] **Relecture indépendante** (2026-10-27, agent, lecture seule, sans compilation) : aucune erreur de
  compilation ni de clippy repérée ; chaque attente de test retracée à la main et jugée juste. Corrigé :
  - `set_text_fit` refuse d'activer la mise en page Wolf si la fenêtre est inconnue. Sinon le contrôle qualité
    masquerait la largeur des lignes alors que l'export ne mettrait rien en page ;
  - colonnes Wolf ajoutées à `REQUIRED_COLUMNS` (`db/pool.rs`) ;
  - analyse dans `spawn_blocking`, comme pour MZ ;
  - largeur mesurée arrondie à 0,1 em à l'affichage ;
  - « Ouvrir » ne bascule pas sur l'aperçu, qui ne lit que MZ.
  Gardés, notés :
  - le contrôle qualité masque aussi la largeur des messages que l'export laissera « non ajustés » (codes de
    position, `\f` sans taille du jeu) ;
  - `max_lines` reste le maximum des cartes : sur 2.23, un seul message de 4 lignes, et un centile donnerait 3,
    contre 4 mesurées en jeu.
- [x] **WR-8. Gate cloud** après ton accord pour pousser : fmt, clippy `--all-targets -D warnings`,
  `cargo test --locked`, typecheck, Vitest, lint. Aucun build ni test local.
  - **Gate du 2026-10-27 sur `95e7a76`** (session cloud, vrai dictionnaire lindera) :
    - fmt OK ; typecheck OK ; Vitest **153/153** (145 sur `main`, dont le cas Wolf) ;
    - clippy `--all-targets -D warnings` : 0 avertissement ;
    - lint : 0 erreur, 10 avertissements, tous sur `main` ;
    - `cargo test --locked --no-fail-fast` : **785 OK / 1 échec / 15 ignorés**.
  - Tests WR : `layout::text` 4/4, `layout::fit` 12/12, `layout` 2/2 (+ `wolf_real_budget` ignoré),
    `core::text_fit` 4/4, e2e `wolf_export_rewraps_messages_when_text_fitting_is_on` OK.
  - Seul échec : `fresh_schema_and_repeated_startup_are_idempotent` (`tests/terminology_migration.rs:205`), qui fige
    la liste des migrations à `1..=12`. Passé à `1..=13` (`f02e174`).
  - **Relance sur `f02e174`** (session cloud, vrai dictionnaire lindera) : fmt OK ;
    `cargo test --locked --no-fail-fast` **786 OK / 0 échec / 15 ignorés** ; test des migrations OK. Le reste du gate
    est inchangé depuis `95e7a76` (seul un test a changé) : **gate vert**.
  - **Gate final sur `4221f9e`** (après les corrections de l'essai WR-9, session cloud, vrai dictionnaire lindera) :
    - fmt OK ; typecheck OK ; Vitest **153/153** ;
    - clippy `--all-targets -D warnings` : 0 avertissement ;
    - `cargo test` **786 OK / 0 échec / 15 ignorés** ;
    - lint : 0 erreur, 10 avertissements, tous sur des lignes venues de `main` (`git blame`).
- [x] **WR-9. Essai en jeu** (ton accord) : le projet `APP` 2.23 réexporté. Attendu : le message de remerciement
  et les répliques de Gyoin dans le cadre, sans ligne « . » isolée.
  - 2026-10-27 :
    - **Boîte Mise en page.** L'app a été lancée depuis le worktree, ce qui a appliqué la migration 13. Écarts vus,
      corrigés dans l'interface (fichier de la boîte et textes fr/en) :
      - listes déroulantes illisibles en thème sombre ; défaut déjà présent dans la version MZ ;
      - remarques Wolf en anglais, sous le titre MZ des plugins.
    - **Réglages enregistrés :** messages ajustés, réduire, minimum 8, 4 lignes, taille du jeu 12, largeur mesurée
      (22 em).
    - **Export.** La fenêtre « Appliquer une taille de police » propose `\f[18]` : réponse « Ignorer ». Le défaut 18
      est un piège pour Wolf (K5) : amélioration à prévoir.
    - **Vérifié hors jeu** (archive `APP/Data.wolf` relue avec `dxa6.py` et `wolf_v2.py`) :
      - les 27 messages sont recomposés, sans ligne « . » ni « ! » isolée ;
      - `@2`/`@4` sont conservés ;
      - 3 lignes au plus ;
      - ligne la plus large : 21,77 em, pour un budget de 22.
      Les choix ne sont pas modifiés (prévu).
    - **En jeu : OK** (10 captures dans `RAE-PLAN/essais/wolf-v223/WR9-captures/`, hors Git) :
      - remerciements, avertissements et difficulté sur 3 lignes, dans le cadre ;
      - répliques de Gyoin avec cartouche « ??? » et buste, donc `@2` reconnu ;
      - la ligne la plus large (« …I haven't seen in a while, ») tient avant le bord ;
      - aucun « . » isolé ;
      - les choix du menu titre et de la difficulté tiennent (textes courts).
    - Suite de l'essai : les remarques Wolf ne sont plus envoyées par le backend (texte anglais) ; la boîte de
      dialogue les écrit en fr/en d'après les réglages en cours.
- [x] **Suivi WR (hors lot)** : la fenêtre d'export « Appliquer une taille de police » proposait `\f[18]` par défaut.
  Pour Wolf, c'est 1,5 fois la taille du jeu 2.23 (K5). **Écrit le 2026-10-27, demande de l'utilisateur**, branche
  `fix/wolf-export-font-default` empilée sur `feat/wr-wolf-wrap` (PR #16 encore ouverte) :
  - `scan_font_status` renvoie `game_font_size` (Wolf : taille du jeu des réglages de mise en page) ;
  - pour Wolf, `FontSizeDialog` propose cette taille ; si elle est inconnue, le champ est vide et « Appliquer » est
    grisé jusqu'à une saisie, avec une ligne d'aide qui rappelle que « Ignorer » garde la taille du jeu ;
  - MV/MZ inchangé (18) ;
  - tests : Vitest `FontSizeDialog.test.tsx` (3 cas) et e2e `wolf_font_scan_reports_the_game_font_size`.
  - **Gate cloud vert sur `61dc603`** (poussé avec l'accord de l'utilisateur) :
    - fmt, typecheck OK ; Vitest **156/156**, dont les 3 cas de `FontSizeDialog` ;
    - clippy `--all-targets -D warnings` : 0 avertissement ;
    - `cargo test` **787 OK / 0 échec / 15 ignorés**, dont `wolf_font_scan_reports_the_game_font_size` ;
    - lint : 0 erreur, et les 10 mêmes avertissements que `main`.

**Critère de sortie.** Sur 2.23, aucun message 101 traduit ne sort du cadre en jeu, sauf ceux que le rapport
signale. Les codes, `@N` et l'intégrité RW-6 sont intacts. Le gate cloud est vert.

**Hors périmètre, noté.** Base de données (E5) ; cause LLM des `\n` (E6) ; aperçu de mise en page Wolf ;
WolfX (polices 3.658 illisibles) ; indentation pendante japonaise après `※` (non reproduite en cible).

**Effort estimé.** M à L, selon WR-1/WR-2 : 1 à 2 jours, gate compris, plus l'essai en jeu.

## Plan — WR-E6 : ne plus imposer au LLM les retours à la ligne des messages Wolf (2026-10-27, Claude) — PLAN VALIDÉ le 2026-10-27 (E6-E1 à E6-E6 = recommandations) ; E6-1 à E6-5 écrits, non compilés

**But.** Décision WR-E6 (plan WR, constat K6) : le LLM n'a plus à replacer chaque `\n` d'un message Wolf. Lot séparé
de WR, côté pipeline LLM ; l'export n'est pas modifié. Branche `feat/wr-e6-soft-breaks`, worktree `../Hoshi2Star-e6`,
partie de `origin/feat/wr-wolf-wrap` (`090e445`) : la PR #16 n'est **pas fusionnée** (vérifié le 2026-10-27) et ce lot
réutilise son module `engines/wolf/layout/`.

### Constats (lus le 2026-10-27 sur `090e445`, sans build)

- **E6-K1. Transport.** Le prompt envoie des unités JSON, mais la réponse portable est en lignes `[N] texte`
  (`llm/provider.rs::parse_numbered_response`, découpe par `lines()`). Un `\n` brut ne peut donc pas revenir du
  modèle : un retour est soit un jeton, soit absent.
- **E6-K2. Pourquoi le modèle les jette en fin de phrase.** `prompts/translate/default.toml` : « every ⟦ph_N⟧ token
  MUST appear… If natural placement is impossible, keep the token at the end ». `Tokenizer::validate` rejette un
  jeton manquant ou en double (`MissingPlaceholder`) ; `split.rs:178` relance puis coupe le lot. D'où « …the work ⏎. ».
- **E6-K3. Un seul point de restauration.** Toutes les réponses LLM, relance sémantique comprise
  (`semantic_retry` passe par `llm_translate_with_split`), sont restaurées dans `llm/split.rs:178`.
  `Tokenized` n'est construit que dans `tokenizer.rs`.
- **E6-K4. QA.** `qa::check_with_rules` tokenise la source et exige chaque original dans la cible : un `\n` source
  absent de la cible donne `MissingPlaceholder`, **critique** (`is_critical`) ⇒ relance sémantique puis
  `needs_review`. Il n'y a pas de contrôle du nombre de lignes ; `LineTooLong` (−10, non critique) mesure les
  4 premières lignes contre 40 demi-chasses pour Wolf (`LineWidthConfig::wolf_default`). Appels : pipeline
  (`check_with_context`), relance sémantique, `commands/qa.rs`, `commands/project.rs:388` (édition),
  `core/report.rs`, `commands/pilot.rs` (MV/MZ).
- **E6-K5. Message ou base de données ?** Les segments Wolf sont tous `segment_kind = "unknown"`, sans
  `context_json`. Seule la clé les distingue (`is_fitted_key` : `MapData/…` ou `CommonEvents/…`, hors
  `/choices/`). Pour Wolf, `build_context_bundles` rend un contexte vide (`SegmentContextBundle::default()`).
- **E6-K6. Éditeur.** Le frontend affiche les cibles en `whitespace-pre-wrap` et n'attend aucun nombre de `\n`
  (`PH_RE_WOLF` exclut le retour à la ligne). MV/MZ : un segment par ligne 401, `\n` seulement dans les champs
  multi-lignes (descriptions, profils), structurels ⇒ **MV/MZ hors lot, inchangé**.
- **E6-K7. Mesure sur le jeu 2.23** (projet DX de ta base, copie en lecture seule, Python ; 3 202 segments) :
  - messages : **1 455 retours** hors préfixe `@N\n`, aucun message à codes de position ;
  - retours « structurels » candidats : ligne vide 0 ; ligne 0 « nom : » 3 (`魚淫さん：`, `？？？：`) ;
    ligne suivante commençant par `※` 3 ;
  - **faux amis**, à laisser souples :
    - ligne suivante indentée par `　` : 26. C'est la suite d'une parenthèse `（…` ;
    - ligne suivante commençant par `「` : 23. Ce sont des citations dans la phrase
      (`…おかあさ～ん` ⏎ `「新しくできた水族館」に…`) ;
    - après `」` : 6, phrase qui continue ;
  - base de données : 21 retours, en **`\r\n`** (20 sur 21), dans des descriptions « 2 lignes max ». Les messages
    n'ont jamais de `\r`.
  - ⇒ Avec la règle E6-E2, environ **6 retours sur 1 455 restent obligatoires**.
- **E6-K8. Outils réutilisables** (PR #16) : `wolf::layout::text::{tokenize, split_face_prefix}`,
  `fit::is_label`, et `mv_mz::layout::wrap::{pieces, wrap(…, Some(n))}`. Ce dernier donne la coupe la plus
  équilibrée en **exactement n lignes** (codes jamais coupés, UAX #14, CJK compris).

### Décisions à prendre (recommandation en premier)

- **E6-E1. Traitement d'un retour souple.**
  - (a) Recommandé : **envoyé comme une jonction**, puis recoupé après la réponse (E6-E4). Jonction vide entre deux
    caractères pleine chasse (cas japonais courant), une espace sinon. Le modèle reçoit une phrase continue ; il n'a
    plus de jeton à caser.
  - (b) Jeton facultatif (`validate` l'ignore). Rejeté : le prompt pousse toujours à garder les jetons, en fin de
    phrase au besoin. Les parasites resteraient dans la cible enregistrée ; seul le rejet disparaîtrait.
  - (c) Tout joindre sans recouper. Rejeté : avec la mise en page d'export désactivée (défaut Wolf), chaque message
    sortirait sur une seule ligne, et `LineTooLong` sur presque tous.
- **E6-E2. Retours structurels**, décidés sur la **source seule** (avant l'appel, seule la source existe), envoyés
  comme aujourd'hui en jetons obligatoires :
  - le préfixe `@N\n` (jeton existant, inchangé) ;
  - toute ligne vide (les deux retours qui l'entourent) ;
  - le retour après une ligne 0 « nom : » (`is_label` de WR) ;
  - le retour avant une ligne qui commence par `※`, `・` ou un marqueur de liste (`●○■□◆◇★☆` et chiffres cerclés
    `①…⑳`) ;
  - message avec codes de position ou d'alignement (`\ax`, `\ay`, `\mx`, `\my`, `\space`, `\-`, `<L>`, `<C>`, `<R>`) :
    **tous** ses retours restent obligatoires. C'est le comportement actuel.
  - Pas structurels : l'indentation `　`, une ligne qui commence par `「`, la fin `」` (E6-K7).
- **E6-E3. Périmètre.**
  - (a) Recommandé : **messages 101** des cartes et de `CommonEvent.dat` (`is_fitted_key`) seulement. Les choix
    n'ont pas de retour. La base de données garde le comportement actuel : retours en `\r\n`, 21 cas sur le jeu, pas
    de mise en page d'export.
  - (b) Toute la base Wolf aussi. À éviter dans ce lot : il faudrait gérer `\r\n` et les champs de liste.
  - Sélection par la **clé**, transmise jusqu'au choix du jeu de jetons et au contrôle qualité. Les projets
    existants sont couverts sans migration. Alternative rejetée : un nouveau `segment_kind`, qui demanderait une
    migration, un remplissage des projets existants, et il changerait des comportements liés à `"dialogue"`.
- **E6-E4. Recoupe après la réponse.**
  - (a) Recommandé : chaque bloc (texte entre deux retours structurels) est recoupé en **autant de lignes que dans
    la source**, de la façon la plus équilibrée (`wrap(…, Some(n))`, largeurs estimées : pleine chasse 1 em,
    demi-chasse ½ em). Si c'est impossible (texte trop court), on essaie n − 1 lignes, et ainsi de suite.
    - On ne dépasse jamais le nombre de lignes d'origine : la fenêtre le tenait.
    - Aucune donnée du jeu n'est nécessaire.
    - La largeur reste l'affaire de la mise en page d'export (WR), qui rejoint et recoupe de toute façon.
  - (b) Recouper sur la largeur mesurée par WR quand le projet a la mise en page Wolf active. Plus tard, si (a)
    ne suffit pas sans mise en page.
  - Recoupe seulement sur les réponses du LLM. TM, édition manuelle et cibles déjà en base ne changent pas.
- **E6-E5. Cibles déjà traduites.** (a) Recommandé : pas de reprise automatique. Tu retraduis si tu veux ;
  l'export WR nettoie de toute façon. (b) Commande de recoupe en masse : hors lot.
- **E6-E6. Prompt.** Inchangé : avec (a), il n'y a plus de jeton de retour souple à placer.

### Étapes (si E1 à E5 = a)

- [x] **E6-0.** Plan validé le 2026-10-27 (recommandations). Base : **empilé sur `feat/wr-wolf-wrap`** sans attendre la
  fusion de #16 (décision de l'utilisateur) ; la PR visera `main` une fois #16 fusionnée.
- [x] **E6-1. `engines/wolf/line_breaks.rs`** (nouveau ; écrit le 2026-10-27, **non compilé**).
  - `LinePlan` : nombre de lignes source de chaque bloc.
  - `soft_breaks(source) -> (HashSet<usize>, LinePlan)` : décalages des `\n` souples dans le texte (règles E6-E2) ;
    rien de souple si le message est positionné.
  - `joiner(prev, next) -> &str` : `""` entre pleine chasse, `" "` sinon.
  - `rebreak(target, &LinePlan) -> String` : préfixe `@N\n` gardé, blocs recoupés selon E6-E4. Si le nombre de blocs
    ne correspond pas (réponse JSON d'Ollama contenant un `\n` brut), la cible est laissée telle quelle.
- [x] **E6-2. Tokenizer** (`llm/tokenizer.rs` ; écrit, **non compilé**).
  - Nouveau `Engine::WolfMessage`, même motif `RE_WOLF`. Dans la fermeture de `replace_all`, un `\n` dont le
    décalage est souple renvoie la jonction au lieu d'un jeton. Le préfixe `@N\n` reste un jeton, car il est trouvé
    avant le motif `\n`. `Engine::Wolf` ne change pas (base de données, `filter::needs_translation`).
  - `Tokenized.line_plan: Option<LinePlan>` et `Tokenized::restore(&self, response)` : `Tokenizer::restore`, puis
    `rebreak`.
  - `Engine::for_segment(engine, kind, context_json, json_key: Option<&str>)` : `WolfMessage` si le projet est Wolf et
    que la clé est un message. Les 8 appels sont mis à jour (`None` pour MV/MZ).
- [x] **E6-3. Pipeline** (écrit, **non compilé** ; nouveau `llm/context/wolf.rs`).
  - `build_context_bundles` : branche `"wolf"` qui lit `json_key` par segment (`SegmentContextBundle.json_key`).
  - `bundle.tokenizer` transmet la clé ; `split.rs` restaure par `tokenized[i].restore(resp)`.
- [x] **E6-4. Contrôle qualité** (écrit, **non compilé**).
  - `QaSemanticContext.json_key` et paramètre `json_key` de `check_segment`, pour que la QA choisisse le même jeu
    de jetons que le pipeline. Sinon tout message multi-lignes serait `needs_review` (E6-K4).
  - Appels : pipeline, relance sémantique, `commands/qa.rs`, `commands/project.rs:388` (avec `s.json_key` dans la
    requête), `core/report.rs`, et les tests qui construisent la structure (9 littéraux).
- [x] **E6-5. Tests** (écrits le 2026-10-27, **non exécutés** ; vérifiés au gate). Fixtures tirées des vrais cas K6 :
  - `line_breaks` : règles structurelles (ligne vide, nom, `※`, positionné) ; faux amis (`　`, `「`) laissés souples ;
    jonction ; recoupe en n lignes, repli sur moins, préfixe `@N`, cible CJK, nombre de blocs différent ;
  - tokenizer : `WolfMessage` sans jeton pour un retour souple, avec jeton pour un retour structurel ; `Wolf`
    inchangé (`test_wolf_multiline` doit passer tel quel) ;
  - QA : un retour souple absent n'est pas `MissingPlaceholder` pour une clé de message ; il l'est toujours pour
    une clé de base de données ;
  - pipeline (fournisseur simulé) : message Wolf de 3 lignes, réponse sans retour ⇒ acceptée du premier coup
    (aucune relance), cible enregistrée sur 3 lignes, sans ligne « . » isolée.
  - Recherche par valeur avant d'écrire (leçons du 2026-10-26) : tests qui utilisent `"\n"` avec `Engine::Wolf`,
    `MissingPlaceholder`, le test de relance de `pipeline.rs` (~ligne 1481), les littéraux `QaSemanticContext`.
- [x] **Relecture indépendante** (2026-10-27, agent, lecture seule, sans compilation) : aucune erreur de compilation
  ni d'avertissement clippy probable ; toutes les attentes de test retracées à la main. Corrigé :
  - nom, note et jonction lus sur le **texte visible** (codes retirés) : `\c[2]魚淫さん：\c[0]` est un nom,
    `\c[2]※…` une note, et `…う\c[0]` ⏎ `\c[2]え…` se joint sans espace ;
  - un `\f[n]` au milieu d'un bloc ne déséquilibre plus la coupe (taille neutralisée pour la mesure).
  Gardés, notés :
  - une décoration de bord protégée qui contient un `\n` (`-----\nあ\nい`) ajoute un bloc : la cible est laissée telle
    quelle, sans recoupe ;
  - `balance` retire les espaces en tête et en fin d'un bloc recoupé.
- [x] **E6-6. Gate cloud** après ton accord pour pousser : fmt, clippy `--all-targets -D warnings`,
  `cargo test --locked`, typecheck, Vitest, lint. Aucun build ni test local.
  **Vert le 2026-10-27** sur `38033e9` (code identique à `f414e62`) : fmt OK, typecheck OK, Vitest 153/153,
  clippy 0 avertissement, `cargo test --locked --no-fail-fast` **803 OK / 0 échec / 15 ignorés** (786 sur la branche
  parente, +17 nouveaux), lint 0 erreur (10 avertissements connus). Les 17 tests E6 passent. Vrais jeux non couverts
  (tests `#[ignore]`) : découpage vérifié en synthétique seulement.
- [x] **E6-7. Essai réel (facultatif, ton accord).** Retraduire les 27 messages du projet `APP`, puis comparer
  les cibles avant et après : aucun mot perdu, aucune ligne de ponctuation seule.
  **Fait le 2026-10-27** : 27/27 messages retraduits par le LLM (26 entrées de TM fautives supprimées d'abord, sauvegarde `backups/hoshi2star-avant-essai-e6-20261027-215036.db`). Avant : 9 lignes de ponctuation seule, 5 lignes finales vides, mots perdus (#94, #95, #96). Après : **0 ligne de ponctuation seule, 0 ligne vide, 27/27 au nombre de lignes de la source**, lignes équilibrées (écart ≤ 4 caractères en général), `※` gardé, aucun mot perdu à la lecture, 27/27 `translated` (aucun `needs_review`). Scores QA 70 à 100 : −10 par ligne au-delà de 40 colonnes (`LineTooLong`, avertissement) ; la largeur reste à la mise en page de l'export (WR). Hors E6 : coupe après un trait d'union (« H- ⏎ scenes », #98) ; noms instables d'un message à l'autre (Gyoin/Uo-in, Inmame/Andō : glossaire).

**Critère de sortie.** Un message Wolf traduit par le LLM n'est plus rejeté pour un retour à la ligne souple. Sa
cible a des retours bien placés, au plus autant de lignes que la source, et aucun texte perdu. MV/MZ et la base Wolf
sont inchangés. Gate cloud vert.

**Effort estimé.** M : environ 1 jour, gate compris.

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

## Installation BMAD pour Codex et Claude — 2026-09-21

Périmètre : module principal BMM, intégrations locales Codex et Claude Code,
français, conservation des skills et du suivi partagé. Aucun code applicatif.

- [x] Vérifier les prérequis et la version stable officielle : BMAD 6.12.0.
- [x] Vérifier les options de l'installateur et les deux intégrations disponibles.
- [x] Installer BMM pour les deux outils dans ce dépôt.
- [x] Vérifier les fichiers installés et la préservation de l'existant.
- [x] Actualiser le point de reprise et consigner les commandes d'utilisation.

Preuves et limites : `docs/journal/2026-09-21-installation-bmad.md`.
Guide : `docs/bmad.md`. Découverte dans une nouvelle session de chaque outil
encore à vérifier ; aucun workflow applicatif n'a été lancé.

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

## ✅ Feature — Pack d'échange `.h2s` (partage/reprise de projet) (2026-07-07) — TERMINÉE (code + vérif live), commit/release en attente

> Objectif : permettre à un traducteur de partager l'état complet de sa
> traduction (segments + statuts + glossaire ± TM) pour qu'un autre
> utilisateur de Hoshi2Star **reprenne là où il s'est arrêté**, sans jamais
> distribuer les fichiers du jeu. C'est le « format .h2s » prévu de longue
> date dans la couche Export (CLAUDE.md). Le `.hoshi2star.json` n'est qu'un
> marqueur informatif — aucune traduction dedans.

### Format du fichier

`<Jeu>.h2s` = archive ZIP contenant exactement :

| Entrée | Statut | Contenu |
|---|---|---|
| `manifest.json` | obligatoire | `formatVersion` (int, =1), `appVersion`, `engine`, `gameTitle`, `langPair`, `createdAt`, `senderProjectId`, par fichier : `{fileName, fileType, segmentCount, translatedCount}` |
| `segments.json` | obligatoire | tableau `{fileName, jsonKey, sourceText, targetText, status, qaScore}` — **uniquement les segments à cible non vide** (élimine le risque « écraser avec du vide », réduit la taille) |
| `glossary.json` | optionnel | termes projet + termes globaux utilisés, tous réimportés comme termes **projet** chez le destinataire (ne pas polluer son glossaire global) |
| `tm.tmx` | optionnel | opt-in à l'export (checkbox) ; import via l'upsert `ON CONFLICT` existant (migration 0005) |

Identité d'un segment entre deux machines : **`(fileName, jsonKey, sourceText)`** —
jamais les IDs (UUID locaux à chaque base). Vérifié sur la base dev réelle
(3 projets, >24k segments) : `(source_file_id, json_key)` unique partout,
mais AUCUNE contrainte UNIQUE ne le garantit → le matching doit rester
déterministe en présence de doublons (appariement ordinal : n-ième
occurrence ↔ n-ième occurrence).

### Validations à l'import (dans cet ordre, messages i18n dédiés)

1. ZIP lisible + `manifest.json` présent → sinon « Ce fichier n'est pas un
   pack Hoshi2Star » (cas fréquent : l'utilisateur choisit le ZIP
   `export_project` destiné aux joueurs).
2. `formatVersion` ≤ version supportée → sinon « pack créé avec une version
   plus récente de Hoshi2Star, mettez à jour ».
3. `engine` ≠ moteur du projet actif → **refus sec** (pack Wolf sur projet MV/MZ).
4. `langPair` ≠ → refus sec.
5. `gameTitle` ≠ → avertissement non bloquant (dossiers renommés, versions).
6. Anti-zip-bomb : lire uniquement les 3 entrées connues, en mémoire, taille
   décompressée plafonnée (256 Mo), jamais d'extraction sur disque avec les
   chemins de l'archive.
7. Aucun projet ouvert → « Ouvrez d'abord votre copie du jeu » (l'import
   n'extrait rien : les segments locaux doivent déjà exister).

### Dry-run OBLIGATOIRE (préviz avant toute écriture)

Chaque segment du pack est classé :
- ✅ **applicable** — `(fileName, jsonKey)` trouvé, `sourceText` identique, politique OK
- ⚠️ **conflit local** — cible locale non vide et différente → selon politique choisie
- ⚠️ **source modifiée** — clé trouvée mais `sourceText` différent (jeu mis à
  jour) → jamais appliqué par défaut ; option « appliquer en needs_review »
- ❌ **orphelin** — fichier ou clé introuvable → compté, listé dans le rapport

### Politique de collision (choix utilisateur, défaut = le plus sûr)

1. **Compléter** (défaut) : n'écrit que si le segment local est `untranslated`/cible vide
2. **Écraser sauf révisés** : remplace `translated`/`needs_review`, préserve `reviewed`
3. **Tout écraser** : confirmation forte requise

Statuts importés conservés (c'est le cœur de la « reprise ») ; `qaScore`
importé à titre indicatif, la QA live recalcule de toute façon.

### Sécurité / robustesse

- Application dans **une seule transaction SQLite** : tout ou rien.
- **Backup automatique avant import** : l'app exporte d'abord l'état courant
  dans `backup-avant-import-<date>.h2s` (app data dir) → annulation = réimport
  de ce backup en mode « Tout écraser ». (Pas d'undo en base sinon.)
- serde sur structures typées, champs inconnus ignorés (compat versions futures).
- Textes du pack = non fiables : échappés dans l'UI du rapport, repassent par
  le pipeline tokenizer/QA normal.
- Import idempotent : réimporter 2× le même pack en « Compléter » → 0 écrit.
- Pack tronqué (transfert interrompu) → CRC ZIP + parse strict → erreur propre.
- Réimport dans le projet d'origine = légitime (backup/restauration).

### Glossaire

Dédup par `(sourceText, targetText)` ; conflit (même source, cible
différente) → conserver l'existant + le signaler dans le rapport.

### UX

- Export : bouton « Partager le projet (.h2s) » barre projet → dialog save → toast.
- Import : wizard 3 étapes — fichier → rapport dry-run + choix de politique →
  rapport final « X appliqués / Y conflits / Z source modifiée / W orphelins ».
- Événement `h2s://project/import-done` ; i18n FR/EN complet.

### Implémentation

- [x] `core/h2s_pack.rs` — types serde + writer/reader ZIP (anti-zip-bomb 256 Mo,
      entrées connues seules, jamais d'extraction disque) + 8 tests round-trip
- [x] `commands/pack.rs` (module dédié plutôt qu'export.rs/project.rs) :
      `export_h2s_pack` (+ option TM), `preview_h2s_import` (dry-run typé
      `ImportBlocker`), `apply_h2s_import` (transaction unique + backup auto
      `<app_data>/backups/backup-avant-import-<date>.h2s` + événement
      `h2s://project/import-done`) — enregistrés dans le `generate_handler!`
- [x] UI : `PackExportDialog` (checkbox TM), `PackImportWizard` (rapport dry-run +
      Select politique + confirmation forte « tout écraser » + cases source
      modifiée/glossaire/TM + rapport final), 2 boutons toolbar (Share2 /
      PackageOpen), listener refresh SegmentGrid sur import-done, i18n FR/EN
      complet (`pack.*`), types TS (`ImportPreview`/`ImportReport`/…)
- [x] Tests (8 + 8) : round-trip, champs inconnus ignorés, ZIP invalide/sans
      manifest, formatVersion futur, doublons de clé (appariement ordinal),
      3 politiques, source modifiée, idempotence « Compléter », glossaire
      dédup/conflits, TM jamais écrasée
- [x] Tests Vitest wizard (3) : dry-run → apply fill → rapport ; « tout écraser »
      bloqué sans confirmation (stubs jsdom hasPointerCapture/scrollIntoView pour
      Radix Select) ; blocker moteur → message dédié
- [x] Gate complet : typecheck ✅ · **55 Vitest (+3)** ✅ · lint 0 err (8 warn
      inchangés) ✅ · clippy 0 ✅ · **418 Rust (+16) + 3 intégration** ✅
- [x] Vérif live MCP (projet Wolf réel Inko, 1948 seg) : export réel (ZIP inspecté)
      → wipe cible → preview 1 applicable/1947 identiques → apply fill → segment
      restauré + backup écrit → idempotence (0 appliqué) → fill préserve un conflit
      local + grille rafraîchie sur import-done → overwrite_except_reviewed restaure
      → refus engineMismatch (pack Wolf sur projet MV) et notAPack (package.json) ;
      dialog export vérifié à l'écran
- [x] CHANGELOG.md (Added) + journal `docs/journal/2026-07-07-h2s-exchange-pack.md`
- [x] Commit/push/release : `71a6111` (feat) + `8b92dbe` (fix ui badge) +
      `f5e301b` (docs) + `0a42ff0` (bump), tag `v0.4.10`, CI verte,
      **release v0.4.10 publiée** (latest.json → 0.4.10) le 2026-07-07

---

## ✅ Fix — Wolf : ordre @N/taille de police (2026-07-05) — TERMINÉE

> 3e bug Wolf de la journée, suite directe LZ4 (v0.4.7) + encodage (v0.4.8).
> L'utilisateur signale (captures avant/après) que le nom + portrait du
> personnage disparaissent dans certains dialogues, remplacés par le texte
> littéral « @2 » affiché. Cause : `apply_font_prefix` collait toujours
> `\f[N]` en position 0, poussant le marqueur de personnage Wolf `@N\n` hors
> de tête de chaîne — le moteur ne le reconnaît plus. Journal :
> `docs/journal/2026-07-05-wolf-font-prefix-speaker-order.md`.

- [x] `export.rs::RE_WOLF_SPEAKER_PREFIX` + `split_wolf_speaker_prefix` —
      sépare un `@N\n` en tête avant d'insérer/détecter le code de police
- [x] `apply_font_prefix` (wolf) : marqueur + code + reste, jamais code + marqueur
- [x] `scan_font_status`/`strip_font_prefix` mis à jour pour rester cohérents
- [x] Gate complet : clippy 0 ✅ · **402 Rust (+8)** ✅ (8 nouveaux tests)
- [x] Vérif live end-to-end (MCP Tauri, réapplication police 23 sur le
      projet réel) : `CommonEvent.dat` frais → `@2\n\f[23]"Haa..."` correct
- [x] CHANGELOG.md (Unreleased → Fixed) + journal
- [ ] Commit/push/release : confirmé par l'utilisateur, en cours

## ✅ Fix — Wolf v3.x unpacked : version guess + encoding mismatch (2026-07-05) — TERMINÉE

> Suite directe du fix LZ4 (v0.4.7) : l'utilisateur a restauré une copie de secours
> de `DataBase.dat`/`CDataBase.dat`, puis un nouvel export échouait avec
> « dat parse error: encoding error: invalid utf-8 sequence of 1 bytes from index 14 ».
> Cause : `guess_wolf_version_from_structure` ne sait détecter la version que via une
> archive `.wolf` — un jeu distribué sans archive (Data/ en clair, cas de Densyanai_Inko)
> retombait sur le défaut v2.0/SJIS même si ses `.dat` sont réellement v3.5/UTF-8 ;
> `serialize_dat_type` utilisait ce défaut erroné au lieu du `is_utf8` par fichier déjà
> calculé (mais ignoré), Shift-JIS-encodant tout caractère non-ASCII traduit dans une
> base UTF-8. Journal : `docs/journal/2026-07-05-wolf-unpacked-version-encoding.md`.

- [x] `detector.rs::guess_wolf_version_from_loose_dat` — fallback sondant le magic de
      `BasicData/SysDatabase.dat` avant le défaut v2.0 codé en dur (3 tests)
- [x] `injector.rs::encode_for_wolf(text, is_utf8: bool)` (au lieu de `&WolfVersion`) ;
      `serialize_dat_type` encode depuis `dat.is_utf8` (par fichier) au lieu du `version`
      externe ; `inject_dat` garde `_version` (renommé, inutilisé) pour la symétrie de
      signature avec `inject_map`/`inject_common_events` (1 test)
- [x] `dat_parser.rs::read_wolf_string` — repli Shift-JIS quand le décodage UTF-8 échoue
      sur une base déclarée UTF-8 : répare à la lecture les fichiers déjà corrompus par ce
      bug (le prochain export réussi les réécrit proprement en UTF-8) (1 test)
- [x] Gate complet : typecheck ✅ · 52 Vitest ✅ · clippy 0 ✅ · **394 Rust (+6)** ✅,
      dont `test_real_inko_database_segments` qui échouait sur le fichier réel de
      l'utilisateur avant ce fix et passe maintenant
- [x] Vérif live end-to-end (MCP Tauri, projet réel) : « Tout exporter » sans erreur,
      zip généré, re-décodage du `DataBase.dat` frais → `使用時文章[戦闘]` de アイスエッジ
      = `"cast Ice．Edge!"` (point plein cadratin correctement UTF-8, mojibake disparu)
- [x] CHANGELOG.md (Unreleased → Fixed) + journal
- [ ] Commit/push/release : en attente de confirmation utilisateur

## ✅ Feature — Recherche globale projet (concordance search) (2026-07-04) — TERMINÉE

> Plan complet : `~/.claude/plans/steady-prancing-bear.md` (approuvé).
> Barre de recherche dans le panneau FICHIERS → cherche dans TOUS les fichiers du
> projet (Entrée, min 2 chars, scope both/source/target). Résultats au centre groupés
> par fichier (headers), sélection cross-fichiers + « Traduire N lignes » (réutilise
> `translate_segments` ids explicites — retraduit inconditionnellement, badge statut
> visible), clic ligne → navigation fichier+segment.
> HORS SCOPE : FTS, édition dans les résultats, scroll-to-segment (follow-up),
> pagination au-delà du cap 500.

### Volet A — Backend Rust
- [x] A1 `domain/types.rs` : `SegmentSearchHit` (Segment + file_name) + `SegmentSearchResult`
- [x] A2 NOUVEAU `commands/search.rs` : `SearchScope` + façade `search_segments` +
      helper testable `search_project_segments` (LIKE ESCAPE, cap 500, ORDER BY
      file_name/rowid)
- [x] A3 `commands/mod.rs` + `generate_handler!` (lib.rs)
- [x] A4 Tests (6) : scope, wildcards échappés, cap+total, ordre groupé, scoping
      projet, query courte

### Volet B — Types + Store front
- [x] B1 `lib/types.ts` : SearchScope, SegmentSearchHit, SegmentSearchResult
- [x] B2 NOUVEAU `stores/search.ts` : runSearch (garde seq) / rerun / deactivate / clear

### Volet C — UI
- [x] C1 NOUVEAU `ProjectSearchBar.tsx` (draft local, Entrée, X, Select scope ;
      reset par remount `key={activeProjectId}` — pas de set-state-in-effect)
- [x] C2 `App.tsx` : barre sous FileTreeHeader + centre `searchActive ? résultats : grille`
- [x] C3 `columns.tsx` : exporter `StatusBadge`
- [x] C4 NOUVEAU `GlobalSearchResults.tsx` (rows union header/hit, virtualizer,
      sélection locale, toolbar traduire, listeners llm) + C4b thunk
      `refreshProjectData` (project.ts)
- [x] C5 i18n en+fr `projectSearch.*`

### Volet D — Tests front
- [x] D1 `stores/search.test.ts` (5) · D2 `ProjectSearchBar.test.tsx` (3) ·
      D3 `GlobalSearchResults.test.tsx` (5)

### Volet E — Vérification & clôture
- [x] Gate complet vert : typecheck ✅ · lint 0 err (8 warn inchangés + 1 classe
      useVirtualizer assumée) ✅ · 47 Vitest ✅ · clippy 0 ✅ · 387+3 Rust ✅
- [x] Vérif live MCP (projet réel MV) : « 先生 » → 500/758 en 50 fichiers, headers
      groupés, sélection Items.json+Map002.json → « Traduire 2 lignes » → 2 segments
      retraduits même lot (DB), résultats auto-rafraîchis, clic → grille du bon
      fichier + segment surligné, X → retour grille. Originaux restaurés.
- [x] CHANGELOG.md (Added) + journal `docs/journal/2026-07-04-global-project-search.md`

### Complément validé user (2026-07-04) — chargement complet au lieu du cap 500 ✅
- [x] `search.rs` : param `offset` (`SEARCH_BATCH_SIZE`, plus un cap) +
      test contiguïté inter-lots (`test_offset_batches_are_contiguous`)
- [x] `search.ts` : boucle multi-lots dans `runSearch` (pattern loadSegments,
      garde seq existante), résultats affichés progressivement
- [x] `GlobalSearchResults.tsx` : message « X / Y affichés » → indicateur
      Loader2 discret (résultats < total) ; reset sélection sur status loading
      (plus sur [results] — les lots incrémentaux ne wipent plus)
- [x] i18n : `truncated` → `loadingProgress` (en+fr)
- [x] Tests D1/D3 ajustés (mock paginé) — gate vert : 388+3 Rust · 48 Vitest ·
      clippy 0 · lint inchangé
- [x] Vérif live MCP : « 先生 » → « 758 résultats dans 78 fichiers » (vs 500/50
      tronqué avant), indicateur disparu, « Tout sélectionner » → « Traduire
      758 lignes » (décoché sans lancer)

### Complément 2 validé user (2026-07-04) — case « tout le fichier » sur les headers ✅
- [x] Checkbox tri-état sur chaque ligne d'en-tête de fichier (colonne w-9 alignée
      avec les cases des lignes) : coche/décoche tous les hits du fichier,
      indeterminate si sélection partielle ; `hitIdsByFile` (Map) mémoïsée
- [x] i18n `projectSearch.selectFile` (en+fr, avec {{fileName}} dans le title)
- [x] Test Vitest tri-état (header → 2 ids du fichier ; 1 hit → indeterminate ;
      re-clic header → complète ; dé-clic → vide) + indices tests existants ajustés
- [x] Gate vert : 49 Vitest (+1) · 388+3 Rust · clippy 0 · lint inchangé
- [x] Vérif live MCP : header Map002.json → « Traduire 12 lignes » ; 1 hit décoché
      → header indeterminate + « Traduire 11 lignes »

### Complément 3 validé user (2026-07-04) — UX vue résultats (4 modifs) ✅
- [x] Plier/déplier par fichier : chevron à droite du header, état `collapsed`
      local (reset sur nouvelle recherche), rows filtre les hits repliés ;
      sélection indépendante de l'affichage
- [x] Header sticky : barre superposée en haut du scroll (dérivée de la 1re ligne
      visible du virtualizer), masquée quand un vrai header est en 1re position ;
      remplacement instantané (pas d'effet poussé) ; contrôles embarqués
      (checkbox tri-état + chevron) — composant FileHeader partagé
- [x] Mode sélection : ≥1 coché → clic ligne = toggle sélection (pas navigation) ;
      0 coché → clic = navigation (comportement actuel)
- [x] Checkbox shadcn (Radix) dans la vue résultats uniquement (toolbar, headers,
      lignes) — `src/components/ui/checkbox.tsx` ajouté via CLI ; tri-état via
      `checked="indeterminate"` ; SegmentGrid = follow-up
- [x] i18n : `collapseFile`/`expandFile` (en+fr) ; tests D3 ajustés
      (aria-checked="mixed", nouveaux tests collapse ×2 + mode sélection ;
      sticky = vérif live, pas jsdom)
- [x] Gate complet vert (2026-07-04) : typecheck ✅ · 52 Vitest (+3) ✅ ·
      clippy 0 ✅ · 388 Rust + 3 intégration ✅ · lint 0 err / 8 warn (inchangé)
- [x] Vérif live MCP (projet réel MV, « 先生 » → 758 résultats / 78 fichiers) :
      plier Map002.json → hits masqués, compteur (12) conservé, déplier OK ;
      scroll mi-fichier → sticky « Map013.json (16) » épinglé, masqué quand un
      vrai header revient en 1re position ; 1 coché → clic ligne = toggle
      (« Traduire 2 lignes », pas de navigation) ; 0 coché → clic → grille
      Map002.json segment 8 surligné + TM exact match

### Follow-up loggé (hors scope)
- [ ] Scroll-to-segment au chargement de SegmentGrid : après navigation depuis les
      résultats, la ligne active est surlignée mais peut être hors viewport
      (scrollToIndex n'existe que dans handleTabNext)
- [ ] Harmoniser les checkboxes de SegmentGrid (columns.tsx) sur le composant
      shadcn Checkbox utilisé par la vue résultats (Complément 3)

## ✅ Tokenizer — name box `\n<Name>` : nom traduisible, structure protégée (2026-07-04) — TERMINÉE

> Problème : le Groupe G (`\\n<[^>]+>`) tokenise le code ENTIER → le nom (ハルカ) est
> opaque pour le LLM et reste en japonais. Solution validée : tokenisation scindée en
> 2 passes — passe 1 dédiée `RE_NAMEBOX = \\n<([^>]+)>` qui émet `⟦ph_i⟧Nom⟦ph_i+1⟧`
> (ph_i = `\n<`, ph_i+1 = `>`), passe 2 = regex moteur (Groupe G retiré) qui tokenise
> le reste, y compris les codes imbriqués dans la name box (`\n<\C[6]ハルカ>`).
> Garde-fou nouveau risque (LLM inverse/perd les tokens de paire) : contrôle structurel
> post-restore — nb de matchs `RE_NAMEBOX` dans le texte restauré ≥ nb d'ouvrants `\n<`
> de la map, sinon `TokenizerError::BrokenNameBox` → retry pipeline existant.
> Impacts vérifiés : qa.rs (vérifie `\n<`+`>` au lieu du nom JP verbatim — cohérent),
> filter.rs::needs_translation (segment name-box pur devient traduisible — voulu),
> pipeline/split (signatures inchangées).

### Implémentation (src-tauri/src/llm/tokenizer.rs)
- [x] `RE_NAMEBOX` static + passe 1 dans `tokenize` (MvMz + MzOnly, pas Wolf),
      counter/map partagés avec la passe 2
- [x] Retirer Groupe G de `RE_MVMZ` et `RE_MZONLY` (mort après passe 1)
- [x] `TokenizerError::BrokenNameBox` + contrôle structurel dans `restore`
- [x] Tests 15/16/17 réécrits (comportement scindé) + nouveaux : codes imbriqués,
      tokens de paire inversés → rejet, name box multiples, MzOnly, Wolf exclu,
      name-box pur → `needs_translation == true` (filter.rs)

### Vérification
- [x] Gate complet : `pnpm typecheck && pnpm test && cargo clippy -- -D warnings
      && cargo test` — vert (typecheck ✅ · 34 Vitest ✅ · clippy 0 ✅ ·
      381 Rust + 3 intégration ✅)
- [x] CHANGELOG.md (Fixed) + journal (`docs/journal/2026-07-04-tokenizer-namebox-split.md`)

## ✅ Backlog trio : TM doublons · QA live glossaire · ESLint 10 (2026-07-04)

> Branche `fix/backlog-tm-qa-lint` · Plan : `~/.claude/plans/fancy-drifting-cocke.md`
> 3 commits : `ead6731` (tm) · `7684831` (qa) · `a98ff8b` (lint).

### FIX 1 — Index UNIQUE TM + upsert
- [x] Migration `0005_tm_unique.sql` (dédup MAX(rowid) puis CREATE UNIQUE INDEX)
- [x] `tm::insert` → `ON CONFLICT(source_hash, lang_pair) DO UPDATE` + doc comment
- [x] 4 tests (double insert → 1 ligne ; id préservé ; fuzzy sans doublon ; lang_pair scopé)
- [x] Commit `fix(tm): enforce unique (source_hash, lang_pair) — dedup migration + upsert insert`

### FIX 3 — QA live : glossaire + engine
- [x] `qa_check_segment` async + State + `project_id: Option<String>` ; helper `check_segment_live`
- [x] Engine : param > DB (`projects.engine`) > `"mv_mz"` ; glossaire via `relevant_terms` (ja-en)
- [x] QAPanel.tsx : `projectId` dans invoke + queryKey
- [x] 4 tests commande (mismatch −15 ; terme respecté ; sans project_id ; engine threadé)
- [x] Commit `fix(qa): thread glossary terms and project engine into live segment check`

### FIX 2 — ESLint 10 flat config
- [x] `pnpm add -D typescript-eslint @eslint/js globals` (aucun conflit peer-deps)
- [x] `eslint.config.js` (flat, ignores dist/src-tauri/target/src/components/ui)
- [x] Script `"lint": "eslint src"` + triage : 3 fixes mécaniques, 2 règles → warn
- [x] Commit `chore(lint): migrate to ESLint 10 flat config`

### Clôture
- [x] Gate complet : typecheck + 34 Vitest + clippy -D warnings + 375/3 cargo test
- [ ] Vérif manuelle FIX 1 : lancer l'app sur la DB dev (migration 0005), requête doublons → 0 ligne
- [x] CHANGELOG.md + journal

### Follow-ups loggés (hors scope, découverts au triage lint)
- [ ] Refactor `react-hooks/set-state-in-effect` (4 warn) : effets sync-on-open dans
      SettingsModal (×2), AppToolbar, GlossaryPanel → dériver l'état ou key-reset
- [ ] Invalidation du cache `["qa-check", ...]` quand le glossaire est modifié
      (actuellement : staleTime 300 ms + navigation segment suffisent)
- [ ] `react-refresh/only-export-components` (3 warn columns.tsx) : séparer cellules
      et builders de colonnes si on veut un HMR fin

---

> **Remédiation audit 2026-07-01 — avancement**
> Ordre : 1 → 2 → 3 → 4 → 5 → 7 → 6 → 8 → 9 (`docs/audit-remediation-plan-2026-07-01.md`).
> - Phase 1 : ✅ **terminée & mergée sur `main`** (2026-07-01).
> - Phase 2 : ✅ **terminée & mergée sur `main`** (2026-07-01).
> - Phase 3 : ✅ **terminée & mergée sur `main`** (2026-07-01).
> - Phase 4 : ✅ **terminée & mergée sur `main`** (2026-07-01).
> - Phase 5 : ✅ **terminée & mergée sur `main`** (2026-07-02).
> - Phase 7 : ✅ **terminée** (2026-07-02) — 23 tests front (Vitest) + 2 tests
>   d'intégration Rust ; `pnpm test` ajouté au gate. Branche `feat/test-coverage`.
> - Phase 6 : ✅ **terminée & mergée sur `main`** (`de0f61a`, 2026-07-02).
> - Phase 8 : ✅ **terminée & mergée sur `main`** (2026-07-02) — ADR-006.
> - Remédiation : **Phase 9 (perf)** restante — option dans ROADMAP.md, sur signal.
> - 👉 **EN COURS (hors remédiation) : Feature — Auto-updater** (voir section ci-dessous).

## ✅ Feature — Auto-updater (tauri-plugin-updater) — TERMINÉE (code)

> **2026-07-02** : code + tests + docs complets sur `feat/auto-updater`, gate vert
> (typecheck + 34 Vitest + clippy 0 + 367/3 cargo), mergé sur `main`. ADR-007.
> ⚠️ **Bloquant CI non résolu (action user)** : `gh secret list` est **vide** →
> poser `TAURI_SIGNING_PRIVATE_KEY` avant tout `v0.4.4`, sinon la release échoue.

> Objectif : au démarrage, vérifier s'il existe une nouvelle version publiée ; si oui,
> proposer (Oui/Non). **Non** → badge dans le toolbar pour rouvrir le choix ; **Oui** →
> barre de progression du téléchargement puis redémarrage sur la nouvelle version.
> Doc : https://tauri.app/plugin/updater/ · Branche : `feat/auto-updater`.
>
> **Fait feature (pas bugfix)** → pas de « test rouge ». Filet = tests Vitest de la
> machine à états du store `updater` (les appels plugin `check`/`downloadAndInstall`
> sont **mockés**), dans l'esprit Phase 7. Gate complet vert avant merge.
>
> **2 réalités actées (cf. analyse)** :
> - **deb/rpm NON updatables** : l'updater ne met à jour que l'AppImage (Linux) et
>   NSIS `.exe`/`.msi` (Windows). → l'UI d'update est **gatée** : masquée si l'install
>   n'est pas auto-updatable (Linux hors AppImage). Détection : `cfg!(windows)` OU
>   `std::env::var("APPIMAGE").is_ok()`.
> - **Ne profite qu'aux versions futures** : la 0.4.3 (déjà publiée) n'a pas l'updater ;
>   la 1re build updater-enabled (ex. 0.4.4) s'installe manuellement, l'auto démarre
>   ensuite (0.4.4→0.4.5…).

### Volet 0 — Prérequis (⚠️ actions UTILISATEUR — bloquantes pour la CI)
- [x] **Générer la paire de clés** : `tauri signer generate -w ~/.tauri/hoshi2star.key`
      (à lancer côté user via `! …` ; NE PAS committer la clé privée).
- [ ] ⚠️ **NON FAIT — Ajouter les secrets GitHub** : `TAURI_SIGNING_PRIVATE_KEY`
      (+ `_PASSWORD` si définie) via `gh secret set`. **`gh secret list` est vide
      au 2026-07-02** → le prochain `v*` échouera tant que ce n'est pas posé.
- [x] Récupérer la **pubkey** générée → collée dans `tauri.conf.json` (Volet A).
- [x] **Décision de design** : endpoint = release GitHub `latest.json`
      (`https://github.com/KATBlackCoder/Hoshi2Star/releases/latest/download/latest.json`),
      confirmé. installMode Windows = `passive` (barre seule).

### Volet A — Config + backend Rust
- [x] `Cargo.toml` : `tauri-plugin-updater = "2"` + `tauri-plugin-process = "2"`.
- [x] `package.json` : `@tauri-apps/plugin-updater` + `@tauri-apps/plugin-process`.
- [x] `lib.rs` (~l.33-35) : `.plugin(tauri_plugin_updater::Builder::new().build())` +
      `.plugin(tauri_plugin_process::init())`.
- [x] `tauri.conf.json` : ajouter clé `plugins.updater { pubkey, endpoints, windows:{
      installMode:"passive"} }` + `bundle.createUpdaterArtifacts: true`.
- [x] `capabilities/default.json` : `updater:default` + `process:allow-restart`.
- [x] Command `updater_supported() -> bool` (gate deb/rpm) : `cfg!(windows) ||
      env::var("APPIMAGE").is_ok()`. Enregistrée dans le `generate_handler!` unique.

### Volet B — CI (release.yml)
- [x] Ajouter au step `tauri-apps/tauri-action@v0` les env `TAURI_SIGNING_PRIVATE_KEY`
      + `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (depuis les secrets). `createUpdaterArtifacts`
      étant dans la conf, l'action générera `.sig` + `latest.json` uploadés sur la release.
- [ ] (Maintenance liée, hors updater : bumper les actions Node20→récent — logué backlog.)

### Volet C — Frontend
- [x] `src/stores/updater.ts` — slice Zustand, machine à états :
      `status: idle|checking|available|dismissed|downloading|ready|error`,
      `update: {version,notes}|null`, `downloaded`/`contentLength` (→ %),
      `dismissedVersion` (persisté via tauri-plugin-store, comme settings). Actions :
      `checkForUpdate()` (guard `updater_supported`, silencieux si offline/dev),
      `startDownload()` (callbacks `Started`→contentLength / `Progress`→+chunkLength /
      `Finished`→ready), `dismiss()` (persiste version), `reopen()`, `applyAndRestart()`
      (`relaunch()`).
- [x] `src/components/UpdateDialog.tsx` — `AlertDialog` : état `available` (notes +
      Oui/Non), état `downloading` (`Progress` shadcn + %), état `ready` (« Redémarrer
      pour appliquer »). Réutilise le pattern AppDialogs.
- [x] Badge toolbar `AppToolbar.tsx` — icône (ex. `Download`/`ArrowUpCircle`) visible
      **uniquement** si `status === "dismissed"` (ou update dispo non traitée) ; onClick →
      `reopen()`. Placement **à droite**, à côté des boutons About/Settings (`~l.280-287`).
- [x] `App.tsx` / `useAppHandlers.ts` : `checkForUpdate()` async après mount, **non
      bloquant**, silencieux sur échec. Rendre `<UpdateDialog/>` via AppDialogs.

### Volet D — Tests (Vitest, plugin mocké)
- [x] `src/stores/updater.test.ts` : `check` trouve une version → `available` ; `dismiss`
      → `dismissed` + `dismissedVersion` persistée ; `reopen` → `available` ; progression
      `Started/Progress/Finished` → % correct puis `ready` ; `check` sans update → `idle` ;
      `updater_supported=false` → aucune vérif (UI gatée) ; échec réseau → `error` silencieux.
- [x] (Pas de test Rust : `updater_supported` est trivial ; couvert par relecture.)

### Vérification
- [x] Gate complet : `pnpm typecheck && pnpm test && cargo clippy -- -D warnings &&
      cargo test` — vert.
- [x] `pnpm tauri dev` : le check ne spamme pas d'erreur en dev (guard/catch).
- [ ] **Validation réelle end-to-end** différée : ne peut être prouvée qu'après (a) clés+
      secrets en place, (b) une release updater-enabled publiée, (c) une release suivante
      pour déclencher l'update. À tester manuellement sur AppImage + Windows à ce moment-là.

### Docs
- [x] ADR (updater : endpoint GitHub Releases, signature obligatoire, deb/rpm non couverts).
- [x] `docs/architecture.md` (nouveau store + commande) + CHANGELOG (Added) + journal.
- [x] README (EN/FR) : mention « mises à jour automatiques » dans Features.

## ✅ Phase 8 — Centraliser le dispatch moteur (OCP) — TERMINÉE

> Plan §Phase 8. **Sites vérifiés sur le code réel (2026-07-02)**. Refactor **majeur**,
> **iso-comportement** : le filet est la suite Phase 7 (367 Rust + 2 intégration + 23 front) ;
> chaque étape doit laisser le gate 100 % vert **sans modifier un test existant** (ajout de
> tests de caractérisation AUTORISÉ, cf. étape 0). Toute divergence de comportement = STOP +
> re-plan. Branche : `refactor/engine-dispatch-phase-8`.
>
> **Décision de design (tranchée) : enum + méthodes, PAS de trait-objects.** Le titre « OCP »
> tenterait une réécriture en `trait Engine`, mais (a) l'ensemble des moteurs est *fermé* et
> petit (3→4 avec Bakin), (b) l'audit lui-même dit « enum `FileType` » + « ajouter Bakin = 1
> arm ». Un trait-object = diff plus gros et plus risqué pour zéro gain d'extensibilité réel
> ici. → On donne des **méthodes à `Engine`** (`db_str`, `data_dir`, `game_title`) pour tuer
> les 3 `match` de métadonnées, et on centralise la **classification des `file_type`** pour
> qu'`export.rs` cesse ses `starts_with("wolf_")`/`("vx_")` ad hoc. Trait = alternative
> **rejetée** (documentée).
>
> **Découpage en 2 commits (comme Phase 6)** — gate vert entre les deux :
> - **Commit A — décomposition pure** de la god-fn `open_project`, **sans nouvelle
>   abstraction** : extraire les helpers d'insertion + un `extract_project` par moteur
>   renvoyant *exactement* les formes actuelles.
> - **Commit B — dispatch centralisé** : introduire les méthodes d'`Engine` + la
>   classification `file_type`, router les 4 commandes.

### Sites de dispatch relevés (source de vérité)
- `project.rs::open_project` (33-284, god-fn) : `match engine` ×4 — `engine_str` (80-84),
  `data_dir` (88-94), `game_title` (97-101), extraction+INSERT (128-249, 3 bras au boilerplate
  `source_files`+`segments` dupliqué).
- `project.rs::debug_dump_segments` (~575-680) : 3-bras parallèle qui **re-détecte + ré-extrait**
  (duplique l'extraction d'open_project) ; `kind` string spécifique moteur.
- `export.rs::export_project` (229, 258, 272) : branche `has_wolf` → `collect_wolf_zip_entries`
  sinon boucle générique + sous-dispatch `starts_with("vx_")`.
- `export.rs::debug_inject_file` (498-541) : dispatch 3 voies `wolf_`/`vx_`/json.
- `export.rs` helpers font (37-51) : `engine=="wolf"` → laissés (config, pas dispatch fichier).

### Étape 0 — Filet de caractérisation (AVANT tout refactor)
- [x] Test snapshot de `debug_dump_segments` sur la fixture MV réelle (JSON figé) →
      convertit ce chemin d'« inspection seule » en « prouvé par le gate ». Ethos Phase 7.
- [x] (VX Ace `open_project` reste non couvert par e2e — moteur désactivé, pas de fixture ;
      cf. Vérification. On NE crée pas de fixture VX ici.)

### Commit A — Décomposer `open_project` (aucune abstraction nouvelle)
- [x] Extraire `insert_source_file(&mut tx, …)` + `insert_segment(&mut tx, …)` pour tuer le
      boilerplate INSERT répété 3×. **Contrainte iso critique** : les helpers prennent
      `&mut Transaction` (PAS `&pool`) — ne PAS sortir les inserts de la transaction unique
      ni changer l'atomicité (le happy-path e2e ne détecterait pas un rollback cassé).
- [x] Extraire `extract_project(engine, game_dir, data_dir) -> Vec<(file_name, file_path,
      file_type, Vec<CommonSeg>)>` — forme commune consommée par `open_project` ET
      `debug_dump_segments`. **Contraintes iso** :
      - Wolf : `file_path` est *construit* (`Data/{MapData|BasicData}/name`) — cette logique
        migre dans le bras Wolf du normalizer, ne pas la perdre.
      - Champ source : `.source` (MV/VX) vs `.source_text` (Wolf) → mapper les deux.
      - `debug_dump` : le `kind` est spécifique moteur (Wolf `"map_message"`… ; MvMz
        `format!("{:?}")`) — l'extracteur unifié doit **reproduire chacun**, ne pas collapser.
      - VX : garder l'appel `vx_extractor::extract_from_bytes` intact, juste re-câbler sa
        sortie (chemin non couvert e2e → relecture).
- [x] Gate complet vert, aucun test existant modifié (test étape 0 inclus).

### Commit B — Dispatch centralisé (enum + méthodes)
- [x] `Engine::db_str(&self) -> &'static str` → remplace le `match` de `engine_str` (80-84) et
      la construction manuelle dans manifest/insert.
- [x] `Engine::data_dir(&self, game_dir) -> Result<PathBuf,String>` → remplace (88-94).
- [x] `Engine::game_title(&self, game_dir, data_dir) -> Option<String>` → remplace (97-101).
- [x] ~~`Engine::from_db_str(&str) -> Option<Engine>`~~ **RETIRÉ avant merge** : le
      consommateur export.rs prévu ne s'est pas matérialisé (font scopé hors périmètre) →
      code mort masqué au `clippy dead_code` par `pub`. Retiré par discipline de portée
      (relevé advisor).
- [x] Classification `file_type` centralisée (ex. `FileClass::{Wolf,VxAce,Json}` +
      `fn classify(file_type: &str) -> FileClass`) → `export.rs` (229/272/498) et
      `has_wolf`/font-prefix consomment ça au lieu de `starts_with`.
- [x] Router `open_project`, `debug_dump_segments`, `export_project`, `debug_inject_file` via
      ces méthodes/classification.
- [x] Gate complet vert, aucun test existant modifié.

### Vérification (⚠ trous de couverture explicites — advisor)
- [x] `pnpm typecheck && pnpm test && cargo clippy -- -D warnings && cargo test` — vert,
      aucun test existant modifié.
- [x] **Couvert par e2e** : `open_project`+`export_project` pour **MV et Wolf** (fixtures
      réelles). Le round-trip Wolf CE verrouille toujours Phase 1.
- [x] **NON couvert par e2e → prouvé autrement** :
      - `debug_dump_segments` → snapshot étape 0 (gate-proven).
      - `debug_inject_file` → relecture (pas de test e2e) ; vérifier les 3 voies inchangées.
      - `open_project` **bras VX Ace** → relecture seule (moteur désactivé, sans fixture) ;
        appel extracteur intact.
- [x] Diff `main` vs branche : confirmer que Bakin = « 1 module + 1 arm/impl » devient vrai.
- [x] **Hors périmètre** (ne PAS toucher) : `tokenizer.rs:95/135`, `qa.rs:225`
      (`engine=="wolf"` = config par moteur, pas dispatch de fichier ; hors liste de fichiers
      de la phase). Backlog inchangé (doublons TM, ESLint 10, QA live sans glossaire, 8 lints
      clippy --all-targets).

### Docs (fin de phase)
- [x] `docs/architecture.md` : documenter les méthodes d'`Engine` + la classification comme
      point de dispatch unique.
- [x] ADR si l'abstraction est structurante (enum-méthodes vs trait — décision + rejet trait).
- [x] CHANGELOG.md (Changed) + docs/journal/ + tasks/todo.md cochés.

## ✅ Phase 6 — DRY backend + UI — TERMINÉE

> Plan §Phase 6. **Sites vérifiés sur le code réel (2026-07-02)** — voir n° de
> ligne ci-dessous. Pas un bugfix → pas de « test rouge » ; le filet est la suite
> Phase 7 (367 Rust + 2 intégration + 23 front) : **chaque refacto doit laisser le
> gate 100 % vert sans changer un seul test** (refacto = iso-comportement). Toute
> divergence de comportement observée = ce n'était pas une simple duplication →
> STOP + re-plan. Branche : `refactor/dry-phase-6`.
>
> **Ordre** : backend d'abord (1→5, un commit), puis UI (6→9, un commit), merge
> unique. Gate complet entre les deux blocs.

### Volet backend

- [x] **1. Stats recompute (dupliqué 3×)** → `core/manifest.rs::refresh_stats`.
      Le bloc `SELECT (…4 COUNT…) FROM … WHERE …` + `manifest::update_stats(…)`
      est copié-collé à `project.rs:421-450` (clé `s.id = ?`),
      `translate.rs:148-174` (clé `s.id = ?`) et `translate.rs:368-394` (clé
      `project_id`). Extraire `pub async fn refresh_stats(pool, project_id)` (best-
      effort, ne renvoie pas d'erreur) ; `update_segment`/`translate.rs:148`
      résolvent `project_id` depuis le segment d'abord (une requête triviale, ou
      variante `refresh_stats_for_segment`). **Attention** : garder le caractère
      *best-effort* (les 3 sites ignorent l'erreur) — ne pas transformer en
      `?`/propagation.
- [x] **2. Filtre glossaire pertinent (dupliqué)** → `core/glossary.rs`.
      `translate.rs:105-128` (charge `list_for_project`, filtre
      `pairs.contains(t.source_text)`, fallback par longueur si vide) est répété
      pour la passe projet. Extraire `pub async fn relevant_terms(pool,
      project_id, lang_pair, sources: &[…]) -> Vec<(String,String)>` avec la même
      logique de fallback ; les 2 passes l'appellent.
- [x] **3. Test « fichier Map ? » (dupliqué 4×)** → helper partagé.
      `project.rs:814, 886, 916` + `vx_ace/extractor.rs:435` font tous
      `file_name.starts_with("Map")` + `trim_start_matches("Map")`. Extraire
      (`engines/mod.rs` ou `utils`) `fn map_id_from_name(file_name) ->
      Option<&str>` (ou `is_map_file` + extraction du numéro) ; les 4 sites
      l'utilisent. **Vérifier** : les 3 sites de project.rs partagent-ils
      exactement la même sémantique (extension `.json` implicite) — sinon garder
      le helper minimal (booléen + id) sans forcer une unification abusive.
- [x] **4. Table `QaError` pénalité + label (match répété)** →
      `QaError::kind()`/table unique. `qa.rs:262-264` (pénalités 10/15/15),
      `qa.rs:283-330` (`label_en`/`label_fr`), et `report.rs` (labels) répètent le
      `match` par variante. Introduire une seule source (ex. `impl QaError { fn
      penalty(&self)->i32; fn label(&self, lang)->String }` déjà partiellement là)
      et faire consommer `report.rs` par ces méthodes plutôt qu'un `match`
      parallèle. **Risque moyen** : le score QA est testé (`qa.rs` tests) — le gate
      doit rester vert à l'identique (mêmes pénalités, mêmes libellés fr/en).
- [x] **5. glossaire — `SELECT` 9-col + N+1 dédup** → `core/glossary.rs`.
      Le `SELECT id, source_text, target_text, lang_pair, domain, project_id, …`
      est répété à `:116, :127, :307` → une `const GLOSSARY_COLUMNS` (ou fonction
      de mapping `FromRow`). Corriger le **N+1** de dédup (`:230-253` : un `SELECT
      COUNT(*)` par terme dans la boucle `for term in …take(50)`) par un pré-fetch
      unique des `source_text` existants (un seul `SELECT source_text WHERE
      project_id = ?` → `HashSet`) puis test en mémoire. **Iso-comportement** :
      mêmes termes insérés/ignorés qu'avant.

### Volet UI

- [x] **6. Helper « ouvrir un jeu + mapper l'erreur moteur » (dupliqué 3×)**.
      `AppToolbar.tsx:60-66` + `ProjectList.tsx:60-66, 101-107` refont le même
      `catch` → `msg.includes("could not identify game engine") ? clé A : clé B`.
      Extraire un util (`lib/openProject.ts` ou méthode de `stores/project.ts`)
      qui invoque `open_project`, mappe l'erreur en clé i18n, et laisse le
      composant afficher le toast. Ne pas déplacer l'UI (toast) dans le store.
- [x] **7. Hook `useExportToFile(...)`** → factorise `QAPanel.tsx:127-140` et
      `TMPanel.tsx:75-87` (même séquence `save()` dialog → `invoke(cmd,…)` →
      `toast.success/error`). Hook générique `(cmd, args, {successKey, errorKey})`.
- [x] **8. Source unique statut→couleur** (scopé, validé advisor) — extrait
      `lib/statusSummary.ts` (`STATUS_SUMMARY` : convention chip ✓/◎/⚠/○ partagée
      FileTree + ProjectList, classes verbatim). **PAS** fusionné avec
      `STATUS_STYLES` (badge grille cyan/or) : concepts/teintes distincts →
      fusion = changement de comportement. — **scoper d'abord** : ce sont
      potentiellement 3 échelles *différentes* (statut de segment `STATUS_STYLES`
      / `SegmentStatsBar` ; icône par *type de fichier* `FileTree fileIcon` ;
      qualité de *match TM* `MatchBadge`). N'unifier que ce qui est réellement le
      même concept (statut de segment) dans un `lib/statusStyles.ts` ; **ne pas**
      fusionner de force des palettes de concepts distincts (anti-DRY abusif).
- [x] **9. Listener `h2s://glossary/extraction-done`** (scopé, validé advisor) —
      extrait uniquement le type de payload `GlossaryExtractionDonePayload`
      (types.ts), utilisé par les 3 listeners. **PAS** fusionné en un listener
      unique : les 3 mettent à jour des états/toasts distincts → fusion = refonte
      d'architecture d'état, hors iso-comportement. — original ci-dessous :
      `useAppHandlers.ts:44`, `SegmentGrid.tsx:240`, `GlossaryPanel.tsx:248`.
      Vérifier s'ils font la *même* chose (recharger le glossaire / rafraîchir la
      grille) ; si oui, centraliser en **un** listener (probablement dans
      `useAppHandlers` ou un hook dédié) qui met à jour le store, les autres
      consommant le store. **Attention** : ne pas casser le rafraîchissement de la
      grille après extraction (comportement observable Phase 3/5).

### Vérification
- [x] Backend (1-5) : gate complet vert **sans modifier aucun test** —
      `pnpm typecheck && pnpm test && cargo clippy -- -D warnings && cargo test`.
      → 367 Rust + 2 intégration + 23 front, clippy exit 0, typecheck clean.
- [x] UI (6-9) : idem ; les tests front existants (`ProjectList`, `SegmentGrid`,
      `FileTree`, `useAppHandlers`) restés verts inchangés → iso-comportement prouvé.
      Réserve : `useExportToFile` (item 7) prouvé iso **par inspection** (QAPanel/
      TMPanel sans test) — tests panneaux relèvent de Phase 7 (hors périmètre).
- [x] `docs/architecture.md` : `manifest::refresh_stats` noté point unique de
      recalcul de stats.
- [x] CHANGELOG.md (Changed) + docs/journal/2026-07-02-dry-phase-6.md + todo cochés.
- [ ] **Hors scope** (log backlog, ne pas traiter ici) : doublons TM (index non-
      UNIQUE), `pnpm lint` cassé (ESLint 10), QA live sans glossaire, 8 lints
      `clippy --all-targets` dans le code de test.

## ✅ Phase 7 — Couverture de tests front + intégration — TERMINÉE

> Plan §Phase 7. **Vérifié sur le code réel (2026-07-02)** : `package.json` n'a
> AUCUN script `test` (CLAUDE.md documente pourtant `pnpm test` — mensonge à
> corriger par l'implémentation) ; pas de `vitest.config.ts` ; `src-tauri/tests/`
> existe mais est VIDE ; `Cargo.toml` sans feature `test` de tauri ; tous les
> modules lib.rs sont `pub` (tests d'intégration possibles sans churn).
> Branche : `feat/test-coverage`. Pas de « test rouge » ici (pas un bugfix) —
> le critère est : chaque fix des Phases 3/5 verrouillé par un test qui échouerait
> si on le révertait.

### Volet A — Infra Vitest
- [ ] `pnpm add -D vitest jsdom @testing-library/react @testing-library/jest-dom
      @testing-library/user-event`
- [ ] `vitest.config.ts` (environnement jsdom, setupFiles) — séparé de
      vite.config.ts (qui porte les réglages Tauri)
- [ ] `src/test/setup.ts` : jest-dom + init i18n (locale en) + `mockIPC`
      (`@tauri-apps/api/mocks`) + `vi.mock` de `plugin-store`/`plugin-dialog`
- [ ] `package.json` : scripts `test` (= `vitest run`) et `test:watch`

### Volet B — Tests stores (Zustand)
- [ ] `settings.ts` : défauts = `lib/constants` (gemma4:e4b) ; `saveSettings`
      persiste (mock plugin-store) ET pousse `providerConfig` dans le store llm
- [ ] `llm.ts` : `setProviderConfig` (merge partiel), `reset`, défauts = constants
- [ ] `project.ts` : `openProject` (invoke mocké) → projet ajouté + actif +
      stats fetchées ; erreur → propagée au caller
- [ ] `editor.ts` : `setActiveSegment` / `setGlossaryTerms` + sélecteurs

### Volet C — Tests composants/hooks (verrouillent les fixes Phases 3/5)
- [ ] `ProjectList` : `get_project_stats` rejette pour p1, résout pour p2 →
      la barre de p2 s'affiche quand même (allSettled, Phase 3)
- [ ] `FileTree` : fichier `⚠ M > 0` → compteurs affichés, PAS de bouton inject ;
      fichier 100 % translated → `✓ N` + bouton (Option 2, Phase 5)
- [ ] `SegmentGrid` (mock `@tanstack/react-virtual` → tous les items rendus) :
      · chargement multi-pages : mock `get_segments` paginé → N appels jusqu'à
        `total`, footer = total réel (Phase 3)
      · sélection : cocher 2 lignes → « Traduire 2 lignes » ; taper une recherche
        → bouton disparu (reset, Phase 3)
      · `update_segment` rejette → toast d'erreur `saveError` (Phase 3)
- [ ] `useAppHandlers` (renderHook) : gate export — `untranslatedCount > 0` →
      dialog `blocked`, sinon `confirm`

### Volet D — Intégration Rust `src-tauri/tests/`
- [x] `Cargo.toml` `[dev-dependencies]` : `tauri = { version = "2",
      features = ["test"] }` + `zip` (les tests d'intégration n'héritent pas
      des `[dependencies]`)
- [x] `tests/e2e_project_flow.rs` : `mock_builder().manage(AppState).build(
      mock_context(noop_assets()))` ; **appel direct** des `pub async fn`
      (`open_project`/`update_segment`/`export_project`) avec un `State` via
      `Manager::state()` — teste la couche logique, pas la sérialisation IPC ;
      `mock_context(noop_assets())` évite la dépendance à `dist/` (gitignoré)
- [x] Scénario MV : `open_project` sur la fixture réelle
      (`test/性処理係のある学校`, copie de `www/data` seule) → `update_segment`
      d'1 segment → `export_project` → le ZIP contient la traduction
- [x] Scénario Wolf CE (**verrouille Phase 1**) : `open_project` sur Honoka
      (copie `Data/BasicData`+`MapData` + stub `Game.ini`) → traduire 1 segment
      `wolf_common_events` → `export_project` → `Data/BasicData/CommonEvent.dat`
      du ZIP contient la traduction (marqueur ASCII, identique en UTF-8 et
      Shift-JIS)
- [x] Portabilité (leçon Phase 1) : `if !fixture.exists() { return; }` — skip
      propre sur un checkout sans fixtures ; isolation via `tempfile::tempdir`
      (le `.hoshi2star.json` et le `hoshi2star.zip` sont écrits DANS le tempdir →
      cleanup gratuit au `Drop`, aucune pollution des fixtures)

### Vérification
- [x] Gate étendu : `pnpm typecheck && pnpm test && cargo clippy -- -D warnings
      && cargo test` — 23 tests front + 367 unitaires Rust + 2 intégration ✅
- [x] CLAUDE.md : la ligne `pnpm test # Vitest` devient vraie (script ajouté) ;
      gate `pnpm test` ajouté à la section vérification de CLAUDE.md
- [x] docs/architecture.md : nouvelle section « Tests » (pyramide : unitaires
      inline Rust · intégration tests/ · front Vitest)
- [x] CHANGELOG.md (Added) + docs/journal/ + tasks/todo.md cochés
- [ ] Backlog (hors scope) : 8 lints `clippy --all-targets` préexistants dans
      le code de test `#[cfg(test)]` (`non_snake_case`, `if_same_then_else`) —
      non couverts par le gate mandaté (sans `--all-targets`)

## ✅ Phase 5 — Cohérence #8 (Option 2) + alignements doc/valeurs — TERMINÉE

> Plan §Phase 5 + complément §6. Décision produit #8 **déjà tranchée : Option 2**.
> **Vérifié sur le code réel (2026-07-01)** : `get_source_files` compte
> `target_text != ''` (project.rs:295) ; `get_project_stats` ignore `reviewed`
> (:461-489) ; FileTree `isComplete` gate le bouton inject (:177-178, aucun
> compteur affiché aujourd'hui) ; `SegmentStatsBar` ne rend pas `reviewed`
> (ProjectList.tsx:238-272) ; modèle par défaut divergent 3× (provider.rs:83
> `q4_K_M` · settings.ts:23 `q8_0` · llm.ts:50 `qwen3:4b`) ; `H2sError` 0
> occurrence (CONTEXT.md:195, CLAUDE.md:175) ; « skeleton » CLAUDE.md:69.
> ⚠ **Types IPC modifiés** → docs/architecture.md À METTRE À JOUR.
> Branche : `fix/status-consistency`.

### Étape A — Backend : compteurs stricts + reviewed
- [x] Helpers `fetch_source_files` / `fetch_project_stats` (`&SqlitePool`,
      commands = façades) — testables sans `tauri::State`
- [x] `translated_count` strict (`status='translated'`) + `needs_review_count`
      par fichier ; `reviewed_count` projet (somme des 4 == total)
- [x] `domain/types.rs` : 2 nouveaux champs (`#[sqlx(default)]` couvre les
      requêtes à littéraux `0 as …`, ex. export.rs:447)
- [x] Test rouge prouvé : `translated_count` retournait **4** au lieu de 1
      (4 segments, 1 par statut, tous target non vide) →
      `test_counter_semantics_one_segment_per_status` vert, fige les 4 compteurs

### Étape B — Frontend : miroir types + FileTree + barre
- [x] `lib/types.ts` : `needsReviewCount` / `reviewedCount` (doc-comments)
- [x] `FileTree.tsx` : compteurs `✓ N · ⚠ M` (verts/ambre) ; inject seulement si
      100 % strictement `translated`
- [x] `SegmentStatsBar` : segment `reviewed` bleu (`◎ N`) — somme à 100 %
- [x] Consommateurs de `translatedCount` vérifiés (grep) : FileTree (voulu),
      AppToolbar % (déjà strict via ProjectStats), project.ts toast (idem)

### Étape C — Alignements annexes
- [x] Modèle par défaut unifié sur **`gemma4:e4b`** (choix utilisateur, tag
      vérifié sur son Ollama local — remplace q4_K_M/q8_0/qwen3:4b) :
      source TS unique `lib/constants.ts` (settings.ts importait déjà llm.ts →
      un import inverse aurait créé un cycle) + miroir Rust `DEFAULT_OLLAMA_MODEL`,
      commentaires croisés. Section RunPod de CONTEXT.md non touchée (exemple
      de workflow cloud, pas le défaut de l'app).
- [x] CONTEXT.md + CLAUDE.md : convention `Result<T, String>` + thiserror par
      module actée (pas de `H2sError` global) ; « skeleton » → état réel

### Vérification
- [x] Gate : `pnpm typecheck` ✅ · `cargo clippy -- -D warnings` ✅ ·
      `cargo test` = **367 pass / 0 fail / 4 ignored** (+1)
- [x] **docs/architecture.md mis à jour** : section domain/types.rs (Option 2,
      helpers, invariant somme, UI ✓/⚠) + miroir constants.ts
- [x] CHANGELOG.md (Fixed + Changed) + docs/journal/ + tasks/todo.md cochés
- [x] Vérification visuelle en live (2 statuts basculés temporairement puis
      restaurés) : ProjectList `✓ 15496 · ◎ 1 · ⚠ 1 · ○ 0 — 15498` (somme
      exacte) ; FileTree `Map118 ✓ 44` + bouton inject vs `Map119 ✓ 559 · ⚠ 1`
      SANS bouton inject

## ✅ Phase 4 — Correctness du moteur QA (P2, faux résultats) — TERMINÉE

> Plan de `docs/audit-remediation-plan-2026-07-01.md` §Phase 4 + complément §1.2/§1.3.
> **Vérifié sur le code réel (2026-07-01)** : les 3 défauts confirmés —
> `qa.rs:134` (`'\u{FF00}'..='\u{FFEF}'` entier compté largeur 2),
> `report.rs:231-232` (`total_checked = details.len()`, le commentaire l'avoue),
> `report.rs:71` (`qa::check(..., &[], ...)`, doc de module :4 « Glossary terms are
> not applied »). `export_qa_report` vit dans `commands/export.rs:366` (pas qa.rs).
> Branche : `fix/qa-correctness`.

### Étape 1 — `qa.rs` : katakana demi-largeur comptés pleine largeur
- [x] Test rouge prouvé : `measure_line_units("ｱｲｳ")` retournait 6.0 (attendu 3.0)
- [x] Fix : `'\u{FF00}'..='\u{FFEF}'` → sous-plages EAW **F** réelles
      (`FF00–FF60` + `FFE0–FFE6`) ; gardes `｡･` == 2.0 et `Ａ￥` == 4.0

### Étape 2 — `report.rs` : dénominateur « X / Y vérifiés » toujours X == Y
- [x] `collect_qa_details` → `(total_checked, details)` (total = lignes avant
      filtrage `score < 100`)
- [x] `generate_qa_html(…, total_checked, lang)` — plus de `details.len()`
- [x] `export_qa_report` propage le tuple
- [x] Test : « 1 segments with errors / 10 checked » avec 1 détail + total 10

### Étape 3 — `report.rs:71` : check glossaire mort — Option A (câblé)
- [x] `collect_qa_details(pool, project_id, terms)` — termes injectés
- [x] `export_qa_report` charge `glossary::list_for_project(…, "ja-en")` →
      map `(source_text, target_text)`
- [x] Doc de module `report.rs:1-6` mise à jour
- [x] Test rouge intégration prouvé (pool SQLite via `db::pool::init` + tempfile,
      pattern déjà présent dans pool.rs — pas de nouvelle infra nécessaire) :
      2 segments traduits, s1 viole ハルカ→Haruka → AVANT fix : `got: []` ;
      APRÈS : `GlossaryMismatch` sur s1 + `total_checked == 2` + `details.len() == 1`

### Hors scope (loggé → Backlog)
- `qa_check_segment` (`commands/qa.rs:37`) et `update_segment`
  (`commands/project.rs:388`) passent toujours `&[]` → le QA live ne détecte pas
  les GlossaryMismatch (cohérent : le panneau live n'affiche pas de stat glossaire).

### Vérification
- [x] Tests rouges prouvés avant fix (kana 6.0≠3.0 · glossaire `got: []`)
- [x] Gate : `pnpm typecheck` ✅ · `cargo clippy -- -D warnings` ✅ ·
      `cargo test` = **366 pass / 0 fail / 4 ignored** (+3)
- [x] docs/architecture.md : non touché (signatures internes core/, aucun type
      IPC ni commande modifiés)
- [x] CHANGELOG.md (Fixed) + docs/journal/ + tasks/todo.md cochés

**Phase 4 : livrée — largeur kana correcte, dénominateur réel, GlossaryMismatch
vivant dans le rapport (premier test d'intégration DB du module report).**

## ✅ Phase 3 — Robustesse des promesses UI (P1, silencieux) — TERMINÉE

> Plan de `docs/audit-remediation-plan-2026-07-01.md` §Phase 3 + complément §1.4/§1.5.
> **Vérifié sur le code réel (2026-07-01)** : les 4 défauts sont confirmés aux lignes
> de l'audit. Fait nouveau : `get_segments` retourne DÉJÀ `total` (vrai `COUNT`,
> `project.rs:332`) et `PaginatedSegments.total` existe côté TS (`types.ts:72`) —
> l'UI l'ignore. Branche : `fix/ui-promise-robustness`.
> **Contrainte** : aucun test front n'existe (Vitest = Phase 7) → vérification
> manuelle via `pnpm tauri dev` + gate typecheck/clippy/tests (le plan l'acte).

### Étape 1 — `ProjectList.tsx:44-51` : stats tout-ou-rien
- [x] `Promise.allSettled` : un `get_project_stats` en échec ne rejette plus le lot

### Étape 2 — `SegmentGrid.tsx:230-244` : `handleSave` rejet non géré
- [x] try/catch autour de `invoke("update_segment")` + `toast.error`
- [x] i18n : clé `segmentGrid.saveError` dans `en.json` + `fr.json`

### Étape 3 — `SegmentGrid.tsx` : sélection → mauvais segments après filtrage
- [x] `getRowId: (row) => row.id` → `rowSelection` keyée par id de segment ;
      `selectedIds` sans mapping par index — désigner un autre segment devient impossible
- [x] Reset de `rowSelection` sur changement de `qaFilter`/`searchQuery`

### Étape 4 — `SegmentGrid.tsx:66-77` : plafond 5000 lignes silencieux
> Décision validée : **chargement par pages successives** (pageSize 2000).
- [x] `loadSegments` : boucle jusqu'à `total` + garde d'annulation `loadSeqRef`
      (un load périmé n'écrase ni `segments` ni `isLoading` du fichier suivant)
- [x] Footer/`totalCount` : corrects une fois le fichier complet (`isLoading` couvre
      le chargement)
- [x] Doc-comment `get_segments` aligné (pages successives de 2000)

### Étape 5 — `QAPanel.tsx` / `TMPanel.tsx` : dialogues `save()` non gardés
- [x] `await save(...)` dans try/catch → toast `exportError` existante (les 2 panneaux)

### Vérification
- [x] Gate : `pnpm typecheck` ✅ · `cargo clippy -- -D warnings` ✅ · `cargo test`
      = 363 pass (Rust intact hors doc-comment)
- [x] **Vérification manuelle via MCP Tauri** (`pnpm tauri:linux`, projet réel MV) :
      · ProjectList : stats des 2 cartes affichées (✓ 15498 / ✓ 22803) — allSettled OK
      · Map119.json (561 segments) chargé ENTIER, footer « 561 segments », filtré « 6 / 561 »
      · Boucle multi-pages prouvée sur le protocole réel : 6 pages × 100 → 561 ids uniques
      · Sélection : 2 lignes cochées → « Traduire 2 lignes » ; recherche modifiée →
        bouton disparu + 0 case cochée (reset OK)
      · handleSave : édition « Sandwich » → « Sandwich. » persistée (updatedAt bump),
        puis restaurée à l'identique (TM nettoyée, cf. découverte ci-dessous)
- [x] docs/architecture.md non touché (aucun changement d'architecture)
- [x] CHANGELOG.md (Fixed) + docs/journal/ + tasks/todo.md cochés

**Phase 3 : livrée — 5 fixes UI, vérifiés en live sur l'app dev pilotée via MCP.**

### Découvertes hors scope loggées (→ Backlog)
- 🐛 **TM : doublons à chaque re-sauvegarde** — `tm.rs::insert` utilise
  `INSERT OR REPLACE` mais le PK est un UUID neuf et `idx_tm_hash_lang` n'est PAS
  UNIQUE → le REPLACE ne remplace jamais, une ligne s'ajoute à chaque save du même
  segment (observé en live : 2 entrées pour le même `source_hash`). Fix : migration
  index UNIQUE (source_hash, lang_pair) + dédup des données existantes + upsert.
- 🐛 **`pnpm lint` cassé** (pré-existant, vérifié sur arbre propre) : ESLint 10
  exige `eslint.config.js` (flat config), le repo a encore `.eslintrc.*`.
- Phase 7 : tests front à écrire pour les 4 fixes (ProjectList allSettled,
  handleSave erreur, sélection/filtre, chargement complet multi-pages)

## ✅ Phase 2 — Éliminer les paniques des parsers binaires Wolf (P1, crash) — TERMINÉE

> Plan de `docs/audit-remediation-plan-2026-07-01.md` §Phase 2 + complément §2.
> **Vérifié sur le code réel (2026-07-01)** : tous les sites sont encore aux lignes de
> l'audit (le code n'a pas bougé). Tous les champs `DxFileEntry` sont `u64` attaquant
> (`legacy_xor.rs:62-66`) → les casts `as usize` + additions brutes peuvent réellement
> wrapper même en 64-bit. Branche : `fix/wolf-parser-panics`.
> **NE PAS toucher** : les `catch_unwind` d'`extractor.rs` (garde-fou voulu).
> Convention erreur : réutiliser `DecryptorError::HeaderTooShort` (déjà utilisé pour
> toutes les bornes voisines :555/582/1185/1196…) — pas de nouveau variant.

### Étape A — Racine : allocation Huffman non bornée (`legacy_xor.rs:731`)
- [x] Test rouge : `huffman_decode(&[0xFF;16])` (orig_bits=64, orig_size≈u64::MAX) →
      panique « capacity overflow » prouvée
- [x] Fix : const `MAX_DECODE_OUTPUT = 1 GiB` (partagée Huffman/LZ) → `return None`
      (les appelants mappent déjà `None` → `Err`)
- [x] Même classe : `lz_decode` — `dest_size` plafonné (rouge prouvé : retournait
      `Some(vec 4 GiB)`)

### Étape B — Slice TOC non bornée (`legacy_xor.rs:591`)
- [x] Test rouge : `make_v5_archive` + helper `patch_v5_toc` (XOR symétrique) avec
      `name_offset=0xFFFF` → panique OOB prouvée
- [x] Fix : `usize::try_from(name_offset)` + borne `ns ≤ toc_data.len()` → `Err(HeaderTooShort)`

### Étape C — Slices Huffman v8 (`legacy_xor.rs:1214/1216` + `:1267/1269`)
- [x] Tests rouges : appels directs `extract_v8_huffman_only`/`assemble_v8_lz_stream`
      avec blob `[0u8;16]` (décode vers tampon VIDE) + `unpacked/press_sz > 2*huff_kb`
      → panique « range end index 1024 out of range for slice of length 0 » prouvée ×2
- [x] Fix : `decoded.len() < huff_kb * 2` → `Err(HeaderTooShort)` dans les 2 fonctions

### Étape D — Tier arithmétique : additions d'offsets en `checked_add`
- [x] `:541` (`saturating_add`), `:554` (check u64 `index_offset+index_size` avant cast),
      `:580` (checked u64 + `try_from`), `:1387` (idem v8)
- [x] Sites frères mêmes fonctions : `:1185`, `:1204-1205`, `:1238`, `:1257-1258`,
      `:1396`, `:1419` + casts `u64→usize` non tronquants (`unp`, `pz`, `hz`) +
      `key_offset + huff_sz` (u64) en `checked_add`
- [x] **Ajouts vérifiés hors liste audit (même classe, même chemin de dispatch v8)** :
      `read_original_name` (`:1016/:1020` saturating), `build_per_file_key_str`
      (`:1049` saturating), `find_parent_dir` (`:992` `checked_mul`+`checked_add`,
      skip du dir forgé)
- [x] Tests rouges : v6 `data_offset=u64::MAX` via `patch_v6_toc` (panique add overflow
      prouvée) + `extract_v8_huffman_only(file_start≈usize::MAX)` (panique add prouvée).
      `:554` non testable en rouge (champs v5/v6 u32 → pas de wrap 64-bit) → défensif.

### Étape E — `v3_format/map.rs:355/369` : multiplication tiles non vérifiée
- [x] Test rouge : dump d'une map valide + patch `width=0x4000_0000, height=4` →
      « attempt to multiply with overflow » prouvé (map.rs:369)
- [x] Fix : `tile_data_len(width,height,layer_cnt)` en `checked_mul` u64 → nouveau
      variant `V3FormatError::TileSizeOverflow` ; branche utf8 : `read_bytes` (borné,
      sans alloc) AVANT `Vec::with_capacity(tile_len)`

### Étape F — `dat_parser.rs` : allocations pilotées par l'entrée
- [x] `read_bytes` : refuse `n > bytes restants` AVANT `vec![0u8; n]` (couvre aussi
      `n*4`/`cnt*4`, passés en `saturating_mul`)
- [x] Helper `bounded_cap(cursor, count)` (`count.min(remaining/4)`) appliqué aux 5
      `with_capacity` attaquants : `parse_project` ×3 + `parse_dat_types` `fields_size`
      + `data_count`
- [x] Tests rouges : `read_bytes(n=usize::MAX)` → « capacity overflow » prouvé ;
      `type_count=u32::MAX` → **SIGABRT alloc 309 Go** prouvé (tuait tout le process !) ;
      `fields_size=u32::MAX` → **SIGABRT alloc 137 Go** prouvé

### Vérification (gate obligatoire)
- [x] 11 tests rouges prouvés AVANT fix (9 paniques + 2 SIGABRT), 11/11 verts après
- [x] Non-régression fixtures réelles : `test_real_honoka_*` (v2 + archive v8 DXA) +
      `test_real_inko_*` (v3.5) tous verts
- [x] Gate : `pnpm typecheck` ✅ · `cargo clippy -- -D warnings` ✅ (seul warning :
      toolchain `pclmul` pré-existant, hors code) · `cargo test` = **363 pass / 0 fail / 4 ignored**
- [x] CHANGELOG.md (Fixed)
- [x] docs/architecture.md : PAS touché — aucun changement d'architecture (fns internes
      durcies ; seul ajout : variant interne `V3FormatError::TileSizeOverflow`, pas un type IPC)
- [x] docs/journal/ : entrée de session
- [x] tasks/todo.md : coché

**Phase 2 : livrée — 11 sites de panique/abort éliminés (legacy_xor.rs, v3_format/map.rs,
dat_parser.rs), `catch_unwind` d'extractor.rs intacts, prouvé rouge→vert site par site.**

## ✅ Phase 1 — Réinjecter les Common Events Wolf à l'export (P0, perte de données) — TERMINÉE

> Plan de `docs/audit-remediation-plan-2026-07-01.md` §Phase 1. Vérifié sur le code réel
> (2026-07-01). Le bug est confirmé : `inject_all_to_memory`/`inject_all` (injector.rs:483/521)
> ne matchent que `MapData`/`Database`, `_ => {}` (514/568). Aucun `inject_common_events`.

### Étape 1 — Verify read-only + test rouge (priorité absolue)
- [x] Pas de fixture Wolf réelle dans ce checkout (`test/性処理係のある学校` = MV/MZ) →
      reproduction via CE v3 synthétique (`CommonEventsV3::synthetic_messages`), pas de fixture chiffrée
- [x] Test **rouge** via le **regroupement** (extract→`injection_bucket`→`inject_all_to_memory`)
      avec 2 event_names → prouvé rouge (compile-fail sur `injection_bucket` absent, puis
      assert perte). `test_common_events_translations_survive_export`

### Contraintes de correction (silencieuses si ratées — cf. advisor)
- [x] **C1 — Bucket unique** : `injection_bucket()` collapse tous les `CommonEvents/*` en
      `COMMON_EVENTS_BUCKET = "CommonEvents/CommonEvent"`. Les 2 sites de bucketing d'`export.rs`
      (`collect_wolf_zip_entries` + `debug_inject_file`) l'utilisent. Clé complète conservée.
- [x] **C2 — Parité de clés** : injecteur régénère `CommonEvents/{event_name}/{event_idx}/{cmd_idx}`
      (+`/choices/{choice_idx}`), pas de `pages`, `event_name = event.event_name()` (v2) / `event.name` (v3).
- [x] **C3** : test rouge passe par `injection_bucket` + `inject_all_to_memory` (2 event_names).

### Implémentation
- [x] `inject_common_events(bytes, translations, version)` : v2 → `common_events_parser::parse_bytes`
      (catch_unwind) + `patch_common_events_strings` (remplacements ordonnés, dst=src si non traduit) +
      `splice_wolf_strings` (splice partagé extrait de `patch_mps_strings`). v3 → `inject_common_events_v3`
      (`is_lz4_v3` → `decompress` → `CommonEventsV3::parse` → mute `string_args` → `dump` → `recompress`).
- [x] Arm `"CommonEvents"` dans **`inject_all_to_memory` ET `inject_all`** → `load_common_event_bytes`,
      écrit/emet `Data/BasicData/CommonEvent.dat`.
- [x] `export.rs` : les 2 sites routent via `injection_bucket`.

### Vérification
- [x] **v3 (Inko)** vert : `test_common_events_translations_survive_export` (2 CE, both survive) via `CommonEventsV3::synthetic_messages`
- [x] **v2 (Honoka)** vert : fixture v2 synthétique construite à la main (`make_v2_common_event_dat`) →
      `test_v2_common_event_fixture_extracts` + `test_v2_common_events_translations_survive_export` (2 CE) +
      `test_v2_common_events_identity` (byte-exact, doublons → pas de dé-alignement du splice)
- [x] `test_injection_bucket_collapses_common_events`
- [x] **Vérif fichiers réels** (fixtures fournies par l'utilisateur, renommées en `Densyanai_Inko_ver2.0` /
      `月咲流ホノカver1.03` pour matcher les 13 refs de tests existantes) :
      `test_real_honoka_common_events_inject` (v2 : identity byte-exact + trad round-trip) +
      `test_real_inko_common_events_inject` (v3.5 : identity payload décompressé + trad round-trip)
- [x] Gate : `pnpm typecheck` ✅ · `cargo clippy -- -D warnings` ✅ · `cargo test` = **352 pass / 0 fail / 4 ignored**
- [x] `docs/architecture.md` : section `wolf/injector.rs` + date 2026-07-01
- [x] CHANGELOG.md (Fixed)

**Phase 1 : livrée — v2 (Honoka) ET v3 (Inko) vérifiés sur fixtures synthétiques ET sur les jeux réels. Commitée + mergée sur `main` (2 commits + merge --no-ff).**

### Résolu par les fixtures fournies
- [x] Les 2 tests `test_real_inko_*_round_trip` qui paniquaient (fixture Inko absente) passent maintenant
      (fixtures présentes). Note portabilité : ils paniquent toujours (au lieu de skip) sur un checkout sans
      fixtures — aligner sur `if !path.exists() { return; }` reste un petit nettoyage optionnel.

---

## Complétées (session 2026-06-17/18)

- [x] Wolf extractor skip filters : `X[`/`zz` events, `自動ｼｽﾃﾑ初期化` DB, `@N\n` tokenizer (317 tests)
- [x] `extract_wolf_speakers` Tauri command + bouton "Speakers" dans GlossaryPanel
- [x] `SourceFile.translated_count` / `total_count` + requête SQL `get_source_files`
- [x] `debug_inject_file` Tauri command (Wolf, complétude enforced)
- [x] `scan_font_status` Tauri command + `FontSizeDialog` + `\f[N]` prefix management
- [x] `export_project` étendu avec `fontSize` / `replaceExisting`
- [x] Bouton Debug Inject par fichier dans `FileTree.tsx` (hover, `FlaskConical`)
- [x] Docs CHANGELOG + ROADMAP + architecture.md mis à jour

## Complété — MV/MZ placeholder codes custom + GameTitle (2026-06-19)

- [x] 1. `tokenizer.rs` — Groupe F : `\FF[...]`, `\F[...]`, `\AA[...]` dans RE_MVMZ + RE_MZONLY
- [x] 2. `mv_mz/extractor.rs` — GameTitle + " by Hoshi2Star"
- [x] 3. 6 tests Groupe F + test GameTitle mis à jour
- [x] 4. 323 tests ✓ · clippy ✓

## Complété — Debug Extraction universelle (2026-06-19)

Objectif : rendre le bouton Bug (debug dump JSON) disponible pour tous les moteurs,
pas uniquement Wolf. Le JSON doit avoir un format unifié pour que Claude puisse
l'analyser et identifier ce qui mérite traduction vs ce qui peut être skippé.

- [x] 1. `commands/project.rs` — ajouter `debug_dump_segments` générique (dispatch par moteur)
- [x] 2. `commands/project.rs` — supprimer `debug_dump_wolf_segments` (remplacé)
- [x] 3. `lib.rs` — remplacer `debug_dump_wolf_segments` par `debug_dump_segments`
- [x] 4. `AppToolbar.tsx` — retirer la condition `engine === "wolf"`, appeler `debug_dump_segments`
- [x] 5. Vérification : cargo clippy ✓ · pnpm typecheck ✓

## En cours — Stats de segments (2026-06-26)

Trois emplacements : toast post-extraction · barre dans ProjectList · % dans toolbar pill.

- [x] 1. Rust `domain/types.rs` — ajouter `translated_count` + `needs_review_count` à `ProjectStats`
- [x] 2. Rust `commands/project.rs` — étendre la query SQL de `get_project_stats` (5 sous-requêtes)
- [x] 3. TS `lib/types.ts` — ajouter interface `ProjectStats` partagée
- [x] 4. TS `stores/project.ts` — ajouter `activeProjectStats`, fetch après open, toast si `!wasRestored`
- [x] 5. TS `useAppHandlers.ts` — supprimer interface locale, importer depuis `lib/types`
- [x] 6. TS `AppToolbar.tsx` — afficher `37%` dans la pill projet
- [x] 7. TS `ProjectList.tsx` — fetch stats par carte, afficher barre + compteurs
- [x] 8. i18n `en.json` + `fr.json` — ajouter clé `project.extracted`
- [x] 9. Vérification : `cargo clippy` ✓ · `pnpm typecheck` ✓

## En cours — Tokenizer Groupe G + \# (2026-06-26)

- [x] 1. `tokenizer.rs` — ajouter Groupe G (`\\n<[^>]+>`) dans RE_MVMZ et RE_MZONLY
- [x] 2. `tokenizer.rs` — ajouter `\#` (échappé) dans Groupe B des deux regex
- [x] 3. `tokenizer.rs` — 4 tests : tokenize `\n<Name>`, tokenize `\#`, round-trip, pas de conflit avec `\n[N]`
- [x] 4. Vérification : 27 tests ✓ · clippy ✓

## Complété — Export ZIP (2026-06-26)

- [x] 1. `Cargo.toml` — ajouter crate `zip = "2"`
- [x] 2. `engines/mv_mz/injector.rs` — ajouter `inject_to_bytes(raw_json, pairs) -> Vec<u8>`
- [x] 3. `engines/wolf/injector.rs` — ajouter `inject_all_to_memory(...) -> Vec<(String, Vec<u8>)>`
- [x] 4. `commands/export.rs` — refactorer `export_project` → zip `hoshi2star.zip` + `collect_wolf_zip_entries` + `write_zip`
- [x] 5. `commands/export.rs` — return type `Result<String, String>` (retourne le chemin zip)
- [x] 6. `useAppHandlers.ts` — `invoke<string>`, toast description = chemin zip
- [x] 7. i18n `en.json` + `fr.json` — messages mis à jour (ZIP / hoshi2star.zip)
- [x] 8. Vérification : clippy ✓ · typecheck ✓ · 336 tests ✓ (2 échecs pré-existants Inko)

## Complété — Font size MV/MZ (\\FS[N]) (2026-06-27)

`\FS[N]` MZ-natif (Groupe C). `\f[N]` Wolf-only. Dialog gate wolf/mv_mz.
Hint affiché pour mv_mz : nécessite MZ ou plugin messages pour MV.
clippy ✓ · typecheck ✓ · 336 tests ✓ (2 Inko pré-existants)

- [x] 1. `export.rs` — `RE_FONT_PREFIX_MVMZ` + `engine: String` dans `FontScanResult`
- [x] 2. `export.rs` — `apply_font_prefix(text, n, replace, engine)` engine-aware
- [x] 3. `export.rs` — `scan_font_status` fetch engine depuis DB, retourne engine
- [x] 4. `export.rs` — `persist_font_size(…, engine)` passe engine à apply
- [x] 5. `export.rs` — `export_project` fetch engine avec game_path
- [x] 6. `export.rs` — `debug_inject_file` utilise engine (plus `_engine`)
- [x] 7. `lib/types.ts` — `engine: string` dans `FontScanResult`
- [x] 8. `useAppHandlers.ts` — gate wolf/mv_mz uniquement
- [x] 9. `FontSizeDialog.tsx` — `code` calculé, hint mv_mz
- [x] 10. `en.json` + `fr.json` — `{{code}}` interpolé + clé `hintMvMz`
- [x] 11. Vérification ✓

## En cours — Externalisation des prompts LLM vers TOML

Objectif : sortir les prompts hardcodés de `provider.rs` et `glossary.rs` vers des
fichiers `.toml` embarqués à la compilation via `include_str!()`. Structure dossier
dès maintenant pour accueillir les langues cibles futures sans refactor.

**Architecture :**
```
src-tauri/prompts/
  translate/
    default.toml    ← fallback générique (ja→en aujourd'hui)
  glossary/
    default.toml    ← fallback générique
```
Quand on ajoutera FR : créer `translate/fr.toml` + bras `"fr"` dans le `match`.

**Variables dans les templates :**
- `translate/default.toml` : `{{source_lang}}` / `{{target_lang}}` / `{{glossary}}` / `{{segments}}`
- `glossary/default.toml` : `{{target_lang}}` / `{{source_list}}`
- Les valeurs sont des noms complets (`"Japanese"`, `"English"`) — pas des codes courts (`"ja"`, `"en"`)
  → `translate.rs` conserve `"ja"`/`"en"` en interne ; `prompts.rs` expose `lang_code_to_name()`

**Fichiers créés :**
- `src-tauri/prompts/translate/default.toml`
- `src-tauri/prompts/glossary/default.toml`
- `src-tauri/src/llm/prompts.rs`

**Fichiers modifiés :**
- `src-tauri/Cargo.toml` — ajouter `toml = "0.8"`
- `src-tauri/src/llm/mod.rs` — `pub mod prompts`
- `src-tauri/src/llm/provider.rs` — remplacer `format!()` hardcodé
- `src-tauri/src/core/glossary.rs` — remplacer strings hardcodées

- [x] 1. `Cargo.toml` — ajouter dépendance `toml = { version = "0.8", features = ["parse"] }`
- [x] 2. Créer `src-tauri/prompts/translate/default.toml` — system + user avec variables ci-dessus
- [x] 3. Créer `src-tauri/prompts/glossary/default.toml` — system + user avec variables ci-dessus
- [x] 4. Créer `src-tauri/src/llm/prompts.rs` :
         · `PromptTemplate { system, user }` + `render(part, vars)`
         · `fn lang_code_to_name(code: &str) -> &str` (`"ja"` → `"Japanese"`, `"en"` → `"English"`, …)
         · `LazyLock` `TRANSLATE_DEFAULT` + `GLOSSARY_DEFAULT`
         · `fn translate_for(target_lang: &str) -> &'static PromptTemplate` (fallback default)
         · `fn glossary_for(target_lang: &str) -> &'static PromptTemplate` (idem)
- [x] 5. `src-tauri/src/llm/mod.rs` — ajouter `pub mod prompts`
- [x] 6. `src-tauri/src/llm/provider.rs` — appeler `prompts::translate_for(&context.target_lang)`,
         passer `lang_code_to_name(source_lang)` et `lang_code_to_name(target_lang)` au `render()`
- [x] 7. `src-tauri/src/core/glossary.rs` — appeler `prompts::glossary_for(lang_target)`,
         passer `lang_code_to_name(lang_target)` au `render()`
- [x] 8. Vérification : clippy ✓ · 343/349 tests ✓ (2 échecs Inko pré-existants, 4 ignored)

## Backlog

- [ ] 🐛 TM : doublons à chaque re-sauvegarde (`tm.rs::insert` REPLACE inopérant,
      index non-UNIQUE) — découvert Phase 3, cf. section Phase 3
- [ ] 🐛 `pnpm lint` cassé : migrer `.eslintrc.*` → `eslint.config.js` (ESLint 10)
- [ ] QA live : câbler les termes glossaire dans `qa_check_segment` +
      `update_segment` (aujourd'hui `&[]` — le rapport les applique depuis Phase 4)
- [ ] Anneaux de progression par fichier dans FileTree (FileTree rings) — `translated_count`/
      `total_count` maintenant disponibles; rend la tâche dormante Tenmon réalisable
- [ ] Documentation workflow WolfX (pré-étape UberWolf) dans `docs/engines.md` +
      message UI quand `PossibleWolfX` est détecté (ROADMAP F5)
- [ ] Recrutement beta testeurs (Discord fan-trad / F95zone) — ROADMAP F3
- [ ] Diff-aware merge (`core/diff.rs`) — ROADMAP F4

### Plan détaillé — RW : extraction et réinjection Wolf v2/v3 (2026-10-26, Claude) — PLAN VALIDÉ

**Date :** 2026-10-26 — Claude. **Statut :** PLAN VALIDÉ le 2026-10-26 (D1 = a, D2 = a, D3, D4 oui, D5 = a, D6 oui). Preuves locales (hors Git) : `RAE-PLAN/wolf/`, `RAE-PLAN/essais/RESULTATS.md`.

#### Base de preuves

- Prototypes Python validés hors jeu **et en jeu** (`RAE-PLAN/wolf/_outils/`, résultats dans `RAE-PLAN/essais/RESULTATS.md`) :
  - **Wolf 2.23** : archive DXA v6, aller-retour identique octet par octet ; 19/19 cartes et `CommonEvent.dat` v2 réécrits à l'identique ; archive reconstruite **acceptée en jeu** (W3) ;
  - **Wolf 3.658** : archive DXA v8 (chiffrement 314) ; 71/71 fichiers v3 réécrits à l'identique ; archive reconstruite, table non compressée, **acceptée en jeu** (V3, en français et en anglais).
- **Ordre de chargement vérifié en jeu (v2 et v3) : l'archive passe avant les fichiers libres** (W1, V1). L'export actuel de Hoshi2Star (fichiers traduits libres dans un zip) est donc **sans effet** sur un jeu livré en archive.
- Défauts de notre Rust actuel, tous vérifiés par lecture :
  1. signature v6 chiffrée refusée (`decrypt/legacy_xor.rs:195-204`, `:518-520`) ;
  2. LZ refusé en v6 (`:573-576`) ;
  3. chaîne-clé « v3.14 » absente (`:967-968`), le jeu étant pris pour du WolfX ;
  4. cartes v2 et v3 non compressées refusées (`extractor.rs:508-513`) ;
  5. version détectée « v2 » à partir de la page de codes 932 (`detector.rs:282-285`) ;
  6. échecs d'archive ignorés en silence (`extractor.rs:215-217`) ;
  7. lecture de la source dans `Data/` avant l'archive (`extractor.rs:337-365`, `738-750`), alors que le jeu lit l'archive en premier ;
  8. aucun contrôle après écriture Wolf ;
  9. `unknown1` des `.dat` toujours écrit à 0 (`injector.rs:285-295`).

#### Comportement visé (utilisateur)

- **Ouverture :** un jeu Wolf v2 ou v3 livré en archive, ou en `Data/` libre, s'ouvre et ses textes sont extraits. Une archive illisible (nouveau chiffrement 3.31+, WolfX, Pro, clé inconnue) donne **un message clair**, jamais un projet vide en silence.
- **Export :** le zip contient **l'archive reconstruite** sous le même nom (`Data.wolf`, ou `Data/*.wolf` selon le jeu) avec les fichiers traduits ; on l'extrait par-dessus le jeu, et le jeu s'affiche traduit. Si le jeu est en fichiers libres, le zip contient les fichiers libres traduits, comme aujourd'hui.
- **Contrôles :** chaque fichier produit est relu ; toute différence hors des textes prévus refuse l'export, avec la liste des écarts (même règle que la porte d'intégrité MV/MZ).

#### Décisions à valider

- **D1. Format de livraison.**
  - (a) **recommandé** : zip avec l'archive reconstruite. Simple et dans la continuité de l'export actuel ; le zip peut peser de 200 Mo à 2 Go (archive déjà compressée, stockée sans recompression) ;
  - (b) dossier « copie complète du jeu » traduit, à côté du jeu.
- **D2. Nouveau chiffrement 3.31+, WolfX et Pro.**
  - (a) **recommandé** : refus à l'ouverture, avec un message qui explique le déchiffrement préalable par UberWolf ;
  - (b) lecture native (lourd ; licence DxLib à vérifier).
- **D3. Accents.**
  - v2 (Shift-JIS) : **remplacer les lettres accentuées par leur lettre de base** à l'export (é → e), avec le compte des lignes touchées dans le rapport. **Recommandé.** Aujourd'hui l'export échoue au premier accent.
  - v3 (UTF-8) : écrire les accents tels quels. Le rapport avertit que les polices du jeu peuvent ne pas les avoir (vu sur le jeu 3.658). Une option « replier les accents » par projet viendra plus tard.
- **D4. Archive reconstruite :** fichiers modifiés stockés **non compressés** ; v6 : alignement d'origine conservé ; v8 : fichiers modifiés ajoutés en fin de données, table écrite non compressée (drapeau DxLib « pas de compression d'en-tête »). C'est exactement ce qui a été validé en jeu. **Recommandé : oui.**
- **D5. Tests sur vrais jeux :** les jeux ne vont jamais dans Git.
  - (a) **recommandé** : tests sur fichiers synthétiques dans le gate cloud ;
  - plus des tests `#[ignore]` pointés par une variable d'environnement (`H2S_WOLF_GAMES=…`), que tu lances toi-même en local avec peu de cœurs (`cargo test -j 2 -- --ignored wolf_real`), quand tu le décides.
- **D6. Où travailler :** **worktree séparé** `../Hoshi2Star-rw`, branche `feat/rw-wolf` depuis `main`. Le dépôt principal et les worktrees Codex ne sont pas touchés. Commits locaux ; push seulement avec ton accord, pour le gate cloud. **Recommandé : oui.**

#### Étapes

Chaque étape : code, tests unitaires sur fichiers synthétiques, journal. Pas de build local ; gate en cloud après push autorisé.

**RW-1 — Lecture des archives** (`engines/wolf/decrypt/legacy_xor.rs`), effort M. — **[x] code et tests (`5d90131`) ; gate cloud vert sur `cc7efc7` (724 Rust OK). Vraies archives : à vérifier en RW-9.** Fait en plus : noms et chemins réels v6 (table de noms DxLib + arbre des dossiers, comme v8).
- v6 : chercher la clé sur l'en-tête chiffré dès l'octet 0, puis contrôler `DX` + version **après** déchiffrement ; garder la voie actuelle pour les en-têtes en clair.
- v6 : décompression LZ des fichiers compressés (réutiliser `lz_decode` de v8).
- v8 : lire la version de chiffrement (16 bits hauts de `Flags`) ; choisir la chaîne-clé publique selon cette version (« v2.225 », « v3.00 », « v3.14 ») plutôt qu'au hasard ; version ≥ 331 et hors Pro ⇒ nouvelle erreur `UnsupportedWolfCrypt { crypt_version }` ; 0x64/0xC8 et ≥ 1000 ⇒ WolfX/Pro (erreur existante).
- Constantes de format (chaînes-clés) avec attribution (UberWolf, MIT).
- Tests : archives synthétiques v6 (signature chiffrée, LZ) et v8 (« v3.14 ») fabriquées dans les tests à partir de l'écrivain RW-3 ou d'octets construits à la main.

**RW-2 — Détection de version** (`engines/detector.rs`), effort S. — **[x] gate cloud vert sur `151e9f2` (727 Rust OK).** Ordre retenu : magic de la base libre, magic de la base dans l'archive, version de chiffrement v8 (repli), défaut v2 : le contenu fait foi, la version de chiffrement ne dit que l'éditeur qui a empaqueté.
- Ne plus déduire la version de la page de codes de l'archive.
- Utiliser, dans l'ordre : la version de chiffrement v8, l'octet UTF-8 (`0x55`) des signatures de cartes et de `.dat`, l'en-tête de `SysDatabase.dat`.

**RW-3 — Écrivain d'archive** (nouveau `engines/wolf/decrypt/writer.rs`), effort M.
- `rebuild_v6(archive, remplacements)` et `rebuild_v8(archive, remplacements)`, selon les prototypes `dxa6.py` et `dxa8.py`.
- Tests : reconstruction sans changement identique octet par octet (v6) ; relecture conforme de tous les fichiers (v6, v8) ; fichier remplacé relu identique.
- **Plan détaillé RW-3 (2026-10-26, Claude) — [x] gate cloud vert sur `dc006ab` (741 Rust OK) ; test réel non exécuté :**
  - [x] `legacy_xor.rs` : `read_layout(data) -> DxaLayout` (version, table déchiffrée tronquée à sa taille, adresses, chiffrement, entrées : chemin complet, décalage de l'entrée dans la table des fichiers, adresse et tailles des données, clé par fichier v8), réutilisant les fonctions de lecture existantes. `extract_all` n'est pas réécrit (pas de refactor hors périmètre).
  - [x] `writer.rs` : `rebuild_archive(archive, remplacements {chemin → octets clairs}, sortie: &mut dyn Write) -> RebuildReport`, erreurs `WriterError` (`thiserror`) : chemin inconnu, disposition non prise en charge (v5, clé v2.255 stockée dans l'archive), lecture, écriture.
    - v6 (`dxa6.py`, validé en jeu, W3) : données réécrites dans l'ordre physique d'origine ; fichier inchangé = octets chiffrés d'origine + bourrage d'origine s'il fait l'alignement 4, sinon zéros ; fichier remplacé = non compressé, XOR à la position « taille », `PressDataSize = -1` ; table recopiée avec adresses et tailles à jour, chiffrée depuis 0 ; en-tête rechiffré dans son mode d'origine (signature chiffrée ou en clair) avec la nouvelle adresse de table ; octets avant les données et après la table recopiés.
    - v8 (`dxa8.py`, validé en jeu, V3) : archive recopiée jusqu'à la table ; fichiers remplacés ajoutés à la fin des données (alignement 8), non compressés, XOR clé du fichier à la position « taille », Huffman et LZ à -1 ; table écrite non compressée chiffrée avec la clé globale ; en-tête : adresse de table, drapeau `DXA_FLAG_NO_HEAD_PRESS`.
  - [x] Tests : sans remplacement, v6 identique octet par octet (signature chiffrée et en clair) et v8 identique (table déjà non compressée) ; remplacement d'un fichier LZ en sous-dossier (v6) et d'un fichier v8 « v3.14 » puis relecture par `extract_all` (fichier remplacé = nouveau contenu, autres inchangés) ; chemin inconnu refusé ; archive 3.31+ refusée. Constructeur de test v6 aligné sur 4 comme DxLib.
  - [x] Test réel `#[ignore]` `wolf_real_archive_rebuild` : `H2S_WOLF_ARCHIVES` = liste de fichiers `.wolf` séparés par `:` ; reconstruction sans remplacement (v6 : identique octet par octet ; v8 : tous les fichiers relus identiques), puis avec un fichier remplacé. Mémoire : quatre à cinq fois la taille de l'archive (commencer par le `Data.wolf` 2.23 de 204 Mo).
  - [x] Ajout après revue : `find_v8_key` exige une table vraisemblable (racine sans parent, nombre d'entrées raisonnable, contrôle de `dxa8.py`) ; sans lui, une table non compressée (archive reconstruite) se « déchiffre » avec n'importe quelle clé et la version de chiffrement seule choisissait la clé. Tests : clé « v3.14 » annoncée en chiffrement 0 relue juste (lecture et reconstruction).

**RW-4 — Cartes et événements communs non compressés** (`engines/wolf/v3_format/`), effort M.
- Accepter les cartes de version < 0x65 (v2 Shift-JIS, ou v3 0x64 UTF-8) et `CommonEvent.dat` hors 0x93/0xCC : même modèle plat, sans LZ4 ni bloc v3.5 (`wolf_v2.py` / `wolf_v3.py`).
- Retirer les refus `UnsupportedWolfFormat` correspondants (`extractor.rs`, `injector.rs`).
- Tests : aller-retour octet par octet sur fichiers synthétiques v2 et 0x64 ; injection d'un 101 et d'un 102 puis relecture.
- **Plan détaillé RW-4 (2026-10-26, Claude) — [x] gate cloud vert (734 Rust OK, correctif e2e vérifié sur copie) ; test réel `--ignored` non exécuté :**
  - Mesure préalable sur vrais fichiers (lecture seule, script local hors Git) : 2.23 = 18 cartes 0x64 + `CommonEvent.dat` 0x8F, Shift-JIS, 257 751 chaînes ; 3.658 = cartes 0x64 / 0x65 / 0x67 + `CommonEvent.dat` 0xCC, UTF-8, 123 165 chaînes. **0** échec de décodage strict, **0** différence au ré-encodage, **0** chaîne sans NUL final, **0** octet que `encoding_rs` refuserait. Commande 201 : toujours terminateur 0x01 (370 + 14 en v2, 1 139 en v3). ⇒ le modèle `String` actuel suffit ; pas de règle « 201 à terminateur 0 » (celle du prototype v2 est inutile).
  - [x] Conteneur choisi d'après la version : carte LZ4 si version ≥ 0x65 (bloc v3.5 si ≥ 0x67), sinon fichier en clair ; `CommonEvent.dat` LZ4 si version 0x93 / 0xCC, sinon en clair. Nouveaux `unpack_map` / `pack_map` (`compression.rs`) et `unpack` / `pack` (`common_events.rs`) : détecteurs explicites du format en clair (signature, drapeau 0x00 / 0x55, plage de version) ; recompression seulement si la source était compressée ; tout autre contenu ⇒ erreur.
  - [x] Extracteur et injecteur : passer par ces fonctions ; supprimer `UnsupportedWolfFormat` et `WOLF_V2_UNSUPPORTED`.
  - [x] Garder le refus groupé (« jamais de projet ouvert sans ses dialogues ») : tout échec de lecture d'une carte ou de `CommonEvent.dat` alimente `reject_unreadable` ⇒ nouvelle erreur `UnreadableWolfFiles` (marqueur `wolf_unreadable_files`). Changement assumé : un échec v3 n'est plus ignoré en silence.
  - [x] Tests à retourner : extracteur `test_v2_map_is_rejected_explicitly`, `test_extract_all_wolf_refuses_a_v2_game`, `test_reject_unsupported_lists_at_most_three_files`, `test_v2_common_events_are_rejected_explicitly`, `test_real_honoka_is_refused` ; injecteur `test_inject_v2_map_is_refused`, `test_inject_v2_common_events_is_refused`, `test_export_of_a_v2_map_fails_explicitly`.
  - [x] Nouveaux tests synthétiques : carte v2 (Shift-JIS 0x64) et carte UTF-8 0x64 avec un 101 et un 102 : extraction, aller-retour identique sans traduction, injection puis relecture, sortie non compressée ; `CommonEvent.dat` 0x8F idem ; contenu inconnu ⇒ refus groupé.
  - [x] Test réel `#[ignore]` `wolf_real_round_trip` (D5) : `H2S_WOLF_GAMES` = dossier dont chaque sous-dossier contient `MapData/` et `BasicData/` ; pour chaque carte et `CommonEvent.dat` : `dump(parse(unpack(x))) == unpack(x)` et, en clair, `pack(...) == x` octet par octet.
  - [ ] Interface (RW-8) : la branche `WOLF_V2_UNSUPPORTED` de `src/lib/projectError.ts` devient morte ; la retirer et traduire `wolf_unreadable_files`.

**RW-5 — Source et livraison** (`extractor.rs`, `commands/export.rs::collect_wolf_zip_entries`), effort M.
- Lecture de la source : l'archive d'abord quand elle existe (comme le jeu), les fichiers libres ensuite.
- Nouveau `WolfDeliveryPlan` : pour chaque archive qui contient au moins un fichier traduit ⇒ archive reconstruite (RW-3) dans le zip, au même chemin ; fichiers sans archive ⇒ fichiers libres.
- Les échecs d'archive remontent en erreur visible, plus de `continue` silencieux.
- **Plan détaillé RW-5 (2026-10-26, Claude) — [x] gate cloud vert sur `610cd33` (755 Rust OK) :**
  - [x] `engines/wolf/sources.rs` : `WolfSources::load(game_dir)`, chargé une fois par opération, indexé par chemin logique relatif à `Data/` (`MapData/Map001.mps`, `BasicData/DataBase.dat|.project`, `BasicData/CommonEvent.dat`), avec l'origine de chaque fichier (`Loose` ou `Archive { archive, path }`).
    - Archives lues, comme le jeu, avant les fichiers libres : `Data.wolf` à la racine (préfixe vide), `Data/MapData.wolf` (préfixe `MapData/`), `Data/BasicData.wolf` (préfixe `BasicData/`) ; noms comparés sans tenir compte de la casse. Seuls les fichiers utiles sont déchiffrés (`extract_matching` : enfants directs de `MapData/` en `.mps`, de `BasicData/` en `.dat`/`.project`) ; les copies imbriquées (« données d'exemple ») sont ignorées, ce qui règle la note RW-1 sur `basic_data_entry_name`. Les autres archives (`Picture.wolf`…) ne sont pas lues.
    - Fichiers libres `Data/MapData/*.mps`, `Data/BasicData/*.dat|.project` : seulement pour ce qu'aucune archive ne fournit.
    - Archive présente mais illisible (3.31+, WolfX, clé inconnue) ⇒ erreur visible `UnreadableWolfArchive { archive, raison }` à l'ouverture et à l'export, avec la consigne : déchiffrer par UberWolf puis retirer les `.wolf` du dossier du jeu. Plus de `continue` silencieux.
    - Ajout après revue : une archive qui contient des `.mps` que le filtre ne place pas sous `MapData/` (archive v5 sans dossiers, archive séparée à la disposition non vérifiée sur un vrai jeu) ⇒ refus visible qui cite quelques chemins, jamais un projet ouvert sans ses cartes. Messages `UnsupportedWolfCrypt` / `PossibleWolfX` complétés : retirer les `.wolf` du dossier après déchiffrement (changement de comportement à signaler : un `.wolf` illisible laissé à côté d'un `Data/` déchiffré refuse désormais le projet).
  - [x] Extraction (`extract_all_wolf`, `extract_wolf_project`) et injection (`inject_all_to_memory`) passent par `WolfSources` ; anciens chargeurs (`load_mps_files`, `load_dat_files`, `load_common_event_bytes`, `load_mps_for_stem`, `load_dat_for_stem`, `extract_files_from_archives`, `extract_dat_pairs_from_archives`, `basic_data_entry_name`) retirés s'ils n'ont plus d'usage.
  - [x] Livraison : fichier traduit venu d'une archive ⇒ remplacement dans cette archive ; chaque archive touchée est reconstruite (`rebuild_archive`, RW-3) et livrée au même chemin dans le zip (`Data.wolf`, `Data/MapData.wolf`…) ; fichier venu de `Data/` ⇒ fichier libre comme aujourd'hui. Entrées `.wolf` stockées sans recompression dans le zip (D1).
  - [x] Contrôle de l'archive reconstruite (reporté de RW-6) : `integrity::verify_archive_rebuild` sans tout décoder : mêmes chemins ; fichiers inchangés = mêmes octets stockés (v6 : tranche d'origine ; v8 : mêmes champs d'entrée et préfixe recopié identique hors en-tête) ; fichiers remplacés relus par `extract_matching` = octets prévus. Les fichiers internes (carte, base) restent vérifiés par RW-6 avant reconstruction.
  - Hors périmètre, noté : `debug_inject_file` (commande de débogage, écrit en `Data/`) reste en fichiers libres ; mémoire de l'export par archive = environ deux fois la taille de l'archive (lecture + reconstruction en mémoire), écriture en flux à prévoir si besoin.
  - [x] Tests : priorité archive > fichier libre ; fichier libre utilisé quand l'archive ne l'a pas ; copies imbriquées ignorées ; archive illisible ⇒ erreur à l'ouverture ; export d'un jeu en archive (v6 et v8 synthétiques) ⇒ zip avec l'archive reconstruite, relue par `extract_all` avec la traduction ; contrôle d'archive : reconstruction acceptée, fichier inchangé altéré et fichier remplacé erroné refusés ; e2e : ouverture et export d'un jeu Wolf livré en `Data.wolf` v8 **sans clé, construit à la main** (drapeaux `0x1 | 0x2`, aucun chiffrement : les constructeurs `test_archives` sont `cfg(test)` de la bibliothèque, invisibles des tests d'intégration) ; la livraison v6 reste testée au niveau bibliothèque. Mémoire : libérer l'archive d'origine dès la reconstruction vérifiée ; écriture en flux dans le zip si l'essai RW-9 sur le jeu de 2,1 Go peine.

**RW-6 — Contrôles après écriture** (nouveau `engines/wolf/integrity.rs`), effort S–M.
- Reparser chaque `.mps`, `CommonEvent.dat` et `.dat` produit ; vérifier que seules les chaînes prévues ont changé ; relire l'archive reconstruite (liste des fichiers, contenu des fichiers non modifiés, fichiers traduits).
- Écart ⇒ `IntegrityIssue` et export refusé (dialogue existant).
- Corriger au passage `unknown1` des `.dat` (valeur d'origine conservée).
- **Plan détaillé RW-6 (2026-10-26, Claude) — [x] gate cloud vert sur `d216d57` (748 Rust OK) ; archive reconstruite vérifiée en RW-5 :**
  - [x] Type d'écart : réutiliser `engines::mv_mz::integrity::IntegrityIssue` (variantes génériques ; `pointer` = clé Wolf) et `summarize`, pour que l'export refuse avec le même message.
  - [x] Principe (indépendant de l'injecteur) : relire l'original O **réellement lu par l'injecteur** et la sortie N ; (1) structure : O et N avec tous les textes vidés doivent être égaux (`StructureChanged`) ; (2) textes, clé par clé : clé prévue ⇒ N = traduction (`PlannedValueMissing`) ; clé non prévue ⇒ N = O (`UnplannedChange`) ; clé prévue absente de O ⇒ `PlannedValueMissing` ; illisible ⇒ `Unparseable`.
    - cartes (`MapV3`, 101/102, clés `MapData/{carte}/events/…`) et `CommonEvent.dat` (`CommonEventsV3`, clés `CommonEvents/{nom}/…`) ; le conteneur suit la version, comparée par la structure ;
    - `.dat` : `DatFile` (types, champs, entiers, `unknown1`), clés `Database/{base}/{type}/{entrée}/{champ}` (premier champ texte de ce nom, comme l'injecteur) ; en-tête (11 octets) identique.
  - **Pas de contrôle « source changée » pour Wolf** : il n'y a pas de copie d'origine des fichiers Wolf ; après un export décompressé sur le jeu, l'original lu contient déjà la traduction et ce contrôle refuserait tout ré-export. Garde « jeu mis à jour » Wolf = lot séparé (équivalent R2, copie d'origine).
  - [x] Vérification dans la boucle d'`inject_all_to_memory` (mêmes octets que l'injection, aucun rechargement d'archive) ; la fonction renvoie aussi les écarts ; `collect_wolf_zip_entries` les remonte, `export_project` les ajoute à `integrity_issues` ⇒ export refusé, rien n'est écrit.
  - [x] `.dat` : `DatType` garde `unknown1` et sa chaîne optionnelle (`STRING_INDICATOR`), réécrits tels quels (fin du `0` codé en dur) ; `PartialEq` dérivé sur les types de `dat_parser`.
  - [x] Vérification de l'archive reconstruite : **déplacée en RW-5** (`verify_archive_rebuild`, `e43ab1f`).
  - [x] Tests : carte (v2 en clair et v3 LZ4) et `CommonEvent.dat` : sortie de l'injecteur acceptée, y compris sur un original déjà traduit ; texte non prévu modifié, structure modifiée, traduction manquante, sortie illisible refusés ; `.dat` idem + `unknown1` à `STRING_INDICATOR` conservé ; e2e : jeu v2, export, export décompressé sur le jeu, ré-export accepté (`wolf_v2_export_can_be_repeated_over_its_own_output`). Le refus `UnplannedChange` n'est pas reproductible en e2e sans bogue d'injecteur : couvert par les tests unitaires de `integrity.rs`.

**RW-7 — Encodage et chemins** (`engines/wolf/encoding.rs`), effort S.
- D3 : repli des accents en v2, avec le compte des lignes touchées.
- Avertissement si le chemin du jeu ou de l'export contient un caractère hors Shift-JIS : un jeu v2 n'y démarre pas, constaté en jeu.
- **Plan détaillé RW-7 (2026-10-26, Claude) — [x] gate cloud vert sur `1661ab5` (760 Rust OK, Vitest 145) :**
  - [x] `encoding::fold_for_shift_jis(texte) -> Cow<str>` : inchangé si tout s'encode ; sinon chaque caractère hors Shift-JIS devient sa lettre de base (décomposition canonique, marques combinantes retirées : é → e, Ç → C), `œ/Œ/æ/Æ/ß` → `oe/OE/ae/AE/ss`, `« » „` → `"`, `‚` → `'`, espaces insécables → espace, `– —` → `-` ; tout autre caractère reste et l'encodeur le refuse comme aujourd'hui (erreur explicite, pas de `?` silencieux).
  - [x] Injecteur : pour un fichier Shift-JIS (drapeau de la carte, de `CommonEvent.dat`, magic du `.dat`), chaque traduction est repliée avant d'être posée ; `InjectionResult::folded_count` compte les textes repliés ; UTF-8 inchangé (D3 : accents écrits tels quels en v3).
  - [x] Intégrité : la valeur attendue d'une clé prévue est la traduction repliée quand le fichier est Shift-JIS.
  - [x] Export : `inject_all_to_memory` renvoie une structure (entrées, écarts, textes repliés) ; le compte est journalisé, son affichage dans le rapport d'export relève de RW-8.
  - [x] Chemin (corrigé en cours de route : le dossier réel contient `〜` U+301C, que l'encodeur WHATWG d'`encoding_rs` accepte, mais que l'aller-retour cp932 de Windows change en U+FF5E ; le contrôle vise donc aussi ces caractères) : `encoding::is_shift_jis(texte)` ; `wolf_path_warning(game_dir, version)` renvoie un avertissement pour un jeu Shift-JIS (v2) dont le chemin contient un caractère hors Shift-JIS (le jeu n'y démarre pas, constaté en jeu) ; journalisé à l'ouverture et à l'export ; affichage en RW-8.
  - [x] Tests : repli (accents français, ligatures, guillemets, espaces insécables, japonais et `…` inchangés, emoji laissé) ; injection v2 d'une traduction accentuée ⇒ texte replié, compté, relu ; v3 UTF-8 ⇒ accents conservés ; intégrité acceptée pour un texte replié ; `.dat` Shift-JIS replié ; avertissement de chemin (v2 + « 〜 » ⇒ avertissement ; v3 ou chemin ASCII ⇒ aucun).

**RW-8 — Interface**, effort S.
- Messages fr/en pour les nouvelles erreurs.
- Lignes du rapport d'export : archive reconstruite, accents repliés, avertissement de police v3.
- **Plan détaillé RW-8 (2026-10-27, Claude) — [x] gate cloud vert sur `1661ab5` (760 Rust OK, Vitest 145) :**
  - Choix : `export_project` garde son retour (chemin du zip ; 29 appels dans les tests) ; les lignes du rapport sont annoncées **avant** l'export par `preflight_export`, que la boîte de confirmation appelle déjà.
  - [x] `ExportPreflight.wolf` (`WolfExportPreflight`, projets Wolf) : `archives` (archives que le jeu lit d'abord et que l'export reconstruit : `Data.wolf`, `Data/MapData.wolf`, `Data/BasicData.wolf`, sans les lire), `shiftJis` (version détectée), `accentedTexts` (traductions que le repli modifie), `pathWarning` (RW-7). Coût : aucun déchiffrement d'archive.
  - [x] Boîte de confirmation d'export : lignes Wolf — archive reconstruite à décompresser par-dessus le jeu ; v2 : N textes écrits sans accents ; v3 : N textes accentués, vérifier la police en jeu ; avertissement de chemin.
  - [x] Erreurs : `projectError.ts` remplace la branche morte `WOLF_V2_UNSUPPORTED` par `wolf_unreadable_archive` et `wolf_unreadable_files` (ouverture et export), détail du backend en description du toast ; clés fr/en ajoutées, clés `wolfV2Unsupported` retirées ; « Moteur non détecté » cite Wolf RPG 2.x et 3.x.
  - [x] Tests : Vitest `projectError` (nouvelles clés, détail, deux langues) ; e2e Rust `preflight_export` sur un jeu v2 avec traduction accentuée (Shift-JIS, compte, sans archive) et sur un jeu `Data.wolf` (archive annoncée).

- Hors périmètre RW, noté le 2026-10-27 : `src/components/editor/ProjectList.tsx` n'est pas au format Prettier (écart déjà présent sur `main` @ `2331c75`, environ 250 lignes, JSX de la page d'accueil) ; `pnpm lint` ne lance pas Prettier. À corriger dans un commit à part (`prettier --write` sur ce fichier), et envisager d'ajouter `prettier --check` au gate.

**RW-9 — Vérification**, effort S.
- Gate cloud.
- Tests réels `--ignored` (D5).
- **Essai en jeu de l'export produit par l'app** sur les jeux 2.23 et 3.658, avec la même fiche que les prototypes.

**Ordre :** RW-1, RW-2, RW-4, RW-3, RW-6, RW-5, RW-7, RW-8, RW-9. Effort total : L.

#### Hors périmètre

- Textes en image (menu titre du jeu 3.658).
- Polices de remplacement pour les accents en v3.
- Lecture native du nouveau chiffrement 3.31+.
- Commandes Wolf autres que 101/102 (122, 150…).
- Bakin.
