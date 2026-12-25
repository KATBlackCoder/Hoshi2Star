# Reprise — décembre 2026

> Archive du 2026-12-25 : sections retirées de `tasks/handoff.md`, texte inchangé, statuts et « prochaines actions » de l'époque.
> Index et ce qui reste ouvert : [README.md](README.md).

## En-tête du fichier au 2026-12-25

**Mis à jour :** 2026-12-25 — Claude (session locale, PR #51 « glossaire simple » relue et fusionnée ; ensuite, essai par l'utilisateur, puis plan WB).
**Publication :** **v0.5.0 publiée le 2026-11-19** (commit `3e85950`, tag `v0.5.0`, workflow `release.yml` vert Linux
et Windows, release publiée à 07:25 UTC ; `latest.json` en 0.5.0 pour la mise à jour automatique). Faite **avant** DD V2/V4 (exports avant/après DD non comparés), à sa demande ; extraction Wolf
vérifiée sur 2 jeux sur 4 de `Beta-Games/`.
**Objectif utilisateur :** plan CL, le terminal comme outil principal et l'app comme écran simple (en tête de `tasks/todo.md`).
**Statut :** plan CL, phases 1 et 2 sur 4 fusionnées ; la phase 1 est essayée dans l'app, la phase 2 pas encore (section suivante). **Plan UWF terminé le 2026-11-19.** UWF-1 à UWF-6 fusionnés (PR #41) ; UWF-V validé en jeu sur les deux
jeux, en anglais (`docs/journal/2026-11-18-uwf-v.md`) ; UWF-7 (retrait de `engines/wolf/decrypt/`, −3 586 lignes)
fusionné (PR #43, `a8c50fb`, gate cloud 827 / 0 / 12, Vitest 210 ; `docs/journal/2026-11-18-uwf-7.md`). Branches
supprimées.
**Fait (2026-11-19) :** plan UWD, dialogue de déchiffrement (écran « arrêté » avec « Reprendre », X caché
pendant le déchiffrement, détail des erreurs repliable) sur `fix/wolf-unpack-dialog-stop`, journal
`docs/journal/2026-11-19-uwd-dialogue.md` ; code, tests et essai dans l'app faits ; **PR #44 fusionnée le 2026-11-19** (`8135ac9`), branche supprimée.
**Restes notés :** accents français en jeu, au `BACKLOG.md` (priorité basse, décision utilisateur 2026-11-19) ; DD V2 à V6 jamais exécutés ; projets d'essai morts retirés de la
bibliothèque le 2026-11-19. Copies
d'essai `../Hoshi2Star-essais/` et préfixe `~/Faugus/jp` supprimés le 2026-11-19 (demande utilisateur).

## Une fin visible, et relire dans le menu (2026-12-25, Claude, session cloud) — plan CV, fusionné, à essayer

- Demande : huit corrections après le second essai de l'utilisateur (il ne voyait pas que son zip était fait). La PR #49 (plan CU) est fusionnée (`37d8a9c`).
- Branche `claude/relaxed-bohr-io4l63`, depuis `37d8a9c`. Journal : `docs/journal/2026-12-25-cli-fin-visible.md`.
- Fait : fin d'export et « rien de nouveau », menu à deux niveaux (`cli/entries.rs`), lignes signalées, noms corrigés, projet retiré, dossier
  introuvable, `linesByType`.
- Contrôles cloud verts : 1022 tests Rust avec `--features cli`, 902 sans, 244 Vitest ; fmt, Clippy (deux versions), typecheck et lint sans erreur.
- **Non vérifié :** vrai modèle, vrai jeu, ouverture d'un vrai gestionnaire de fichiers, Windows, app lancée.
- PR #50 relue (rien de bloquant) et fusionnée le 2026-12-25 (`ffdc7e5`, contenu identique au commit relu `4fd3d1a`). Tests non relancés en local.
- Petit défaut noté : dans `commands/export.rs`, le commentaire de `write_zip` est au-dessus de `zip_content`. Demandé dans le lot GS.
- **Essai par l'utilisateur (2026-12-25)**, CLI recompilé, Ollama, `gemma4:e4b`, copie neuve de `mv_mz/mz` dans `~/Hoshi2Star/Jeux/petit-jeu` : ancien projet
  retiré, « Tout faire » jusqu'au zip (34/34, 0 critique, zip valide), dossier du zip ouvert. 2 lignes signalées, dont « Magician Lynn » : le
  glossaire se contredit (リン = Lynn, 魔法使いリン = Rin the Wizard).
- **Suite :** plan GS, section précédente.

## Corrections du menu et dossier des jeux (2026-12-25, Claude, session cloud) — plan CU, fusionné, à essayer

- Demande : corriger ce que l'utilisateur a rencontré au premier essai du menu (Ollama 0.40.25, `gemma4:e4b`), et ajouter un dossier des jeux.
- Branche `claude/relaxed-bohr-io4l63`, depuis `main` @ `8a603d0`. Journal : `docs/journal/2026-12-25-cli-corrections-et-dossier-jeux.md`.
- Fait : phrase voisine refusée à la réception et redemandée seule (`llm/reception.rs`, app comprise) ; « Corriger les lignes bloquées » ;
  « Quitter » ; `Hoshi2Star/Jeux` (`cli/games.rs`, réglage `games_dir`).
- Contrôles cloud verts : 1015 tests Rust avec `--features cli`, 902 sans, 244 Vitest.
- **Non vérifié :** vrai modèle, vrai jeu, app lancée, Windows.
- PR #49 relue (rien de bloquant) et fusionnée le 2026-12-25 (`37d8a9c`, contenu identique au commit relu `d066731`). Tests non relancés en local.
- Premier essai du menu par l'utilisateur (avant ce lot, Ollama, `gemma4:e4b`, copie de `mv_mz/mz`) : 25 noms et 34/34 lignes traduits,
  arrêt avant le zip sur 1 `context_leak`.
- Second essai (2026-12-25) : ligne bloquée corrigée dans le menu, zip créé et valide, mais l'utilisateur ne l'a pas vu. Suites au plan CV, section
  précédente. Dossier des jeux et traduction neuve pas encore essayés.

## Menu complet de `hoshi2star-cli` (2026-12-24, Claude, session cloud) — plan CM, fusionné, à essayer

- Demande : traduire un jeu entier depuis le menu, sans commande et sans IA. Branche `feat/cli-menu-complet`, depuis `main` @ `de6a482`,
  [KATBlackCoder/Hoshi2Star#48](https://github.com/KATBlackCoder/Hoshi2Star/pull/48), **relue et fusionnée le 2026-12-25** (`4db9adf`), sans point bloquant ; tests du cloud non relancés en local. Journal (contrôles, décisions, limites) : `docs/journal/2026-12-24-cli-menu-complet.md`.
- Fait : langues à l'ouverture, « Réglages » (serveur, modèle), « Tout faire » (`cli/guided.rs`), mode d'emploi en tête de `docs/cli.md`.
- Ajouté ensuite (CM-6 à CM-10) : premier lancement sans Ollama, téléchargement d'un modèle, nombre de lignes au choix, touches
  tapées trop tôt oubliées.
- Contrôles cloud verts : 997 tests Rust avec `--features cli`, 897 sans, 244 Vitest.
- **Non vérifié :** vrai Ollama (dont le téléchargement), vrai jeu, Windows.
- **Prochaine action :** l'utilisateur recompile le CLI et essaie lui-même « Tout faire » avec Ollama sur une copie d'un vrai jeu
  (CL-10). Essai fait sur `mv_mz/mz` ; suites au plan CU, section précédente.

## Marques inventées par le modèle (2026-12-24, Claude, session cloud) — plan MI, fusionné

- **PR relue et fusionnée le 2026-12-24** (`6f4ca14`) : [KATBlackCoder/Hoshi2Star#47](https://github.com/KATBlackCoder/Hoshi2Star/pull/47). Relecture locale du code sans
  point bloquant ; tests du cloud non relancés en local. Contenu fusionné identique au commit relu (`f6db09b`).
- Branche `fix/marques-inventees`, depuis `main` @ `1153ecd`. Journal : `docs/journal/2026-12-24-marques-inventees.md`.
- Fait : `llm/tokenizer.rs::unknown_marks`, règle unique. Réponse refusée puis redemandée, ligne non traduite si tous les essais échouent ;
  erreur QA critique `unknown_placeholder`, qui bloque l'export ; TM protégée ; règle des marques envoyée seulement si le lot en a.
- Contrôles cloud : voir le journal. **Non vérifié :** vrai modèle, app lancée, Windows.
- Projet d'essai CL-10 : la ligne déjà enregistrée avec `⟦ph_N⟧` sera signalée par `qa`, mais pas retraduite seule (`set`).
- **Essai avec `gemma4:e4b` (2026-12-24)**, CLI recompilé : noms, 34 lignes, `qa`, `set`, `export` réussis, aucune marque inventée. Journal :
  `docs/journal/2026-12-24-cl-10-essai-ollama.md`.
- **Défaut restant :** une phrase voisine recopiée (`context_leak`) est acceptée par `translate` (score 100) ; seul `qa` la voit et bloque l'export.
- **Règle utilisateur (2026-12-24) :** l'IA règle, lance et rend des totaux ; elle ne corrige pas les traductions (`docs/cli-ia.md`).
- **Prochaine action :** accord de l'utilisateur pour refuser et redemander ces réponses pendant la traduction ; puis CL-10 sur un vrai jeu.

## Phase 1 fusionnée et essayée (2026-12-24, Claude) — CL-0 à CL-3

- **PR fusionnée le 2026-12-24** (`cb8759f`) : [KATBlackCoder/Hoshi2Star#45](https://github.com/KATBlackCoder/Hoshi2Star/pull/45). Aucune version publiée.
- Branche `feat/cl-phase-1` (encore sur `origin`), partie de `main` @ `05873fd`. Journaux : `docs/journal/2026-12-24-cl-phase-1.md` (écriture),
  `docs/journal/2026-12-24-cl-phase-1-relecture.md` (relecture et fusion).
- Commits : `9be8788` CL-0, `38c265d` CL-1, `78df02c` CL-2, `b0f2a2c`, `6027abd` et `3f1c059` CL-3 ; après relecture, `de4c16f`
  (attente de 60 s si la base est occupée) et `71d91b1` (réglages relus à leur ouverture et avant chaque traduction).
- Gate cloud : `cargo fmt --check` OK, `clippy --all-targets -D warnings` OK, `cargo test` 856 réussis, 0 échec, 12 ignorés, typecheck OK, lint 0 erreur (10 avertissements), Vitest 243 réussis. Aucun test existant de `src-tauri/tests/` modifié.
- **Essai réel (2026-12-24) :** l'utilisateur a compilé et lancé l'app sous Linux et rapporte « Tout marche ». Base vérifiée avant et
  après le premier démarrage en WAL : 3 projets, 89 fichiers, 49 926 segments.
- **Non vérifié :** Windows, et par un test automatique le verrou des quatre commandes liées à la fenêtre
  (`translate_segments`, `translate_all_segments`, `translate_terminology_entries`, `apply_h2s_import`).
- **Limite connue :** ouvrir un jeu garde la base bloquée pendant toute l'extraction ; au-delà de 60 s, une traduction en cours
  peut encore s'arrêter. Vraie solution, pas planifiée : extraire avant d'ouvrir la transaction (`open_project_core`).

## Plan validé (2026-12-24, Claude, session locale) — CL : terminal principal, app simple et facultative

- Plan : `tasks/todo.md`, « Plan — CL ». Journal : `docs/journal/2026-12-24-plan-cli.md`.
- Révision v3 (2026-12-24), direction de l'utilisateur : le terminal devient l'outil principal, soigné et lisible (`--json` pour une IA) ;
  l'app garde textes, glossaire et réglages, et peut s'ouvrir pendant un run. Quatre phases : moteur, CLI, essai réel, app allégée.
- À reconfirmer après l'essai réel : « Traduire tout » et l'export quittent l'écran principal de l'app (CL-D18).
- But précisé par l'utilisateur : il donne le jeu, les langues et Ollama ou RunPod ; l'IA règle et lance (CL-D19) ; modèle en local, sur un pod RunPod ou par API.
- Constats clés [F] : le refus d'exporter un projet incomplet n'existe que dans l'interface (`useAppHandlers.ts`) ; le proxy
  RunPod coupe à 100 s. `tauri-plugin-cli` écarté (lit les arguments dans l'app fenêtrée).
- Copie locale remise à jour sur v0.5.0 le 2026-12-24 (elle avait 66 commits de retard). Un ancien plan d'extraction Wolf (UN),
  jamais commité et remplacé par UWF, reste dans le stash Git local « Avant sync v0.5.0 ».
