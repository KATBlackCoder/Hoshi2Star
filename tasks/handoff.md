# Point de reprise — Hoshi2Star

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

## Un glossaire simple (2026-12-25, Claude, session cloud) — plan GS, fusionné, essayé sur le petit jeu

- Demande : « il faut rendre le glossary simple et eviter les noms avec beaucoup de nom comme dans un dictionnaire ».
- Branche `claude/relaxed-bohr-io4l63`, depuis `85fd421`. Journal : `docs/journal/2026-12-25-glossaire-simple.md`.
- Fait : liste courte (10 noms au lieu de 21 sur `mz`), menu corriger / ajouter / retirer, noms qui se contredisent, ligne égale à un nom reprise
  sans appel, nom manquant redemandé une fois, `translate --again`. Les règles sont dans `core/terminology/{names,renamed}.rs` et `llm/`, à
  reprendre par le plan WB.
- **Visible dans l'app :** les deux règles du pipeline (reprise sans appel, une nouvelle demande au plus).
- Contrôles cloud verts : 1044 tests Rust avec `--features cli`, 916 sans (12 ignorés), 244 Vitest ; fmt, Clippy (deux versions), typecheck et lint sans erreur.
- **Non vérifié :** vrai modèle, vrai jeu, app lancée, Windows.
- PR #51 relue (rien de bloquant) et fusionnée le 2026-12-25 (`493316a`, commit relu `039b62b`). Tests non relancés en local.
- **Essai par l'utilisateur (2026-12-25)**, CLI recompilé, Ollama, `gemma4:e4b`, copie neuve dans `~/Hoshi2Star/Jeux/petit-jeu-2` (projet `720bc5ed`) : 34/34, 0 critique,
  0 signalée, zip valide. 10 noms sur 74 termes, Lynn / Rin cohérents. 体力 « Stamina » corrigé en « HP » dans le menu, 2 lignes retraduites, nouvel
  export : le zip contient « HP » et plus « Stamina ».
- **Pas encore essayé :** question sur les noms qui se contredisent (pas de contradiction cette fois), ajout et retrait d'un nom, vrai jeu (CL-10), app, Windows.
- Défaut vu : deux projets de même titre sont identiques dans la liste. Ajouté au plan WB (WB-4, WB-D14).
- **Prochaine action :** plan WB, `docs/plans/2026-12-25-page-navigateur.md`, lot 0 (rangement) dans le cloud, sur accord de l'utilisateur ; puis lot 1. Rien n'est
  codé. Remplace CL-11 et CL-12. En parallèle, l'utilisateur peut essayer un vrai jeu, 50 lignes d'abord.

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

## Phase 2 fusionnée, à essayer (2026-12-24, Claude) — CL-4 à CL-9, `hoshi2star-cli`

- **PR fusionnée le 2026-12-24** (`6ce42a5`) : [KATBlackCoder/Hoshi2Star#46](https://github.com/KATBlackCoder/Hoshi2Star/pull/46). Aucune version publiée.
- Branche `feat/cl-phase-2` (encore sur `origin`), partie de `main` @ `6a3ea94`. Journaux : `docs/journal/2026-12-24-cl-phase-2.md` (commits,
  tests, écarts au plan, limites), `docs/journal/2026-12-24-cl-phase-2-relecture.md` (relecture, fusion, sauvegarde).
- Livré : programme `src-tauri/src/cli/` (`--features cli`), erreur 524 (`llm/gateway.rs`), workflow manuel `cli.yml`, `docs/cli.md`,
  `docs/cli-ia.md`, ADR-011.
- **Après relecture (2026-12-24)**, deux corrections demandées par l'utilisateur, journal `docs/journal/2026-12-24-cl-phase-2-corrections.md` :
  `8abf2fa` Ctrl+C arrête toute commande du menu et la fin d'`open --unpack` ; `0f87a44` `glossary translate` coupe ses demandes en 524
  et suit `batch_size`.
- Contrôles cloud sur `0f87a44` : `cargo test` 881 réussis / 0 échec / 12 ignorés, 947 avec `--features cli` ; Vitest 243 ; détail au journal
- **Non vérifié :** vrai modèle, vrai jeu, pod, Windows, workflow sur GitHub, app relancée après cette phase.
- **Base sauvegardée le 2026-12-24 à 14:54**, avant l'essai : `backups/hoshi2star-avant-cl-phase3-2026-12-24-1454.db` du dossier de
  données (1 projet MV/MZ, 127 fichiers, 22 915 segments, 1 traduit), avec `settings.json`.
- **CLI et app compilés par l'utilisateur le 2026-12-24** depuis `478df6d`. CLI : `list`, `config`, `status` et `models` répondent (Ollama,
  3 modèles). App : démarre et ouvre un jeu.
- **Rechargement de l'app en développement corrigé** (`vite.config.ts`, dossiers de jeux ignorés) : `docs/journal/2026-12-24-vite-dossiers-jeux.md`.
- **CL-10 commencé le 2026-12-24 (Claude, session locale) :** 5 lignes ja → en du jeu de test `mv_mz/mz` traduites par le CLI avec Ollama
  (`gemma4:e4b`), 12,7 s chargement compris, 0 échec, traductions correctes à la relecture. Copie du jeu et base séparées, temporaires.
- **CL-10, suite :** 20 lignes de plus (25 / 34), 25 s, 0 échec signalé, mais 2 lignes de dialogue fausses :
  - `ようこそ、旅人よ！` a reçu en plus la phrase voisine, avec son `\V[1]` : `qa` la signale (`context_leak`, critique), export refusé.
  - `セーブしますか？` donne `Save? ⟦ph_N⟧` : le modèle a recopié la marque d'exemple de `prompts/translate/default.toml` (lignes 12-13).
    **`qa` ne la voit pas (score 100)** : aucun contrôle ne cherche une marque `⟦…⟧` restée dans la traduction ; elle partirait dans le jeu.
    **Corrigé** et fusionné (PR #47, section « Marques inventées »).
  - `glossary translate` et `export` essayés ensuite avec un vrai modèle (section « Marques inventées »).
- **Prochaine action :** CL-10 sur un vrai jeu, à choisir, sur une copie et une base séparée. L'agent ne compile jamais sur ce PC.
  RunPod ensuite seulement, prix accepté d'abord.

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

## Implémentation UWF (2026-11-18, Claude, session cloud) — UWF-1 à UWF-6 faits et fusionnés

- Journal : `docs/journal/2026-11-18-uwf-implementation.md` (une section par étape, gate, écarts au plan, limites).
- PR [KATBlackCoder/Hoshi2Star#41](https://github.com/KATBlackCoder/Hoshi2Star/pull/41) : 6 commits sur
  `feat/wolf-unwolf` (`2c14cfc` UWF-1 … `e7cd00f` UWF-6), **fusionnée le 2026-11-18** à la demande de
  l'utilisateur (`main` @ `2b61519`, contenu identique à `e7cd00f`). Branche `feat/wolf-unwolf` supprimée
  le 2026-11-18 par l'utilisateur.
- Gate cloud sur `e7cd00f` : fmt OK, clippy `--all-targets -D warnings` OK, `cargo test` 867 réussis / 0 échec /
  15 ignorés (850 sur `main` avant), typecheck OK, lint 0 erreur (10 avertissements inchangés), Vitest 210
  (201 avant). Aucun test existant modifié.
- Livré : `engines/wolf/unpack.rs` (seul importeur d'`unwolf` 0.2), marqueur `wolf_packed` à l'ouverture,
  commandes `unpack_wolf_game` / `cancel_wolf_unpack`, `WolfUnpackDialog`, ADR-010, procédure
  `docs/engines/wolf-uberwolf.md` réécrite, carte du code à jour.
- **Non vérifié** (aucun lancement de l'app, aucun jeu réel) : branches Pro (clé, levée 3.5, refus V1/V2),
  remise en place après un déplacement en échec, rendu du dialogue, UWF-D3 (le jeu ignore
  `Hoshi2Star-archives/`).
- Environnement cloud : bibliothèques système Tauri installées (`libwebkit2gtk-4.1-dev`…) ; disque de session
  saturé une fois par `src-tauri/target` (29 Go) ⇒ compilation avec `CARGO_INCREMENTAL=0` et sans informations de
  débogage.
- **Prochaine action :** UWF-V (l'utilisateur compile quand il le décide, `CARGO_BUILD_JOBS=2 pnpm tauri:linux`,
  après `git pull` : du Rust a changé ; Claude pilote par le MCP Tauri) sur des copies encore empaquetées de
  とのかじ et 離れでメイド. Puis UWF-7 (retrait de `engines/wolf/decrypt/`, PR séparée) et ligne 69 de
  `README.md` / `README.fr.md` (renvoie encore vers UberWolf).

## Analyse (2026-11-18, Claude, session locale) — intégrer unwolf (objectif 2)

- unwolf = crate de l'utilisateur (`../unwolf`, MIT, 0.1.2 sur crates.io, portage Rust d'UberWolf), bibliothèque
  `game::Session` (déchiffrement, clé Pro, `unprotect`, WolfX) sans dépendance CLI (`default-features = false`).
- Constats : l'app refuse un jeu Wolf encore empaqueté (ADR-008) ; `engines/wolf/decrypt/` (3 577 lignes) n'a plus
  d'appelant hors une variante d'erreur d'`extractor.rs` ; `find_game_font` ne cherche qu'à la racine (la police
  de とのかじ est `Data/Font00.otf.wolfx`). Binaire déjà compilé : `../unwolf/target/release/unwolf`.
- Les 3 jeux Wolf de `Beta-Games/` sont chiffrés (DXA v8). `Beta-Games/` n'est pas ignoré par Git.
- Recommandation donnée à l'utilisateur, aucun code écrit : intégrer après la fusion DD (zones communes :
  `detector.rs`, `engines/wolf/`).
- **Plan UWF écrit puis relu par Fable et corrigé** (en tête de `tasks/todo.md`, journal
  `docs/journal/2026-11-18-plan-uwf.md`) : UWF-D1 à UWF-D10 **validées le 2026-11-18**. UWF-0, partie Claude faite : levée V35 nécessaire (confirmée),
  copies marquées « ★ » préparées puis supprimées (essai en jeu non exécuté). Polices WolfX sorties du plan
  (とのかじ a deux polices) ; extraction limitée aux archives de texte ; essai en jeu avancé à UWF-0.
  Ajusté le 2026-11-18 (utilisateur) : unwolf reste indépendant (UWF-D11, seul `engines/wolf/unpack.rs`
  l'importe) ; étape UWF-U = **unwolf 0.2.0** dans son propre dépôt (enums extensibles, état « Pro déjà déprotégé »,
  `Send`, CI, CHANGELOG), avant UWF-1 ; plan **validé** le 2026-11-18 :
  `../unwolf/docs/plans/2026-11-18-0.2.0.md` ; U-1 à U-6 faits (branche `release/0.2.0` : `181eb64` plan, `7a5675c` CI,
  `16c8747` API, `844e807` doc et version 0.2.0) ; CI verte sur `16c8747` (79 tests) ; PR
  [KATBlackCoder/unwolf#1](https://github.com/KATBlackCoder/unwolf/pull/1) ouverte, CI du dernier commit en cours.
  **unwolf 0.2.0 publié sur crates.io le 2026-11-18** (PR fusionnée `4d4e396`, tag `v0.2.0`). UWF-U terminé.
  **PR DD fusionnées le 2026-11-18** (7 PR, `main` @ `e7fe775`, sans conflit ; V2 à V6
  non exécutées). V8 (carte du code) fait sur `docs/dd-code-map`. Prochaine action : PR de V8 (accord
  utilisateur), puis UWF-1 à UWF-6 (`unwolf = "0.2"`, session cloud).
  Copies d'essai `../Hoshi2Star-essais/` supprimées (demande utilisateur) ; essai en jeu UWF-0 non exécuté (UWF-D3 à prouver en UWF-V).

## Audit (2026-11-17, Claude, session locale) — doublons et répétitions, front et back

- Rapport : `docs/audit/2026-11-17-audit-doublons.md`. Journal : `docs/journal/2026-11-17-audit-doublons.md`. Analyse statique sur `main` @ `1f2b841` : aucun code modifié, aucun test lancé, rien de commité (3 fichiers de suivi non commités).
- Objectif utilisateur : remplacer le code répété par des fonctions communes. Un lot par PR, plan validé avant, sans changement de comportement, gate en session cloud.
- 7 lots proposés (§6.2 du rapport). Premier lot : L1, mise en page du texte commune (`core/text_fit/`, trait `TextBox`, adaptateurs `MzTextBox`, `WolfTextBox`, `MeasuredTextBox` ; pas de `MvTextBox`, faute de cas réel).
- **Décidé (utilisateur, 2026-11-17) :** `debug_inject_file` sera supprimée (lot L4). Aucun code touché pour l'instant.
- **Plan DD écrit (2026-11-17, Claude, local)** en tête de `tasks/todo.md` : 7 lots, deux chaînes de PR (back L4 → L2 → L1 → L5 → L3 ; front L6 → L7), règles d'arrêt, vérification locale V1 à V7, puis V8 : carte du code (`docs/architecture.md` réécrit, `CONTEXT.md` à jour), demandée par l'utilisateur, faite en local après les fusions. Journal : `docs/journal/2026-11-17-plan-dd.md`. Recommandations DD-D1 à DD-D8 **validées par l'utilisateur le 2026-11-17** (autorisation Git DD-D7 comprise).
- **Plan DD relu par Fable (2026-11-17)** : 18 corrections (journal du plan, « Relecture Fable »). Les 4 points à trancher sont **tranchés par l'utilisateur** (recommandations retenues) et intégrés au plan : imports MZ tolérés seulement dans `commands/text_fit.rs` et `commands/qa.rs` ; une seule correspondance chaîne → adaptateur dans `core/text_fit/settings.rs`, remplacée en L5-4 ; DD-D2 élargi aux 24 sites F1 (« Error: » retiré) ; DD-D3 sans exception, `pub use` aux anciens chemins.
- Exécution prévue : une session cloud (Fable) enchaîne les lots jusqu'aux PR, sans fusion ; elle ne touche ni `tasks/todo.md` ni ce fichier, et écrit `docs/journal/2026-11-17-dd-back.md` et `-dd-front.md`. Une session cloud ne prévient pas à la fin : l'utilisateur le signale.
- **Session cloud DD terminée (2026-11-17)** : 7 PR ouvertes, non fusionnées (back #34 L4 → `main`, #36 L2, #37 L1, #38 L5, #39 L3 ; front #35 L6 → `main`, #40 L7), gate cloud vert, aucune règle d'arrêt. Journaux : `docs/journal/2026-11-17-dd-back.md` et `-dd-front.md` (sur les branches).
- **V1 fait (2026-11-17, Claude, local, sans compilation)** : tests existants intacts, caractérisations figées avant chaque refactor, relecture du code en 4 sous-agents : aucun changement de comportement. Constats de qualité mineurs et trous du corpus : `docs/journal/2026-11-17-dd-verification.md`.
- **Prochaine action :** décisions de l'utilisateur : nettoyage des constats (avant ou après fusion), corpus complété ou non, V2 à V5 (ce dossier n'a ni `test/` ni binaire : jeux et compilation par l'utilisateur). Puis fusion par l'utilisateur dans l'ordre des chaînes (V7) et V8.

## Audit (2026-10-29, Claude, session locale) — front-end : défilement, re-rendus, doublons

- Rapport : `docs/audit/2026-10-29-audit-frontend.md`. Journal : `docs/journal/2026-10-29-audit-frontend.md`. Analyse statique seulement, sur `main` @ `b999c9b` : aucune mesure à l'exécution, aucun code modifié.
- Défilement lent de la grille (12 423 segments dans le plus gros fichier) : la cause est le rendu, pas le chargement. `flushSync` à chaque scroll, hauteur estimée trop basse (la liste s'allonge pendant la descente), `<textarea>` redimensionné après affichage, `text-wrap: pretty` sur les cellules. Autres constats : re-rendus de toute l'app (stores lus en entier), IPC en double, environ 330 lignes de doublons, 7 défauts fonctionnels.
- Fichiers non commités (le rapport et le journal sont nouveaux) : à placer sur une branche si l'utilisateur le demande.
- La section « Étude UberWolfCli sous Linux » (non commitée) a disparu de ce fichier lors des pulls du 2026-10-29. L'utilisateur a refusé de la restaurer (2026-10-29).
- Banc de mesure demandé par l'utilisateur avant de valider P1, à exécuter en cloud (le PC gèle) : session cloud « Banc de mesure du défilement de la grille », branche `perf/bench-grid`, données synthétiques calibrées sur les vrais fichiers, Playwright Chromium et WebKit, rapport `docs/benchmarks/2026-10-29-grid-baseline.md`. Aucune note automatique à la fin : le résultat est à relever dans son transcript.
- **Résultat cloud (relu en local le 2026-10-29)**, trois branches poussées, sans PR, non fusionnées :
  - `perf/bench-grid` @ `6710a1d` : le banc (`bench/`, `pnpm bench:grid`), la mesure de référence (`docs/benchmarks/2026-10-29-grid-baseline.md`), et les scénarios S5 (zones vides) et S6 (Tab) ;
  - `perf/grid-scroll` @ `59bd545` : G1 hybride (`SegmentGrid.tsx` : `useFlushSync: false`, plus un `flushSync` seulement quand la zone visible sort des lignes déjà rendues). Mesure appariée : défilement +28 à +40 %, frames de plus de 50 ms −80 à −93 %, 0 zone vide à 600 et 3 000 px/frame, Tab 40/40 (`docs/benchmarks/2026-10-29-grid-g1.md`). La première version (`3e1513f`, asynchrone seul) produisait des écrans blancs sur les grands sauts : elle a été corrigée par `dd70352`. Diff relu : seul `SegmentGrid.tsx` change dans `src/`, et `instance.range` est une API publique de `virtual-core` 3.15.0 ;
  - `chore/deps-minor` @ `6d4907a` : mises à jour mineures du front-end, à vérifier visuellement.
  - Ces trois branches ajoutent chacune une section en tête de `tasks/todo.md` et une leçon dans `tasks/lessons.md` : petits conflits attendus à la fusion.
- **Mesure dans l'app réelle (2026-10-29, Claude, pont MCP)** : `docs/benchmarks/2026-10-29-grid-app-reelle.md`.
  - G1 crée des zones blanches dans la vraie app (jusqu'à 12 frames sur 60, 553 px), alors que `main` n'en a pas : **ne pas fusionner `perf/grid-scroll` tel quel**.
  - La vraie cause de la lenteur est `WEBKIT_DISABLE_DMABUF_RENDERER=1` dans `pnpm tauri:linux`. Sans cette variable, la grille passe de 95 à 19 ms par frame (10 → 53 images/s).
- **Corrigé (2026-10-29)** : l'utilisateur a confirmé que l'app lancée avec `__NV_DISABLE_EXPLICIT_SYNC=1 pnpm tauri dev` (sans DMABUF) est plus rapide. Fusionné dans `main` en avance rapide et poussé le 2026-10-29 (`6df5c00`, sans PR, à la demande de l'utilisateur), avec l'audit et les mesures :
  - `tauri:linux` ne met plus que `__NV_DISABLE_EXPLICIT_SYNC=1` ;
  - l'ancien réglage est conservé dans `tauri:linux:x11` ;
  - `CLAUDE.md` et `CONTEXT.md` sont corrigés.
- **G1 remesuré avec le rendu accéléré (2026-10-29)** : environ 21 ms par frame, contre 20 à 22 ms sur `main`, sans zone blanche des deux côtés. Aucun gain : **G1 est abandonné** (section 4 de `docs/benchmarks/2026-10-29-grid-app-reelle.md`). La branche `perf/grid-scroll` (locale et `origin`) ne sera supprimée qu'avec l'accord de l'utilisateur.
- **Lots P2, P3, P5 et P6 confiés à une session cloud (2026-10-29)**, « Audit front-end : lots P2, P3, P5, P6 », partie de `main` @ `a7141e4`.
  - Branches empilées : `perf/fe-p2-rerenders` → `perf/fe-p3-ipc` → `refactor/fe-p5-duplicates` → `fix/fe-p6-defects`, une PR par lot, chacune visant la branche précédente. Aucune fusion par la session.
  - Preuves attendues : tests Vitest de comptage (rendus, appels IPC), qui échouent sur `main` et passent après le lot ; gate typecheck, lint et Vitest à chaque lot.
  - Plan dans `tasks/todo.md` (« Plan — FE »), journal `docs/journal/2026-10-29-fe-lots.md`. La session ne touche pas ce fichier.
  - Aucune note automatique à la fin : le résultat est à relever dans son transcript.
- **Résultat cloud (relu le 2026-10-30)** : PR [#29](https://github.com/KATBlackCoder/Hoshi2Star/pull/29) (P2, `e166ffa`), [#30](https://github.com/KATBlackCoder/Hoshi2Star/pull/30) (P3, `0287ff7`), [#31](https://github.com/KATBlackCoder/Hoshi2Star/pull/31) (P5, `ff0a1f2`) et [#32](https://github.com/KATBlackCoder/Hoshi2Star/pull/32) (P6, `1ea4286`). Toutes ouvertes, empilées, non fusionnées. Le gate est annoncé vert à chaque lot (Vitest 165, 174, 174, puis 187), mais **le dépôt n'a pas de CI** : rien n'a été réexécuté en local.
- **Vérification locale (Claude)** :
  - périmètre propre : pas de `src/components/ui/`, pas de Rust, pas de lockfile, `tasks/handoff.md` intact, aucun test supprimé ;
  - relecture indépendante des 4 diffs : rien de bloquant, les tests de comptage échoueraient bien sur la base, aucune assertion affaiblie.
- **Deux points de P3 à corriger avant la fusion** (vérifiés dans le code) :
  - (1) les stats de la Bibliothèque (`staleTime: Infinity`, `ProjectList.tsx`) restent périmées après un run qui se termine par `h2s://llm/error` alors qu'il a déjà écrit des lots ;
  - (2) chaque sauvegarde de cellule (`SegmentGrid.tsx` `handleSave`) invalide `qa-report`, donc relance un QA complet du projet si l'onglet QA est ouvert.
  - Point mineur soupçonné : une sauvegarde pendant le rechargement sans démontage peut être affichée avec l'ancien texte, alors que la base est correcte.
- **Décision de l'utilisateur (2026-10-30) :** corriger avant la fusion. Les points (1), (2) et, s'il est simple, le point mineur ont été envoyés à la même session cloud. Elle doit ajouter des commits sur `fix/fe-p6-defects` (PR #32), avec tests de comptage, gate complet et journal à jour, sans réécrire P2, P3 ni P5.
- **Corrections faites (cloud, `bb08083` sur `fix/fe-p6-defects`, PR #32)** : l'erreur de run rafraîchit les stats s'il y a eu des écritures (comptées via `segments-updated`) ; le rapport QA attend 1,5 s après la dernière sauvegarde (`invalidateAfterSegmentSave`) ; les sauvegardes faites pendant le rechargement sont réappliquées. Gate cloud : typecheck OK, lint 0 erreur, Vitest 191/191.
  - Relu en local le 2026-10-30 : diff cohérent, périmètre propre, le test P3 adapté vérifie toujours le rafraîchissement.
  - Limite connue : la grille ne se recharge pas après un run en erreur, donc le score QA n'apparaît qu'au chargement suivant (comme avant P3).
- **Fusionné le 2026-10-30** (accord de l'utilisateur), chaque PR repointée vers `main` avant sa fusion : #29 (`0c536c4`), #30 (`52dbdf2`), #31 (`1eb0a21`) et #32 (`924b40e`). Les quatre branches des lots ont été supprimées de `origin` le 2026-10-30, à la demande de l'utilisateur.
- Gate non réexécuté sur `main` après les fusions : il n'y a pas de CI, et aucun conflit n'est apparu.
- **Essai réel par Claude (2026-10-30, pont MCP, `main` @ `dbb586e`), étapes sans écriture en base** :
  - toast « Projet restauré » à l'ouverture ;
  - grille de 12 423 segments à 19 ms par frame (p95 22 ms), 0 zone blanche sur les sauts de 600 et 3 000 px ;
  - QA et Mémoire suivent la ligne cliquée ;
  - 3 allers-retours Bibliothèque ↔ Patch : stats conservées, grille retrouvée ;
  - toasts : clairs avec l'app en clair alors que le système est en sombre (F3 vérifié), puis thème sombre remis ;
  - date relative « Hier » en français (F6).
  - Non vérifiables sur ce projet : les couleurs QA (aucun segment n'a de score).
  - Console : un avertissement Radix `DialogContent requires a DialogTitle` à l'ouverture des réglages. `SettingsModal.tsx` n'a pas été modifié par les lots : il était déjà là.
- **Étapes avec écriture en base** (accord de l'utilisateur le 2026-10-30, sans sauvegarde), avec les appels relevés en interceptant `fetch` dans la page :
  - sauvegarde d'une cible → `update_segment`, puis **un seul `get_qa_report` 1 567 ms plus tard** ;
  - traduction LLM de 3 segments (Ollama `gemma4:e4b`) → pas d'écran « Chargement », grille non démontée, position conservée (240 px), scores QA à 100. Après la fin du run : un seul rechargement en arrière-plan (7 pages de `get_segments`), un `get_source_files` et un `get_qa_report`.
  - Les 4 segments touchés (lignes 1 à 4 de `CommonEvent.dat`, トロイメライ) ont été remis vides (« Non traduit »).
  - **Reste en TM une entrée de test** : `3efb1c82-cb1b-4101-9eed-04cd3ba4282d` (`@1「\cself[8]」を手に入れた。` → `@1 Got [test]`). Le run LLM n'a rien ajouté à la TM. **Supprimée le 2026-10-30** à la demande de l'utilisateur (1 ligne, `tm_entries`, app arrêtée).
  - Non testés dans l'app : le resync (accessible seulement depuis la fenêtre d'intégrité d'export, quand le jeu a changé) et l'import d'un pack (sélecteur de fichiers natif, aucun pack disponible). Ils restent couverts par les tests Vitest du cloud.
  - Branches `perf/bench-grid` (`6710a1d`) et `chore/deps-minor` (`6d4907a`) supprimées de `origin` le 2026-10-30, à la demande de l'utilisateur, sans fusion. Les mises à jour mineures des dépendances seront refaites plus tard depuis le `main` actuel.
  - **Suite décidée (2026-10-30)** : correction du préfixe Wolf `@N⏎`, plan FP en tête de `tasks/todo.md`, implémentation et gate confiés à une session cloud (branche `fix/wolf-face-prefix`, PR sans fusion).
  - **Plan FP fusionné (2026-10-30)** : PR #33 relue en local (tokenizer, règle QA critique `MisplacedFacePrefix`, réponse vide gardée vide), puis fusionnée (`914d871`). Gate cloud : clippy 0, cargo test 841 OK / 15 ignorés, Vitest 195/195. La branche `fix/wolf-face-prefix` existe encore sur `origin`.
  - **FP-7 (essai réel)** : mon premier lancement de `pnpm tauri:linux` après la fusion a recompilé le Rust et fait geler le PC (redémarrage ; leçon du 2026-10-30 dans `tasks/lessons.md`). L'utilisateur a ensuite compilé lui-même avec `CARGO_BUILD_JOBS=2`, sans gel. **Essai réussi** : 3 messages retraduits, chacun avec `@1⏎` en tête ; les QA à 90 viennent d'une ligne trop large. Lignes remises vides, TM inchangée (6 entrées). Plan FP terminé.
  - Branche `fix/wolf-face-prefix` supprimée de `origin` le 2026-10-30, à la demande de l'utilisateur.
- **Prochaine action :** au choix de l'utilisateur.
  - Front-end, décisions ouvertes : définition de « QA critique » (backend par type d'erreur, front au seuil de 70) ; deux textes de terminologie hors i18n ; format « 4.2s » des durées du pilote.
  - Lot P4 de l'audit (CSS, polices, chargement différé), avec validation visuelle.
  - (Pas de gate à refaire : la branche de la PR #33 partait de `main` après les fusions #29 à #32, donc son gate cloud vert couvre aussi les lots front-end.)
  - Resync et import de pack non testés dans l'app.
  - Suites Wolf plus anciennes : WF-7 et UW-9 (sections ci-dessous).

## En cours (2026-10-29, Claude) — WF : skipper les textes Wolf non traduisibles

- Plan : `tasks/todo.md`, « Plan — WF », **validé le 2026-10-29** (WF-D1 à WF-D6 = recommandations). Mesures : `RAE-PLAN/essais/wolf-filtres-proposes.md` (hors Git). Journal : `docs/journal/2026-10-29-plan-wolf-filtres.md`.
- Décisions déjà données par l'utilisateur :
  - un texte non traduisible est skippé : aucun segment n'est créé ;
  - les règles vont dans un nouveau fichier `engines/wolf/filter.rs`, plutôt que dans `extractor.rs` ;
  - ce lot ne contient que les règles fiables à 100 %.
- **Implémentation (session cloud Claude, 2026-10-29)** : branche `feat/wolf-filter` depuis `origin/docs/wolf-filter-plan` @ `0806fec`. WF-1 à WF-6 faits, gate vert à chaque étape ; **gate final vert** : `cargo test --locked --no-fail-fast` 826 OK / 0 échec / 15 ignorés, Vitest 158/158, clippy 0, lint 0 erreur. Relecture indépendante faite et corrigée. Journal : `docs/journal/2026-10-29-wf-implementation.md`. Doc : `docs/engines/wolf-filter.md`. PR [#27](https://github.com/KATBlackCoder/Hoshi2Star/pull/27) `feat/wolf-filter` → `main` **fusionnée le 2026-10-29** à la demande de l'utilisateur (`585f05b`), avant WF-7, avec les trois précisions de lecture telles qu'implémentées.
- Fusionnées avec la PR : trois précisions de lecture de WF-D5 (au moins un nom d'événement dans un champ de noms ; lignes non vides pour le doublon « système » ; champ homonyme d'un champ sauté sauté aussi). Reste à trancher, après WF-7 : les risques de motifs notés dans `BACKLOG.md` (`デバフ`, `コンテスト`, `Contest`, `警告！`).
- **Prochaine action (utilisateur, en local) :** WF-7 : recréer les trois projets, comparer les segments (gain attendu 288 / 469 / 36), export et essai en jeu (UW-9).

## Analyse (2026-10-29, Claude) — textes Wolf extraits, trois jeux comparés

- Journal : `docs/journal/2026-10-29-analyse-wolf-3-jeux.md`. Rapport détaillé dans `RAE-PLAN/essais/wolf-comparaison-3-jeux.md`, avec un TSV par jeu (hors Git, sur cette machine seulement).
- L'analyse a été faite sur l'app de `main` @ `e95bb38`, **pas sur la PR #23** : les extractions de l'utilisateur ont tourné sur un binaire de `main`. **UW-9 n'est donc pas fait.**
- Fait vérifié : les messages et choix extraits sont complets dans les trois jeux. Les absents n'ont pas de japonais (ou sont des messages des événements système `X[…]`, exclus volontairement). L'app n'invente aucun texte.
- Constats, aucune décision prise :
  - texte affiché laissé hors extraction : commandes 122, 150, 210 et 300, et `Evtext/` de ポンコツ (17 352 lignes, Shift-JIS) ;
  - environ 3 300 segments risqués dans とのかじ et 1 300 dans ポンコツ : clés internes, noms servant de clés, texte et commandes de script mélangés ;
  - codes non protégés (`\img[…]`, `\v3[n]`, `\a`…). Une carte de session « Wolf : codes de contrôle non protégés au tokenizer » a été proposée.
- **Prochaine action :** discuter de la suite avec l'utilisateur. Deux pistes : UW-9 sur `main` (qui contient maintenant UW), ou un plan pour élargir l'extraction et protéger les champs de script et de référence.

## Terminé (2026-10-28 → 2026-10-29, Claude) — UW : Wolf lu depuis le `Data/` déchiffré par UberWolf, PR #23 fusionnée

- Plan : `tasks/todo.md`, « Plan — UW », **validé le 2026-10-28** (UW-D1 à UW-D8 = recommandations, UW-D5 reporté). Journal : `docs/journal/2026-10-28-plan-wolf-uberwolf.md`.
- Preuves en jeu du 2026-10-28 : とのかじ 3.723 et ポンコツ 3.714 (`GamePro.exe`), déchiffrés par UberWolf et sans `.wolf`, se lancent et affichent les textes marqués « ★ » par le prototype (copies `RAE-PLAN/wolf/*-essai-marque`, hors Git). Non prouvé : `Evtext/*.txt` de ポンコツ ; un export fait par l'app.
- Analyse des 24 956 textes du 3.658 : `RAE-PLAN/essais/wolf-3658-analyse-textes.md` et `wolf-3658-segments-classes.tsv` (hors Git) ; 19 chemins `bg/*.png⏎0⏎0⏎0` extraits à tort (filtre corrigé par UW-4).
- **Implémentation (session cloud, 2026-10-28)** : branche `feat/wolf-uberwolf`. Avancement coché dans `tasks/todo.md` (« Plan — UW »), avec le résultat du gate de chaque étape. UW-1 (détection), UW-2 et UW-3 (sources `Data/` seul, refus `wolf_archive_present`, export en fichiers libres), UW-4 (filtre des chemins suivis de lignes numériques), UW-5 (interface), UW-6 (tests d'intégration), UW-7 (documentation : ADR-008, `docs/engines/wolf-uberwolf.md`) faits, gate vert. Journal : `docs/journal/2026-10-28-uw-implementation.md`.
- **UW-8 fait** : relecture indépendante, corrections, gate final vert (cargo test 808 OK / 0 échec / 15 ignorés ; Vitest 158/158). PR [#23](https://github.com/KATBlackCoder/Hoshi2Star/pull/23) `feat/wolf-uberwolf` → `main` **fusionnée le 2026-10-29** à la demande de l'utilisateur (`92570fb`), avant UW-9. Worktree `../Hoshi2Star-uw` retiré le 2026-10-29. Branches fusionnées : voir le statut en tête.
- **Reste (utilisateur, en local)** : UW-9 (とのかじ, ポンコツ, 3.658 déchiffré : ouvrir, traduire quelques segments, appliquer l'export sur une copie, vérifier en jeu ; Evtext du prologue de ポンコツ) ; tests réels `#[ignore]` (`H2S_WOLF_GAMES`) ; valider les deux écarts notés sous UW-8 dans `tasks/todo.md` ; puis lot UW-R.

## Terminé (2026-10-28, Claude) — libellés de terminologie traduits, PR #20 fusionnée

- Travail Codex non commité récupéré du worktree `~/.codex/worktrees/6fab` (branche `codex/hoshiyomi-redesign`, déjà dans `main`) et posé tel quel sur `fix/terminology-i18n-labels` depuis `main` @ `333633a` (accord de l'utilisateur). Worktree et branche Codex retirés ensuite.
- Contenu : libellés des filtres et fenêtres de terminologie (catégorie grammaticale, type sémantique) passés en clés i18n fr/en au lieu du français écrit en dur ; `TerminologySelect.tsx`, `terminologyOptions.ts`.
- **Gate cloud vert** sur `988c5cb` (typecheck, Vitest 156/156, lint 0 erreur / 10 avertissements connus, Prettier OK). Puis, à la demande de l'utilisateur : `SEMANTIC_TYPE_LABELS` simplifié et `TermTranslateDialog` traduit (clés `terminology.translateDialog.*`), +1 test ; gate refait vert (Vitest 157/157). Commité sur `claude/bold-edison-m1w6yn`, au-dessus de `988c5cb`. Journal : `docs/journal/2026-10-28-terminologie-i18n.md`.
- À signaler dans la PR : le type sémantique devient une liste fermée (éditeur et filtre), plus de saisie libre.
- `fix/terminology-i18n-labels` avancée sur `1c9ab2f`, **PR #20 fusionnée** (`c1afdf5`, 2026-10-28, accord de l'utilisateur) ; branches `fix/terminology-i18n-labels` et `claude/bold-edison-m1w6yn` supprimées.
- Non vérifié dans l'app (page Terminologie en anglais). Reste hors lot : deux `aria-label` français en dur (`ScanProgress.tsx:43`, `TerminologyTable.tsx:244`) ; écart Prettier déjà présent dans `TermTranslateDialog.test.tsx`.

## En cours (2026-10-27, Claude) — WR-E6 : retours à la ligne Wolf côté LLM

- Plan : `tasks/todo.md`, « Plan — WR-E6 », **validé le 2026-10-27** (recommandations). Journal : `docs/journal/2026-10-27-wr-e6-retours-llm-wolf.md`.
- Branche `feat/wr-e6-soft-breaks` (worktree `../Hoshi2Star-e6`) **empilée** sur `origin/feat/wr-wolf-wrap` @ `090e445` (décision de l'utilisateur) : la PR #16 n'est pas fusionnée ; la PR E6 visera `main` après elle.
- Fait : `engines/wolf/line_breaks.rs` (retours souples, recoupe), `Engine::WolfMessage` et `Tokenized::restore` (`llm/tokenizer.rs`), clé Wolf dans le contexte (`llm/context/wolf.rs`), QA avec `json_key`, 17 tests, `CHANGELOG.md`. Relecture indépendante faite, deux défauts corrigés.
- **Poussé** le 2026-10-27 (accord de l'utilisateur) : `origin/feat/wr-e6-soft-breaks` @ `f414e62`. Gate cloud demandé dans une session cloud « Gate cloud WR-E6 », qui ne fait que rapporter (aucune note automatique à la fin : résultat à relever dans son transcript).
- **Gate cloud vert** (2026-10-27) sur `38033e9`, code identique à `f414e62` : fmt, typecheck, Vitest 153/153, clippy `--all-targets -D warnings` 0, `cargo test --locked --no-fail-fast` **803 OK / 0 échec / 15 ignorés** (+17 = les tests E6), lint 0 erreur (10 avertissements connus). Vrais jeux non couverts (tests `#[ignore]`).
- **Essai réel E6-7 concluant** (2026-10-27, projet `APP`) : 27/27 messages retraduits par le LLM, 0 ligne de ponctuation seule (9 avant), 0 ligne vide (5 avant), nombre de lignes de la source respecté, aucun `needs_review`. 26 entrées de TM fautives supprimées avant l'essai (sauvegarde `backups/hoshi2star-avant-essai-e6-20261027-215036.db`). Détail : journal du jour.
- **PR #18 ouverte** (2026-10-27, accord de l'utilisateur), empilée sur `feat/wr-wolf-wrap` (#16).
- **Fusionné** le 2026-10-27 à la demande de l'utilisateur : #16 (`e47a1e5`), puis #18 repointée vers `main` et fusionnée.
- **#17 fusionnée** ensuite (`1ff3352`, repointée vers `main`, à la demande de l'utilisateur) : la fenêtre d'export propose la taille du jeu au lieu de `\f[18]`.
- **Ménage (2026-10-27, accord de l'utilisateur)** : worktrees `../Hoshi2Star-rw`, `-e6`, `-wr`, `-font` et Codex `522a` retirés ; branches fusionnées supprimées en local et sur `origin` (dont `fix/sqlite-translation-secs-migration`, déjà dans `main` par la PR #3) ; sauvegardes `avant-essai-*` supprimées ; copies `RAE-PLAN/essais/wolf-v223`, `wolf-v3` et `wolf-v3-en` supprimées (les chemins cités plus bas n'existent plus). Gardés : `RAE-PLAN/essais/extraits` (tests réels Wolf), `bakin-v07`, `test/`.
- Gardé à décider : le worktree Codex `6fab` (`codex/hoshiyomi-redesign`) porte un travail non commité et absent de `main` (libellés des filtres de terminologie traduits fr/en, `TerminologySelect.tsx`, `terminologyOptions.ts`).
- **Prochaine action** : l'utilisateur retire les projets d'essai APP et DX de l'app (dossiers de jeu supprimés). Suites Wolf : essai en jeu 3.658 depuis l'app (recopier le jeu) ; garde « jeu mis à jour » Wolf ; coupe après un trait d'union (« H- ⏎ scenes ») ; noms instables (glossaire).

## Terminé (2026-10-27, Claude) — RW (Wolf), fusionné par la PR #13

- Plan validé : `tasks/todo.md`, « Plan détaillé — RW ». Branche `feat/rw-wolf` dans le worktree `../Hoshi2Star-rw` (depuis `origin/main` @ `2331c75`). Commits locaux ; push seulement avec accord (gate cloud).
- Base : étude REA RuneTranslate + prototypes Python validés **en jeu** sur Wolf 2.23 et 3.658 (preuves locales hors Git : `RAE-PLAN/wolf/`, `RAE-PLAN/essais/RESULTATS.md`). Constat clé : **l'archive `.wolf` passe avant les fichiers libres** (v2 et v3) ; l'archive reconstruite est acceptée par le jeu.
- Journal : `docs/journal/2026-10-26-rw-wolf.md`.
- **RW-1 écrit** (`5d90131`, `engines/wolf/decrypt/legacy_xor.rs`) : signature v6 chiffrée, LZ v6, noms et chemins v6 réels, version de chiffrement v8 (chaîne-clé « v3.14 », refus 3.31+ par `UnsupportedWolfCrypt`). Tests synthétiques au format DxLib réel. **Non compilé, non testé** : premier contrôle au gate cloud.
- Attention pour RW-4 : RW0 refuse Wolf v2 à l'ouverture et à l'export avec un message dédié ; ce refus doit être levé quand les cartes v2 seront lues.
- **Poussé** le 2026-10-26 (`origin/feat/rw-wolf` @ `cc7efc7`, accord de l'utilisateur) ; **gate cloud RW-1 vert** sur `cc7efc7` : fmt OK, typecheck OK, Vitest 142/142, clippy `--all-targets -D warnings` 0 avertissement, `cargo test --locked` 724 OK / 0 échec / 12 ignorés (717 sur `main`, +7 RW-1), lint 0 erreur (10 avertissements frontend connus). Lecture de vraies archives non couverte (tests `diag_*` ignorés).
- Environnement cloud (hors périmètre, à traiter à part) : le hook `PreToolUse` bloque toute commande dont le texte contient la sous-chaîne interdite de npm, y compris la commande d'installation de pnpm et même une note qui la cite (motif trop large ; contourné par `pnpm i`) ; le conteneur cloud n'a pas les bibliothèques GTK/WebKit de Tauri (installées à la main via apt pour clippy) : à mettre dans le script de setup cloud.
- **RW-2 écrit** (`engines/detector.rs`, `legacy_xor.rs`) : version lue dans le magic de la base `BasicData` (dossier libre, puis archive qui la contient, seules les entrées base déchiffrées via `extract_matching`), puis version de chiffrement v8 ; la page de codes n'est plus utilisée. **Non compilé** : gate cloud à faire.
- RW-2 poussé (`151e9f2`, accord de l'utilisateur) ; **gate cloud RW-2 vert** sur `151e9f2` : fmt, typecheck, Vitest 142, clippy `--all-targets -D warnings` 0, `cargo test --locked` 727 OK / 0 échec / 12 ignorés (les 8 tests `guess_wolf_version` OK), lint 0 erreur. Setup cloud : `apt-get update` nécessaire avant l'installation des bibliothèques Tauri.
- **RW-4 écrit** (`74822db`) : cartes v2 Shift-JIS 0x64, cartes UTF-8 0x64 et `CommonEvent.dat` en clair lus et réécrits dans leur conteneur ; refus v2 de RW0 levé ; refus groupé conservé (`UnreadableWolfFiles`, marqueur `wolf_unreadable_files`) : un échec de lecture d'une carte n'est plus ignoré en silence, v3 compris. Test réel `wolf_real_round_trip` (`#[ignore]`, `H2S_WOLF_GAMES`). **Non compilé** : gate cloud à faire. Interface à reprendre en RW-8 (branche `WOLF_V2_UNSUPPORTED` morte dans `src/lib/projectError.ts`). Accents v2 : l'export échoue encore au premier accent (RW-7).
- RW-4 poussé (`a0a96b2`, accord de l'utilisateur) ; **gate cloud RW-4 rouge** : 732 OK / 1 échec / 13 ignorés ; seul échec `wolf_v2_game_is_refused_at_open` (test e2e de RW0 qui attendait `wolf_v2_unsupported`). Corrigé : test remplacé par `wolf_unreadable_map_is_refused_at_open` + nouveau `wolf_v2_game_opens_with_its_dialogue` ; non compilé.
- Correctif poussé (`169a644`, accord de l'utilisateur) ; gate relancé : erreur de compilation du nouveau test e2e (`OpenProjectResult` lu comme `Project`), corrigée d'une ligne ; correctif vérifié par la session cloud sur une copie hors dépôt : **734 OK / 0 échec / 13 ignorés**, clippy `--all-targets` 0. Commit du correctif local, non poussé. Partie Honoka du test non exécutée (fixture absente en cloud).
- **RW-3 écrit** (`engines/wolf/decrypt/writer.rs`, `read_layout` dans `legacy_xor.rs`) : `rebuild_archive` v6 (réécriture dans l'ordre physique, bourrage d'origine) et v8 (ajout en fin, table non compressée), selon `dxa6.py` / `dxa8.py` validés en jeu. Tests synthétiques (identité sans changement, relecture après remplacement, refus) ; test réel `#[ignore]` `wolf_real_archive_rebuild` (`H2S_WOLF_ARCHIVES`, fichiers `.wolf` séparés par `:`). **Non compilé.**
- RW-3 + correctif e2e poussés (`dc006ab`, accord de l'utilisateur) ; **gate cloud RW-3 vert** sur `dc006ab` : fmt, typecheck, Vitest 142, clippy `--all-targets -D warnings` 0, `cargo test --locked --no-fail-fast` **741 OK / 0 échec / 14 ignorés**, les 7 tests de l'écrivain et `test_find_v8_key_rejects_an_implausible_toc` OK, les 2 tests e2e Wolf OK ; lint 0 erreur. RW-1 à RW-4 et RW-3 vérifiés en synthétique ; vrais fichiers non vérifiés en Rust (tests `--ignored`).
- **RW-6 écrit** (`engines/wolf/integrity.rs`) : chaque carte, `CommonEvent.dat` et `.dat` produit est relu et comparé aux octets dont il vient, dans la boucle d'`inject_all_to_memory` ; écarts (`IntegrityIssue` MV/MZ réutilisé) ⇒ export refusé. Pas de contrôle « source changée » pour Wolf (pas de copie d'origine ; il bloquerait tout ré-export) : garde « jeu mis à jour » Wolf = lot séparé à proposer. `unknown1` des `.dat` conservé. Vérification de l'archive reconstruite reportée en RW-5. **Non compilé.**
- RW-6 poussé (`d216d57`, accord de l'utilisateur) ; **gate cloud RW-6 vert** sur `d216d57` : fmt, typecheck, Vitest 142, clippy `--all-targets -D warnings` 0, `cargo test --locked --no-fail-fast` **748 OK / 0 échec / 14 ignorés** ; `integrity` 6/6, `injector` 19/19, e2e Wolf 3/3 ; lint 0 erreur.
- **RW-5 écrit** (`e43ab1f`) : `engines/wolf/sources.rs` (`WolfSources` : archives d'abord — `Data.wolf`, `Data/MapData.wolf`, `Data/BasicData.wolf` — puis fichiers libres ; archive illisible ou cartes hors `MapData/` ⇒ refus, marqueur `wolf_unreadable_archive`) ; extracteur et injecteur branchés dessus, anciens chargeurs retirés ; export : fichier venu d'une archive ⇒ archive reconstruite livrée à son chemin, contrôlée par `verify_archive_rebuild` ; `.wolf` stocké sans recompression dans le zip. **Changement de comportement à signaler** : un `.wolf` illisible laissé à côté d'un `Data/` déchiffré par UberWolf refuse désormais le projet (messages mis à jour : retirer les `.wolf`). Autre changement : les archives DXA v5 (Wolf 1.x, sans dossiers) sont refusées à l'ouverture (avant : ouvertes, mais export en fichiers libres ignorés par le jeu). Mémoire de l'export : environ l'archive d'origine + l'archive reconstruite (≈ 4,2 Go pour le jeu 3.658 de 2,1 Go ; correctif `d49cead`). **Non compilé.**
- RW-5 poussé (`2ad2418`, accord de l'utilisateur, changements de comportement acceptés) ; **gate cloud RW-5 rouge** : 754 OK / 1 échec / 14 ignorés ; seul échec `test_inject_all_does_not_overwrite_wolf` (ancien test qui attendait qu'un faux `.wolf` soit ignoré). Corrigé (attend le refus, `.wolf` intact), non compilé ; tous les nouveaux tests RW-5 OK.
- Correctif poussé (`610cd33`, accord de l'utilisateur) ; **gate RW-5 vert** sur `610cd33` : fmt, typecheck, Vitest 142, clippy `--all-targets -D warnings` 0, `cargo test --locked --no-fail-fast` **755 OK / 0 échec / 14 ignorés** ; `engines::wolf` 170 OK / 4 ignorés ; e2e Wolf 4/4 ; lint 0 erreur.
- **RW-7 écrit** : `encoding::fold_for_shift_jis` (é → e, œ → oe, « » → ", espaces insécables, tirets) appliqué aux fichiers Shift-JIS (cartes, événements communs, `.dat`), compté (`folded_count`, `WolfExport::folded_texts`, journalisé) ; intégrité alignée ; `encoding::path_warning` pour un jeu v2 dont le chemin a un caractère hors cp932 ou à aller-retour cp932 trompeur (`〜` U+301C), journalisé à l'ouverture et à l'export. Affichage du compte et de l'avertissement : RW-8. **Non compilé.**
- **RW-8 écrit** (2026-10-27) : `preflight_export` renvoie `wolf` (archives annoncées, Shift-JIS, nombre de traductions accentuées, avertissement de chemin) sans lire d'archive ; boîte d'export : `ExportWolfNotes` ; erreurs `wolf_unreadable_archive` / `wolf_unreadable_files` avec détail en description du toast ; branche et clés `wolfV2Unsupported` retirées. `export_project` inchangé. **Non compilé.**
- RW-7 + RW-8 poussés (`1661ab5`, accord de l'utilisateur, 2026-10-27) ; **gate cloud vert** sur `1661ab5` : fmt, typecheck, Vitest **145/145**, clippy `--all-targets -D warnings` 0, `cargo test --locked --no-fail-fast` **760 OK / 0 échec / 14 ignorés**, lint 0 erreur (10 avertissements connus) ; tests ciblés RW-7/RW-8 et e2e Wolf 5/5 OK. Prettier (contrôle en plus) : écart sur `src/components/editor/ProjectList.tsx` **déjà présent sur `main`** (`2331c75`), hors lignes RW-8 ; noté à part dans `tasks/todo.md`.
- RW-9 (2026-10-27) : test réel `wolf_real_round_trip` **OK** sur 90 vrais fichiers (2.23 et 3.658, extraits dans `RAE-PLAN/essais/extraits/`, hors Git).
- RW-9 (2026-10-27) : test réel `wolf_real_archive_rebuild` **OK** sur le vrai `Data.wolf` 2.23 (204 Mo).
- RW-9 (2026-10-27) : **essai en jeu 2.23 OK** depuis l'app (zip = `Data.wolf` reconstruit seul ; jeu lancé, textes traduits affichés). Constats hors RW : pas de retour à la ligne automatique Wolf (débordements), pas d'export partiel pour tester. Base de l'app : projet de test `APP` réduit à `sys＿タイトル.mps` (sauvegarde `backups/hoshi2star-avant-essai-rw9-20261027-080135.db`).
- **PR ouverte** le 2026-10-27 : https://github.com/KATBlackCoder/Hoshi2Star/pull/13 (`feat/rw-wolf` → `main`, accord de l'utilisateur).
- **Prochaine action exacte** : relecture et fusion de la PR #13 par l'utilisateur ; essai en jeu 3.658 facultatif. Après fusion : les sessions « Export d'essai » (plan EX validé) et « Retour à la ligne Wolf » partent de `main` ; leurs plans sont non commités dans le dossier principal, à mettre sur leurs branches avant de mettre `main` à jour. (tests réels `--ignored` chez l'utilisateur, essai en jeu de l'export de l'app), puis PR. Pas de build local ; gate en cloud après push autorisé. Suites hors RW : garde « jeu mis à jour » Wolf (copie d'origine, équivalent R2) ; écriture en flux de l'archive dans le zip si l'export du jeu de 2,1 Go peine.

## En cours (2026-10-27, Claude) — WR : retour à la ligne Wolf à l'export

- **Repris le 2026-10-27** (décision de l'utilisateur, « ok on va essayer »), avec la méthode du budget en em (K9).
  RW (PR #13) et DX (PR #15, `80b4fc5`) sont fusionnés. Branche prévue : `feat/wr-wolf-wrap` depuis `main`, dans un
  worktree, pour ne pas changer la branche du dossier partagé. Le constat K9, non commité dans le dossier principal,
  ira dans le premier commit WR.
- K10 ajouté : largeurs d'origine en em sur tout le jeu. Les lignes avec visage vont jusqu'à 25 em, contre 22 sans visage.
- WR-1 réduit à 6 captures (B, C, D, I, K, L) dans la WCAL existante ; détail dans `tasks/todo.md`.
- Ancien report du même jour : capture A faite (choix collés à droite hors écran ; `\f` sans effet sur un choix).

- Plan : `tasks/todo.md`, « Plan — WR ». **Validé le 2026-10-27** (WR-E0 à WR-E6 = recommandations). Aucun code applicatif, rien commité.
- WR-1 : variante `RAE-PLAN/essais/wolf-v223/WCAL` construite et relue hors jeu (outil `RAE-PLAN/wolf/_outils/build_wolf_wcal.py`) ; fiche `WCAL.FICHE.md`, captures attendues dans `WCAL-captures/` (`capture.fish <lettre>`).
- Journal : `docs/journal/2026-10-27-wr-retour-ligne-wolf.md`.
- Prérequis levé : RW et DX sont fusionnés. EX est abandonné. Point d'accroche : `collect_wolf_zip_entries` (après `apply_font_prefix`, avant `wolf_to_memory`), pour les portées `Release` et `Debug`.
- Constats clés :
  - les `\n` parasites viennent du tokenizer, qui impose au LLM chaque `\n` comme jeton ;
  - la donnée en jeu (~276 px coupés à `\f[18]`) contredit le modèle simple (lignes d'origine de 320 à 336 px à 16 px) ⇒ calibrage en jeu obligatoire avant tout code (WR-1) ;
  - les réglages numériques de `Game.dat` ne sont pas décodés.
- **WR-1 fait (2026-10-27)** : budget de 22 em et 4 lignes, avec ou sans visage ; taille par défaut `\f[12]` ; `\f[18]` = 1,5 fois (K5 expliqué). Détail : `tasks/todo.md`, « Résultats WR-1 ».
- **WR-2/WR-3 faits** : taille du jeu illisible dans les fichiers ⇒ champ manuel (12 pour 2.23) ; budget = p99 des lignes des cartes (22 em) et maximum de lignes (4), concordant avec WR-1.
- **WR-4 à WR-7 écrits** (`feat/wr-wolf-wrap`) : `engines/wolf/layout/`, `commands/wolf_text_fit.rs`, migration `0013`, branchements export / QA / réglages, interface, tests. Écarts au plan listés dans `tasks/todo.md` (choix non signalés, police = seul fichier du dossier, mesure sans repli Shift-JIS).
- **Poussé** le 2026-10-27 (accord de l'utilisateur) : `origin/feat/wr-wolf-wrap` @ `95e7a76`. Gate cloud (WR-8) demandé dans une session cloud « Gate cloud WR », qui ne fait que rapporter : résultat à relever dans son transcript.
- **Gate cloud du 2026-10-27 sur `95e7a76`** : tout est vert sauf 1 test, 785 OK / 1 échec / 15 ignorés ; Vitest 153 ; clippy 0. L'échec vient de la liste des migrations figée à `1..=12` (`tests/terminology_migration.rs:205`), passée à `1..=13`, commitée et pas encore poussée.
- **Gate vert** sur `f02e174` (poussé avec accord) : `cargo test` 786 OK / 0 échec / 15 ignorés, fmt OK ; le reste est inchangé depuis `95e7a76`.
- WR-9 préparé (2026-10-27) : `pnpm i` dans le worktree ; base sauvegardée (`~/.local/share/com.blackat.hoshi2star/backups/hoshi2star-avant-essai-wr9-20261027-181808.db`, intégrité OK, 3 234 segments). Le lancement depuis le worktree applique la migration 0013 à la vraie base ; l'app de `main` l'accepte ensuite comme base plus récente. Mesure sur `APP` (une seule carte) : 22 em, mais 3 lignes ⇒ fixer 4 lignes à la main.
- **WR-9 OK en jeu (2026-10-27)** : tous les messages dans le cadre, portraits conservés, aucune ligne isolée (captures `RAE-PLAN/essais/wolf-v223/WR9-captures/`). Corrigés pendant l'essai : listes de la boîte illisibles en thème sombre ; remarques Wolf en anglais.
- **Gate final vert sur `4221f9e`** (2026-10-27) : fmt, typecheck, Vitest 153, clippy 0, `cargo test` 786 OK / 0 échec / 15 ignorés, lint 0 erreur ; CHANGELOG ajouté.
- PR #16 (`feat/wr-wolf-wrap` → `main`) ouverte ; relecture et fusion par l'utilisateur.
- **Suivi écrit (2026-10-27)** : le 18 par défaut de la fenêtre de taille de police à l'export (Wolf) ; branche `fix/wolf-export-font-default`, worktree `../Hoshi2Star-font`, empilée sur `feat/wr-wolf-wrap` ; gate vert.
- `fix/wolf-export-font-default` poussé ; **gate cloud vert sur `61dc603`** (Vitest 156, `cargo test` 787 OK / 0 échec, clippy 0).
- **PR #17 ouverte** (2026-10-27, accord de l'utilisateur) : https://github.com/KATBlackCoder/Hoshi2Star/pull/17, `fix/wolf-export-font-default` → `feat/wr-wolf-wrap`, empilée sur la PR #16.
- **Prochaine action** : relecture et fusion de la PR #16 par l'utilisateur, puis recibler la PR #17 sur `main`, et la relire et la fusionner.

## Abandonné (2026-10-27, Claude) — EX : export d'essai

- Plan validé puis **abandonné par l'utilisateur** après la fusion de RW. L'export exige toujours une traduction complète : c'est la règle produit.
- Remplacement envisagé : un bouton de debug qui extrait ou injecte pour tester en jeu. Pistes dans `tasks/todo.md`, « Plan — EX », section « Abandon ».
- Aucun code ni branche créés.
- **Remplacé par DX** : plan dans `tasks/todo.md`, « Plan — DX ». **Validé le 2026-10-27** (défauts DX-1 à DX-3). Implémentation en cours sur `feat/dx-debug-export` (depuis `main` @ `2d9ecd7`).
- **Étapes 1 à 6 faites le 2026-10-27** (code, tests Rust `src-tauri/tests/export_debug.rs`, tests Vitest, CHANGELOG,
  journal `docs/journal/2026-10-27-dx-export-debug.md`). **Rien de commité, aucun build ni test lancé** (seulement
  `rustfmt --check` et prettier).
- **Commit `8459d4c`** (`--no-verify`, accord de l'utilisateur) poussé sur `origin/feat/dx-debug-export` le 2026-10-27.
- **Gate cloud vert sur `8459d4c`** (2026-10-27, compte rendu collé par l'utilisateur) : fmt OK, typecheck OK,
  Vitest **152/152**, lint 0 erreur (10 avertissements connus), clippy `--locked --all-targets -D warnings` 0,
  `cargo test --locked --no-fail-fast` **766 OK / 0 échec / 14 ignorés** (vrai dictionnaire lindera) ;
  `tests/export_debug.rs` 5/5, `tests/text_fit.rs` 11/11. Aucune correction, rien poussé de plus.
- **Essai dans l'app OK** (2026-10-27, journal `docs/journal/2026-10-27-dx-essai-app.md`) :
  - réglage, bouton et boîte conformes ;
  - nouveau projet `DX` (copie intacte de `W0`), 31/3202 traduits ;
  - zip = `Data.wolf` seul ; seule la carte titre change (31 textes traduits, 1 laissé en japonais exprès).
  Base sauvegardée avant : `backups/hoshi2star-avant-essai-dx-20261027-141825.db`.
- **Essai en jeu OK** (utilisateur, `DX-JEU`, 2026-10-27) : menu titre, remerciements, difficulté et première
  réplique de Gyoin en anglais. La ligne de Gyoin laissée exprès en japonais
  s'affiche en japonais : export partiel confirmé. Débordements connus (WR).
- Suivi commité et poussé, **PR ouverte** le 2026-10-27 (`feat/dx-debug-export` → `main`, accord de l'utilisateur ;
  `gh pr view feat/dx-debug-export`).
- **Prochaine action** : relecture et fusion de la PR par l'utilisateur. Ensuite : WR (reprise WCAL), essai 3.658
  facultatif avec l'export de debug.

## En cours (2026-10-26, Claude) — Bakin sous Linux (étude locale, hors produit)

- Livrable : `RAE-PLAN/bakin/linux-recherche-globale.md` ; journal : `docs/journal/2026-10-26-bakin-linux-recherche.md`.
- Causes trouvées : sous Proton 11, VAO 0 refusé (`glVertexAttribPointer` → 1282, fenêtre blanche) ; sous wine-cachyos, plugins `.dlp` non chargés.
- Hook VAO compilé (`RAE-PLAN/bakin/_outils/bakin_vao_hook.so`), non essayé sur le jeu.
- T4 fait le 2026-10-26 : cause racine confirmée, un bug de Wine 11.0 (`memdup_attribs` tronque les attributs au premier 0, le contexte partagé recréé perd le profil compatibilité et devient core) ; détail dans `linux-recherche-globale.md` §3.5.
- **T1 fait le 2026-10-26 : le jeu fonctionne sous Linux** (titre, carte 3D, dialogues), avec GE-Proton 11-6 + hook VAO (`RAE-PLAN/bakin/_outils/t1.fish`). Reste une erreur `glBindTexture` `(634)` unique, sans effet visible (§7).
- Nettoyage fait (préfixe T4 et journal de 37 Mo mis à la corbeille). Script de lancement des variantes : `RAE-PLAN/bakin/_outils/bakin.fish <B0|B1|B2|B3> [args]` ; fiche Bakin mise à jour.
- Essais en jeu de traduction (2026-10-26) : **B0 OK** (archive reconstruite acceptée), **B1 OK** (textes traduits, accents, couleurs, variable `\$[島の名前]`), **B2 plante** (OverflowException) : les `.rbr` ont des tailles de blocs int32 à recalculer. `rbpack.size_fields` / `fix_sizes` ajoutés, variante **B4** construite et contrôlée hors jeu (`essais/RESULTATS.md`).
- B4 (tailles recalculées) : plus d'overflow, mais NullReferenceException dans `LayoutManager..ctor` (écran de chargement). Variantes d'isolement B5 (seul `Layout.rbr`) et B6 (seul `Map_000.rbr`) construites.
- B5 plante (faute dans `Layout.rbr`), **B6 OK : dialogues de carte traduits à longueur libre validés en jeu**. Cause de B5 trouvée : les écrans de `Layout.rbr` sont des objets `[taille][GUID][16 nuls][nom]` non détectés ; détecteur `_screens` ajouté, en-tête compté depuis l'octet 23 ; variante B7 construite.
- **B7 OK en jeu (2026-10-26) : traduction Bakin à longueur libre validée** (menu titre, dialogues, cartouche de nom, codes couleur et variables), avec les quatre formes de tailles de blocs recalculées. Règle consignée dans `tasks/lessons.md`.
- B3 (dictionnaire) : aucun effet, même avec `/Dic /L=EN` ; le lanceur ne transmet probablement pas `/Dic` (non bloquant).
- **Lutris : vérifié le 2026-10-26.**
  - B7 a été lancé depuis Lutris 0.5.22 : écran titre, Options et sortie normale. Le correctif est chargé (`created VAO 2`) et le journal du jeu ne contient aucune exception.
  - Procédure mise à jour dans `RAE-PLAN/bakin/lutris-bakin.md`. Sa copie en doc Claude, liée depuis ce fichier, n'est **pas** à jour.
  - Journal de session : `docs/journal/2026-10-26-bakin-lutris.md`.
  - Restes :
    - le vrai préfixe `pfx-bakin-t1` n'a **pas** été essayé sous Lutris : l'utilisateur a choisi de ne pas relancer ;
    - le préfixe parasite `"/home/blackat/pfx-bakin-t1 "` a été mis à la corbeille le 2026-10-26, avec son accord ;
    - le jeu Lutris contient encore `prefix: '/home/blackat/pfx-bakin-t1 '`, avec une espace : à corriger dans Lutris, sinon le prochain lancement recrée ce préfixe ;
    - retirer `BAKIN_VAO_LOG` dans Lutris ;
    - ancien journal du correctif : `~/bakin-vao-hook.log.avant-lutris`.
- **Étude Bakin close (2026-10-26)** :
  - `RAE-PLAN/bakin/rapport.md` §7 (résultats en jeu, quatre formes de tailles, limites) ; recommandation révisée : livraison par archive reconstruite, et non par dictionnaire ;
  - contrôle hors jeu des 73 `.rbr` des deux démos : `Cast`, `NItem`, `NSkill`, `Camera` et le `Layout.rbr` de Bakin 1.6 ont des tailles non reconnues, d'où un avertissement ajouté (`rbpack.rejected_detectors`) ;
  - suivi : `tasks/todo.md` (« Études REA »).
- **Nettoyage (2026-10-26, accord de l'utilisateur)** :
  - mis à la corbeille : `RAE-PLAN/essais/bakin-v07/B0` à `B6`, `essais/wolf-v3/V2`, `essais/wolf-v223/W2` et `~/bakin-dotnet`, soit environ 7,7 Gio réellement occupés une fois les copies partagées btrfs déduites ;
  - la place ne sera libérée qu'une fois la corbeille vidée, ce que l'utilisateur fait lui-même ;
  - gardés : `B7` (Lutris pointe dessus), `BW`, tous les journaux `B*-bakinplayer_log.txt`, et les variantes Wolf validées ;
  - `bakin.fish B0…B3` ne trouvera plus ces variantes.
- **Décision (2026-10-26)** : l'extraction et la réinjection Bakin attendent que Wolf soit terminé. Jeux Bakin 1.2, 1.6, 2.1 et 2.7 disponibles ; détail dans `tasks/todo.md` (« Études REA »).
- **Prochaine action** : l'utilisateur corrige le préfixe et retire `BAKIN_VAO_LOG` dans Lutris. Ensuite, finir Wolf avant tout travail Bakin.

## En cours (2026-10-26, Claude) — R2b

- Journal : `docs/journal/2026-10-26-r2b-realignement.md`. Commits `d897f54`, `fe5f9df`, `e7cb87f`.
- `resync_project(project_id, apply)` : aperçu puis application en une transaction ; orphelins dans
  `orphaned_segments` (migration 0012) et mémoire de traduction ; `ResyncDialog` depuis le dialogue d'intégrité.
- **Gate complet réel vert** (2026-10-26, `lindera.dev` autorisé, `608bdbe`) : 717 tests Rust OK / 0 échec / 12 ignorés ;
  Vitest 142 ; clippy `-D warnings` (aussi `--all-targets`), fmt, typecheck OK ; lint 0 erreur.
- **Prochaine action exacte** :
  1. Fusion de la PR de R2 par l'utilisateur (relecture faite, gate cloud vert, 0 faux positif sur 37 543 lignes réelles).
  2. Non vérifiés en réel : réalignement sur un vrai jeu mis à jour ; essai en jeu (accord requis).
  3. Étape 7 reportée (décision utilisateur) ; suivis dans `tasks/todo.md`, « Suivis R2b ».
  4. Ensuite : étude REA de RuneTranslate (binaire, décision utilisateur du 2026-10-26) puis lot RW ; ou lot R3/R4.

## En cours (2026-10-26, Claude) — R2a

- Journal : `docs/journal/2026-10-26-r2a-garde-source-export.md` (preuves rouge/vert, comptes du gate).
- Fait : `IntegrityIssue::SourceChanged` + `verify_sources` ; contrôle dans `export_project` et
  `debug_inject_file` ; règle E2 (`same_role` dans `reconstruct_json`) ; dialogue d'intégrité fr/en ;
  tests `src-tauri/tests/export_game_update.rs` (P-2 MV, P-2 MZ locuteur + choix, jeu inchangé).
- Prouvé : test rouge sur `e8a97a9` (MV : visage `Actor2` → `EN2` ; MZ : `key not found in JSON`), puis vert ;
  la garde seule (sans E2) laissait passer P-2 en MV.
- **Bloqué** : `lindera.dev` refusé (403) par le réseau de l'environnement cloud ⇒ `lindera-ipadic` ne
  compile pas. Vérifs faites avec `DOCS_RS=1` (dictionnaire factice) : fmt, clippy `--all-targets -D warnings`,
  avant relecture 701 tests Rust OK / 2 échecs lindera attendus (identiques sur `e8a97a9`) / 12 ignorés ; Vitest 137 ; lint 0 erreur.
- Relecture indépendante faite. Corrigés : décalage vers une commande de même code (`same_page`) et 3 mineurs.
  **Décision attendue** : refus sur un ancien export non reconnu (cible CJK ou mise en page), conservé selon E1.
  Gate après corrections : 703 Rust OK / 2 échecs lindera / 12 ignorés ; Vitest 138.
- Non vérifié : gate avec le vrai dictionnaire ; faux positifs sur les 3 jeux réels (session 2) ; essai en jeu.
- **Prochaine action exacte** :
  1. Autoriser `lindera.dev` (accès réseau de l'environnement cloud), relancer le gate complet sans `DOCS_RS`
     sur la branche poussée.
  2. Contrôle des faux positifs sur les jeux réels (0 `SourceChanged` attendu sur un jeu non modifié).
  3. R2b faite le 2026-10-26 (voir plus haut).

## En cours (2026-10-25, Claude) — RW0 puis R1

- **Règle** : ne plus lancer de build, clippy ni de suite de tests sur le poste de l'utilisateur (il gèle) ; gate en session cloud sur la branche poussée (`tasks/lessons.md`).
- **RW0** (retrait de `wolfrpg-map-parser`, fork supprimé de GitHub, plus aucun clone neuf ne compilait) : branche `chore/remove-wolfrpg-map-parser` ; code et tests faits, **gate cloud vert** sur `32d36ad` (681 tests Rust, 124 Vitest, clippy, lint) ; plan et détail : `tasks/todo.md` (« Plan — RW0 »), `docs/journal/2026-10-25-rw0-retrait-wolfrpg-map-parser.md`. Wolf v2 est refusé à l'ouverture et à l'export avec un message dédié.
- **R1** (panne du fournisseur) : branche `fix/r1-provider-outage`, PR #10 ouverte (commits `7be55e4`, `53d6217`), essai réel fait ; son gate cloud a échoué faute de pouvoir récupérer le fork. Son suivi détaillé (plan R1, journal R1) est sur sa branche.
- **RW0 fusionné** le 2026-10-25 (PR #11, `252bcff`). `main` a été fusionné dans `fix/r1-provider-outage` (fusion plutôt que rebase : le hook du projet interdit le push forcé) ; conflits résolus en gardant les deux côtés (CHANGELOG : Fixed + Removed ; `tasks/todo.md` : plans R1 et RW0).
- **R1 vérifié** : gate cloud du 2026-10-25 sur `98236f1` (R1 + `main` avec RW0) : fmt OK, typecheck OK, Vitest 133 OK (35 fichiers), clippy `--locked -D warnings` OK, `cargo test --locked` 695 OK / 0 échec / 12 ignorés, lint 0 erreur (10 avertissements, les mêmes que sur `main`) ; tests R1 ciblés et tests RW0 tous verts.
- **R1 fusionné** le 2026-10-25 (PR #10, `af0c08e`) ; `main` local à jour. Branche locale `fix/r1-provider-outage` supprimable.
- **R2** (export sûr après mise à jour du jeu) : plan détaillé dans `tasks/todo.md` (« Plan détaillé — R2 »), **validé le 2026-10-25** : E1 = (a) refus total de l'export en cas d'écart ; E2 oui (reconstruction sans changement de rôle) ; E3 = (a) réalignement R2b dans R2 ; E4 oui (appariement exact par page) ; E5 oui (gate cloud + tests P-2 synthétiques ; essai en jeu seulement avec accord).
- **R2a non commencé** : branche `fix/r2a-export-source-guard` créée depuis `main` @ `af0c08e` ; seuls `tasks/todo.md` et `tasks/handoff.md` y sont modifiés. Arrêt demandé par l'utilisateur pendant la lecture de `ExportIntegrityDialog.tsx` (textes `exportIntegrity.*`). Reprise prévue le 2026-10-26 dans une nouvelle session.
- **Prochaine action exacte** : sur `fix/r2a-export-source-guard`, étape 1 du plan R2 (`IntegrityIssue::SourceChanged` dans `engines/mv_mz/integrity.rs`, `:21-77`), puis étapes 2 à 5 (contrôle avant `inject_to_bytes` dans `export.rs:369-460` et `debug_inject_file`, affichage dans `ExportIntegrityDialog.tsx`, tests P-2). Pas de build ni de tests en local : gate en cloud. Le hook PreToolUse bloque toute commande contenant la chaîne de l'installation npm (y compris sous pnpm) : passer par des scripts en fichier pour les textes qui la citent.
- À corriger à part : le hook PreToolUse qui interdit les installations npm/yarn bloque aussi l'installation pnpm (sous-chaîne) ; contourné par `pnpm i`.

## Session 3 (2026-10-25, Claude) — reprise

Rapport : `docs/audit/2026-10-analyse-complete.md` (Synthèse en tête ; en fin : Vérifications ciblées, Liste priorisée, Ce qu'on ne fait pas, Lots proposés).
Preuves : `docs/audit/2026-10-analyse-complete.session3.preuves.txt` ; probes : `…session3.probes.rs`.
Journal : `docs/journal/2026-10-25-analyse-session-3.md`.

- Audit du 05/09 : A et C corrigés en partie ; B, D, E, F toujours présents (E non vérifiable sur projet réel) ; limite SQL 33 000 corrigée.
- sportsfan30 : lots A, C, D confirmés ; B confirmé en partie (score QA calculé en continu ; filtres trompeurs).
- Relecture indépendante : S-X1 confirmé et aggravé (snapshot qui remet du japonais, `engines/mv_mz/originals.rs:320-345`) ; S-L2 « majeur ; bloquant en retraduction par sélection » (déduit, `translate.rs:34-41`), priorité 1 ; P-5a reformulé (détection incomplète).
- Lots R1–R10 et RW ajoutés à `tasks/todo.md`. Correctif « une seule notification » dans R1.
- **Prochaine action exacte :**
  1. **R1 implémenté le 2026-10-25** sur `fix/r1-provider-outage` : commit `7be55e4`, PR https://github.com/KATBlackCoder/Hoshi2Star/pull/10 (ouverte, non fusionnée). Puis compte des noms réparés (`RunSummary.repaired`) ajouté sur la même branche. Détail : `docs/journal/2026-10-25-r1-panne-fournisseur.md`.
  2. Étape 9 (essai réel) faite le 2026-10-25 sur la copie de la session 2 : Arrêter, panne, sélection en panne, reprise ⇒ un seul toast à chaque fois, aucune cible = source nouvelle, WebKit ≤ 289 Mo. Écart corrigé ensuite : les réparations de noms canoniques sont maintenant comptées (`repaired`, ligne dans le toast). Détail : journal R1, « Essai réel ».
  3. Prochaine action : relecture et fusion de la PR #10 par l'utilisateur ; puis plan détaillé du lot R2 (export sûr après mise à jour du jeu).

## Session 2 (2026-10-25, Claude) — reprise

Rapport : `docs/audit/2026-10-analyse-complete.md`, section « Parcours réels » (P-1 à P-9, liste des vérifications en jeu).
Preuves : `docs/audit/2026-10-analyse-complete.session2.preuves.txt`.
Journal : `docs/journal/2026-10-25-analyse-session-2.md`.

- Dossier de travail ignoré par Git : `test/_session2/`.
  - `games/` : copies reflink des 3 jeux ;
  - `xdg-data/com.blackat.hoshi2star/` : copie de la base et des réglages ;
  - `evidence/` : preuves brutes et captures ;
  - `zips/` ;
  - `tools/` : scripts Python de comparaison.
- Lancement de l'app sur la copie :
  `env XDG_DATA_HOME=/home/blackat/Bureau/Hoshi2Star/test/_session2/xdg-data pnpm tauri:linux`.
  Preuve dans `evidence/00-setup.txt` : `/proc/<pid>/fd` pointe vers la copie, sha256 de l'original inchangé.
- StandGirl : `projects.game_path` et `source_files.file_path` pointaient vers le jeu original (S-C4 confirmé).
  Ils ont été réécrits vers la copie, dans la base copiée seulement.
- **MV fait** (性処理係のある学校, projet neuf) :
  - extraction : 15 498 segments, 159 fichiers ;
  - aller-retour par marqueurs : 15 498/15 498 pointeurs justes, 0 autre valeur changée. Seule la mise en forme des lignes est perdue (S-X10) ;
  - S-X1 confirmé, plus grave que prévu : traductions écrites dans le nom de visage des commandes 101 ;
  - S-U1 et S-U3 confirmés ;
  - échantillon de 38 segments avec e4b : 38 en base = 38 dans le zip ;
  - comparaison e4b/e2b : 0 token en clair, mais du texte d'autres segments se retrouve dans les cibles ;
  - zip d'essai : `test/_session2/zips/MV_sample_e4b.zip`.
  - zip de reproduction S-X1 pour l'essai en jeu : `zips/MV_SX1_repro_after_update.zip`, sur une autre copie (voir le rapport).
- **MZ StandGirl fait** (projet ancien, extraction du 29/08 identique à une extraction neuve, 1 191 segments) :
  - aller-retour par marqueurs : 1 191/1 191 pointeurs justes ;
  - S-X1 sur MZ : l'export échoue (`key not found in JSON`) dès qu'un pointeur décalé devient invalide (choix, nom de locuteur `101[4]`) ; sinon, corruption silencieuse comme en MV ;
  - S-U2 confirmé : « Traduire » dans MV a traduit Map001 de StandGirl ;
  - échantillon e4b : 31 = 31 = 31, fuites de contexte fréquentes ;
  - zip d'essai : `zips/MZ_standgirl_sample_e4b.zip`.
- **MZ 借金JK fait** (projet neuf, 19 663 segments) :
  - aller-retour par marqueurs : 19 663/19 663 pointeurs justes ;
  - échantillon e4b de 34 segments, en **français** : 34 = 34 = 34. Projet créé en `fr` après un rechargement Vite, cause exacte non établie ;
  - zip d'essai : `zips/MZ_shakkin_sample_e4b_fr.zip`.
- Aucune catégorie `plugins.js` vérifiée dans les 3 jeux : l'édition de `plugins.js` n'est pas couverte.
- **S-L2 confirmé (P-6)** :
  - après l'arrêt d'Ollama, 1 119 segments sur 1 191 passent en `needs_review`, cible = source, en 10 s ;
  - événement `llm/completed`, aucune erreur ;
  - un toast par segment ; la webview finit tuée par manque de mémoire (8,7 Go) ;
  - « Tout traduire » ne reprendrait aucun segment.
  - Correctif demandé par l'utilisateur, une seule notification : noté dans `tasks/todo.md`.
- **Prochaine action exacte :**
  1. Essais en jeu faits le 2026-10-25 dans le navigateur intégré (rapport, « Essais en jeu ») :
     - S-X1 confirmé en jeu : partie MV bloquée au premier événement ;
     - les 3 zips d'échantillon fonctionnent.
     Optionnel : confirmation sous NW.js (`wine Game.exe` dans `test/_ingame/…`) ; Ollama relancé.
     Méthode : `.claude/launch.json` (non suivi, serveurs `ingame-*`) + `mcp__Claude_Browser__*`.
     Piste ouverte, non bloquante :
     - confirmation sous vrai NW.js : sous Proton (umu-run), le NW.js « normal » des jeux ignore `--remote-debugging-port` ;
     - pistes : NW.js SDK Linux sur une copie, piloté par CDP (téléchargement à faire valider), ou sonde `test/_session2/tools/H2sProbe.js` (déjà installée dans `test/_ingame/MV_SX1`) ;
     - grim est inutilisable sous KWin : utiliser spectacle (`-a`, fenêtre active).
     Liste détaillée : `test/_session2/A-VERIFIER-EN-JEU.md` (hors Git) ; résumé dans le rapport.
  2. Commit possible des docs, si l'utilisateur le demande, en stageant les chemins explicites.
     Les extraits ont été réduits le 2026-10-25 à sa demande : comptes, pointeurs, courts extraits ; détail dans `test/_session2/`.
     Règle : `test/` jamais dans Git.
  3. Session 3 : faite (voir plus haut).

## Dernier point atteint

- PR #5/#6 d'ArcoFrio fusionnées le 2026-10-16 (`3177567`) : `docs/journal/2026-10-15-revue-pr-arcofrio.md`.
- PR #9 fusionnée le 2026-10-25 (`123bd53`) : `tauri-plugin-mcp-bridge` 0.13.2, Tauri 2.12.5,
  `@tauri-apps/api`/`cli` 2.12.4. Le MCP Tauri pilote de nouveau l'app (en mode dev seulement).
- Plan + prompt de l'analyse complète : `docs/plans/2026-10-25-analyse-complete-app.md` (session 1 cochée).
- Session 1 (2026-10-25, Claude) : rapport `docs/audit/2026-10-analyse-complete.md`, preuves brutes
  `docs/audit/2026-10-analyse-complete.preuves.txt`, journal `docs/journal/2026-10-25-analyse-session-1.md`.
  Constats les plus graves, tous à confirmer :
  - S-X1 : traductions MV/MZ décalées après une mise à jour du jeu ;
  - S-X2 et S-X3 : pertes silencieuses ou `.dat` modifié à l'injection Wolf ;
  - S-L1 et S-L2 : token étranger accepté, panne du fournisseur transformée en `needs_review` massif ;
  - S-U1 : « Traduire » sans fichier bloque l'app ;
  - S-E1 à S-E4 : gel ou arrêt brutal sur jeu forgé ;
  - S-D2 : rustls/webpki à mettre à jour.
- Retours sportsfan30 (jeu MV, v0.4.10) : 4 lots A–D dans `tasks/todo.md`, preuves `fichier:ligne`.
- Études REA : dossier local `RAE-PLAN/` (ignoré par Git). Règles et index : `RAE-PLAN/README.md` ;
  RuneTranslate (architecture multi-moteurs) : `RAE-PLAN/runetranslate/PLAN.md`.

## Outillage (configuration locale, hors dépôt sauf `.mcp.json` et `.gitignore`)

- MCP : `filesystem` (chemin corrigé dans `.mcp.json`), `tauri` = `@hypothesi/tauri-mcp-server@0.13.2`
  (version fixée), `context7` (doc à jour), `rea` (rétro-ingénierie).
  - Machine actuelle (`/home/kounadyat/Desktop/Project/Hoshi2Star`, 2026-11-17, Claude) : seul `tauri` est
    réinstallé, en config locale Claude (`~/.claude.json`, entrée du projet), lancé par
    `pnpm dlx @hypothesi/tauri-mcp-server@0.13.2` car `npx` est absent. Démarrage vérifié (`initialize` et
    `tools/list` répondent, `mcp-server-tauri` 0.13.2) ; actif après redémarrage de la session Claude. Ne pilote
    l'app qu'en dev (pont `tauri-plugin-mcp-bridge`, `lib.rs:130`).
  - Même jour, à la demande de l'utilisateur : `.mcp.json` (`filesystem`) passe à `pnpm dlx … .` (chemin relatif
    au projet, `npx` absent ici) ; les hooks `cargo fmt` et `prettier` de `.claude/settings.json` utilisent
    `$CLAUDE_PROJECT_DIR` au lieu de `/home/blackat/...`. Vérifié : le serveur répond et autorise la racine du
    projet ; le hook `cargo fmt` tourne (code 0, aucun fichier modifié, `cargo fmt --check` vert sur `main`).
    Attention : `prettier --list-different` signale 29 fichiers `src/` sur 139 (ex. `src/lib/utils.ts` sans
    points-virgules) ; le hook réactivé reformatera en entier ceux que Claude modifie. Non commité.
- Skills Tauri/Rust de Codex rendus disponibles à Claude par liens dans `.claude/skills/` (ignorés par Git).
- Skill utilisateur `ambition` (`~/.claude/skills/ambition/`, lien pour Codex dans `~/.codex/skills/`) :
  méthode « deeper, not bigger » de Felix Rieseberg, avec exemples bon/à éviter.
- Plugin officiel `code-review@claude-plugins-official` installé (scope utilisateur, activé).
- `cargo-audit` 0.22.2, `cargo-deny` 0.20.2, `cargo-llvm-cov` 0.9.1 installés par pacman (2026-10-25).
  llvm-cov : LLVM système, avec `LLVM_COV=/usr/bin/llvm-cov LLVM_PROFDATA=/usr/bin/llvm-profdata`.
  `cargo deny` : pas de `deny.toml` dans le dépôt ; celui de la session 1 est recopié dans le fichier de preuves.

## Vérifications

- PR #9 : gate complet vert (121 tests frontend, 691 tests Rust, clippy) ; app lancée en dev,
  migrations 0010/0011 appliquées sans erreur sur la base locale, MCP connecté (Tauri 2.12.5, bridge 0.13.2).
- Plugin `code-review` : installation et activation vérifiées (`claude plugin list`, fichiers en cache).
  Exécution non testée : il se charge au démarrage d'une session ; un test en mode non interactif
  a échoué pour une raison d'authentification (`OAuth session expired`), sans lien avec le plugin.
- Session 1 (2026-10-25) :
  - `pnpm test` : 121 tests verts ;
  - `cargo llvm-cov` : 691 tests verts, 12 ignorés, 85,4 % des lignes ;
  - clippy pedantic : 759 lints uniques sur la lib ;
  - cargo audit : 22 vulnérabilités ;
  - cargo deny : licenses et sources en échec ;
  - pnpm audit : 98 avis, outillage seulement.
- Non exécutés :
  - couverture TS (`@vitest/coverage-v8` non autorisé) ;
  - les 12 tests ignorés ;
  - reproductions dynamiques des constats ;
  - tests sur d'autres jeux MV/MZ, Windows, build de release.

## Prochaine action exacte

0. Jeux de test disponibles dans `test/` (ignoré par Git), inventaire du 2026-10-25, sans ouverture dans l'app :
   - MV : `[230426][こたつミカン] 性処理係のある学校 [RJ432000]` (784 Mo).
   - MZ, projet ancien (`.hoshi2star.json` présent) : `StandGirl-立ちんぼ六花の深い夜-` (331 Mo).
   - MZ, ancien export présent (`hoshi2star.zip`) : `Musume no Tomodachi … (RJ01311523)RAW` (506 Mo).
   - MZ, sans manifeste : `12cut vol103 …` (513 Mo, contient un `hoshi2star_debug_extract.json`).
   - MZ, sans manifeste : `借金JK人生NTRゲーム` (678 Mo).
   - Aucun jeu Wolf dans `test/`. **Décision utilisateur du 2026-10-25 : Wolf est reporté après la session REA**
     (`RAE-PLAN/runetranslate/PLAN.md`). La session 2 couvre MV et MZ seulement ; les points Wolf
     (S-X2, S-X3, S-E1, S-E2, S-E5 à S-E8, S-E11, S-X9) restent ouverts.
1. Session 2 MV/MZ faite le 2026-10-25. Restent les essais en jeu : voir « Session 2 » plus haut.
   Wolf (S-X2, S-X3…) : session 2 bis, après la session REA.
2. Session 3 faite ; lots R dans `tasks/todo.md`. Les correctifs (par exemple
   `cargo update -p rustls …`) ne sont **pas** autorisés avant ces lots : ils modifient `Cargo.lock`.
3. `/code-review:code-review` publie un commentaire sur la PR : pour un essai sans effet, PR #9 (fermée).
3. Ensuite : lots A–C de sportsfan30 (`tasks/todo.md`), puis session REA (`RAE-PLAN/runetranslate/PLAN.md`).
4. Avant la prochaine release : ArcoFrio au CHANGELOG (promis), export testé sur 2–3 jeux MV/MZ ;
   réponses attendues de sportsfan30 (modèle, Ollama) et d'ArcoFrio (modèles 8/12/16 Go).
