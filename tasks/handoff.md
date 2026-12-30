# Point de reprise — Hoshi2Star

**Mis à jour :** 2026-12-30 — Claude (session locale, rapport de recherche rangé, ordre conseillé écrit ; aucun code).
**Publication :** v0.5.0, publiée le 2026-11-19 (`3e85950`). Tout ce qui suit (plans CL, MI, CM, CU, CV, GS) est dans `main`, pas publié.
**Objectif utilisateur :** le terminal prépare et lance (plan CL, `tasks/todo.md`) ; la page dans le navigateur sert à lire et à décider (plan WB, WB-D18).
**Anciennes sections :** [tasks/archive/](archive/README.md), texte inchangé, avec un index.

## Essai du petit jeu, quatre petits défauts (2026-12-25, Claude, sessions locale puis cloud) — fusionné, à essayer

- Branche `fix/essai-petit-jeu`, depuis `fa4f351`. Journal : `docs/journal/2026-12-25-essai-petit-jeu-corrections.md` (essai, causes, corrections, contrôles).
- Essai de `fa4f351` sur une copie du petit jeu : lignes, noms, export, pauses, tout marche.
- Corrigé : singulier et pluriel dans le terminal, message « Enregistré… » de l'écran Noms, état des lignes après rechargement (un contrôle part à l'ouverture), export refusé si un fichier est noté hors du dossier du jeu.
- Trouvé et corrigé dans le cloud : le refus du fichier hors du dossier arrivait trop tard (« No such file ») ; un contrôle complet pouvait partir pendant un export lancé depuis la page.
- Contrôles cloud : 1118 tests Rust avec `--features cli`, 932 sans (12 ignorés), 290 Vitest ; fmt, typecheck, lint verts. Messages du terminal essayés avec le programme compilé.
- **Clippy échoue, comme sur `main`** (0.1.100) : `result_large_err`, `src-tauri/src/commands/project.rs:73` et `:92`. Pas corrigé (hors sujet) ; rien d'autre une fois cette règle écartée.
  Le hook de pré-commit échoue donc aussi avec cette version.
- **Non vérifié :** app lancée, page dans un vrai navigateur depuis la dernière correction, vrai jeu, vrai modèle, Windows.
- PR #59 relue en entier (rien de bloquant) et fusionnée le 2026-12-26 (`d2ae401`, commit relu `ff2a903`).
- Clippy (`result_large_err`) : corrigé sur la branche `fix/clippy-open-refusal` (`OpenRefusal` garde le projet dans une `Box`), PR #60 relue et fusionnée le 2026-12-26 (`6fc45be`).
  Contrôles cloud verts : fmt, Clippy (deux versions), 1118 tests Rust avec `--features cli`, 932 sans (12 ignorés). Suivi à jour sur `claude/sweet-lamport-j6k9b0`, même code.
  Journal : `docs/journal/2026-12-26-clippy-open-refusal.md`.
- Essai du programme recompilé (`6fc45be`), 2026-12-26, sur une copie du petit jeu : 34 lignes traduites avec Ollama (`gemma4:e4b`), export refusé tant qu'il manque
  une ligne ou qu'un code du jeu manque, correction, nom changé puis `--again`, export du terminal et de la page (navigateur intégré, 1024 px). Aucun défaut trouvé.
  Menu interactif, vrai jeu, Firefox, Windows et app lancée : non essayés.
- Recherche sur les méthodes de traduction (2026-12-30) : `docs/research/rapports/Méthodes de traduction des jeux 2026-12.md`. La méthode est gardée ;
  ordre de la suite dans `ROADMAP.md`, « Ordre conseillé ». Journal : `docs/journal/2026-12-30-recherche-methodes.md`.
- **Prochaine action :** l'utilisateur essaie un vrai jeu (WB-10) : 50 lignes, puis entier. Ensuite, comparer les modèles.

## Menu plus court, page plus claire (2026-12-25, Claude, session cloud) — plan WB, lots 3 et 4, fusionnés, à essayer

- Branche `claude/relaxed-bohr-io4l63`, depuis `952c554`, deux commits de code. Journal : `docs/journal/2026-12-25-wb-lots-3-4-menu-page.md` (choix, écarts, essais, captures avant et après).
- Lot 3 (WB-14 à WB-17) : six entrées, navigateur en premier quand il faut décider, tout se corrige encore sans navigateur, « Tout traduire, et relire dans le navigateur ».
- Lot 4 (WB-18 à WB-23) : présentation de la page seulement ; aucune route, dépendance ni réglage en plus. App inchangée.
- Contrôles verts : 1116 tests Rust avec `--features cli`, 931 sans (12 ignorés), 287 Vitest ; fmt, Clippy (deux versions), typecheck, lint (10 avertissements anciens), fabrication de l'app.
- **Non vérifié :** vrai jeu, vrai modèle, Wolf, Firefox, Windows, lecteur d'écran, app lancée.
- PR #58 relue en entier, captures comprises (rien de bloquant), et fusionnée le 2026-12-25 (`b5172fc`, commit relu `f297f76`). Contrôles non relancés en local.
- **Prochaine action :** l'utilisateur recompile (`pnpm cli:build`) et essaie (WB-10) : petit jeu, puis vrai jeu (50 lignes, puis entier). Plus aucun lot de code dans le plan WB ; la suite se décide après cet essai.

## Gros jeux, export et pauses (2026-12-25, Claude, session cloud) — plan GJ, fusionné, à essayer

- Branche `claude/relaxed-bohr-io4l63`, depuis `92ae756`. Journal : `docs/journal/2026-12-25-gj-gros-jeux-pauses.md` (commits, écarts, mesures).
- Fait : GJ-1 (contrôle, export et recherche des noms au-delà de 32 766 lignes), GJ-2 (aucune ligne corrigée pendant un export, reproduit par un test avant), GJ-3 (« Réglages », « Les pauses »).
- **Visible dans l'app :** une ligne corrigée pendant un export est refusée, le texte reste dans la case et Entrée le renvoie ; un second export du même jeu en même temps est refusé.
- Contrôles cloud verts : 1114 tests Rust avec `--features cli`, 931 sans (12 ignorés), 284 Vitest ; fmt, Clippy (deux versions), typecheck, lint.
- Essayé : jeu fabriqué de 100 562 lignes, jusqu'au zip ; page dans Chromium pendant un export du terminal ; vraie pause d'une minute dans le menu, puis Ctrl+C.
- **Non vérifié :** vrai jeu, vrai modèle, Wolf à cette taille, app lancée, Windows.
- Relue en entier puis fusionnée le 2026-12-25 (PR #57, `953d0d0`), rien de bloquant ; contrôles non relancés en local. Vu à la relecture, pas corrigé : importer un pack de traduction pendant un export de l'app n'est pas empêché non plus (CL-D8) ; un commentaire mal placé au-dessus de `GAME_ORDER` (`core/segments.rs`).
- **Prochaine action :** l'utilisateur recompile (`pnpm cli:build`), puis essaie l'export, les noms et les pauses. Lots 3 et 4 du plan WB : codés depuis, voir plus haut.

## Les noms dans la page (2026-12-25, Claude, session cloud) — plan WB, lot 2, fusionné, à essayer

- Branche `claude/relaxed-bohr-io4l63`, depuis `54f7f50`. Journal : `docs/journal/2026-12-25-wb-lot-2-noms.md` (commits, écarts, mesures).
- Fait : WB-9. Écran Noms (liste courte, contradictions en haut, corriger, ajouter, retirer, lignes sans le nom), « Relire dans le navigateur », retraduction proposée au retour.
- **Visible hors de la page :** `glossary list` et « Relire les noms » vont plus vite sur un gros glossaire, même réponse ; enregistrer un terme se fait en une seule transaction.
- Contrôles cloud verts : 1107 tests Rust avec `--features cli`, 927 sans (12 ignorés), 282 Vitest ; fmt, Clippy (deux versions), typecheck, lint. Fichiers de l'app identiques.
- Essayé avec le menu, Chromium et un modèle simulé, jusqu'au zip puis à la retraduction.
- **Non vérifié :** vrai modèle, vrai jeu, Wolf, saisie japonaise avec un vrai clavier japonais, Firefox, Windows, app lancée.
- PR #56 relue (rien de bloquant) et fusionnée le 2026-12-25 (`6cdc82c`, commit relu `722510d`). Tests non relancés en local.
- **Prochaine action :** l'utilisateur recompile (`pnpm cli:build`), puis essaie l'export et les noms dans la page (WB-10). Plan GJ : fusionné depuis (PR #57)
  (`tasks/todo.md` : contrôle par paquets, ligne corrigée pendant un export, pause dans le menu). Ensuite lot 3 (WB-14 à WB-17), sur son accord.

## Exporter depuis la page (2026-12-25, Claude, session cloud) — plan WB, lot 1c, fusionné, à essayer

- Branche `claude/relaxed-bohr-io4l63`, depuis `f859c69`. Journal : `docs/journal/2026-12-25-wb-lot-1c-export.md` (commits, écarts, essais).
- Fait : WB-12 (bouton « Exporter le jeu », même fonction et mêmes refus que le terminal, va au bout sans l'onglet, attendu à l'arrêt) et WB-13 (numéro de page).
- **Visible dans l'app :** le zip est remplacé d'un seul coup (`commands/export.rs::write_zip`), contenu inchangé.
- Contrôles cloud verts : 1095 tests Rust avec `--features cli`, 927 sans (12 ignorés), 273 Vitest ; fmt, Clippy (deux versions), typecheck, lint. Essayé dans Chromium jusqu'au zip.
- **Non vérifié :** vrai jeu, Wolf, Firefox, Windows, app lancée.
- Risque antérieur noté, pas corrigé : ligne corrigée pendant un export lancé ailleurs (`tasks/todo.md`, « À planifier »).
- PR #55 relue (rien de bloquant) et fusionnée le 2026-12-25 (`749f2a8`, commit relu `99a668a`). Tests non relancés en local.
- **Décidé ensuite avec l'utilisateur :** à chacun son rôle (WB-D18). Menu du jeu plus court et navigateur en premier : lot 3 (WB-14 à WB-17), après le lot 2.
- **Prochaine action :** l'utilisateur recompile (`pnpm cli:build`) et exporte depuis la page (WB-10). Lot 2 (Noms, WB-9) dans le cloud, sur son accord.

## Les lignes dans un tableau (2026-12-25, Claude, session cloud) — plan WB, lot 1b, fusionné, essayé

- Branche `claude/relaxed-bohr-io4l63`, depuis `8d4f2af`. Journal : `docs/journal/2026-12-25-wb-lot-1b-tableau.md` (choix, écarts, mesures).
- Fait : WB-11. Tableau, 25 à 200 lignes par page (choix gardé), numéro de page à taper, un fichier à la fois avec tous les filtres et la recherche.
- Écriture, conflit, annulation, sécurité, nombre « À corriger » et export : inchangés. Aucune dépendance ajoutée.
- PR #54 relue et fusionnée le 2026-12-25 (`887f2a8`, commit relu `cfd26f6`). Corrigé avant la fusion (`c49eff5`) : des lignes étaient sautées à la page suivante quand la liste avait raccourci. Tests non relancés en local.
- **Défaut mineur restant**, trouvé à la lecture, pas reproduit : recherche sans résultat, puis Entrée dans le numéro de page : position négative, donc une erreur au lieu de la liste vide
  (`src/web/LinesScreen.tsx`, `go` du `Pager`, quand `total` vaut 0). Corrigé au lot 1c (WB-13).
- Contrôles cloud verts : 1091 tests Rust avec `--features cli`, 926 sans (12 ignorés), 267 Vitest ; fmt, Clippy (deux versions), typecheck, lint. Fichiers de l'app identiques.
- **Non vérifié :** vrai jeu, page pendant une vraie traduction, Firefox, Windows, app lancée.
- **Essai de l'utilisateur (2026-12-25, petit jeu) :** tableau validé (« Oui, c'est bon »). `pnpm cli:build` en 1 min 02 ; 25 lignes par page gardées ; une ligne corrigée dans la page, puis
  exportée depuis le menu : la correction est dans le zip. Non essayé : vrai jeu.
- **Sa demande :** exporter aussi depuis la page, comme dans le terminal. Ajouté au plan : WB-D17, lot 1c (WB-12, WB-13).
- **Suite :** lot 1c (section précédente). Pour le lot 2 (Noms) : `PageTable.tsx` et `Pager.tsx` sont faits pour lui.

## Lire et corriger dans le navigateur (2026-12-25, Claude, session cloud) — plan WB, lot 1, fusionné, essayé

- Branche `claude/relaxed-bohr-io4l63`, depuis `a1e3df2`. Journal : `docs/journal/2026-12-25-wb-lot-1-page.md` (commits, écarts, mesures).
- Fait : WB-1 à WB-8. Page Lignes et Avancement (`src/web/`), serveur local (`cli/web/`), menu et commande `web`, `pnpm cli:build`.
- PR #53 relue (sécurité, écriture, annulation, page, fabrication : rien de bloquant) et fusionnée le 2026-12-25 (`17aba46`, commit relu `b705bfc`). Tests non relancés en local.
- Contrôles cloud verts : 1087 tests Rust avec `--features cli`, 926 sans (12 ignorés), 260 Vitest ; fmt, Clippy (deux versions), typecheck, lint. Fichiers de l'app identiques.
- Essayé dans Chromium jusqu'au zip, et pendant une traduction simulée. **Non vérifié :** vrai modèle, vrai jeu, Wolf, Firefox, Windows, app lancée.
- **Défaut trouvé, antérieur :** au-delà d'environ 32 000 lignes, `qa`, l'export et « À corriger » échouent. À corriger à part (`tasks/todo.md`, « À planifier ») : tâche proposée
  par la session cloud, à démarrer par l'utilisateur depuis `main` à jour.
- **Essai de l'utilisateur (2026-12-25, petit jeu, `gemma4:e4b`) :** `pnpm cli:build` en 1 min 14 ; 34/34 lignes, 0 erreur, zip écrit ; page ouverte, position gardée. Une ligne
  réécrite puis revenue à son texte, sans entrée de mémoire : compatible avec une correction annulée. Non essayé : corriger puis exporter, vrai jeu.
- **Son retour :** « le web passe mais je le pensai comme un tableau », pour gérer plus de 10 000 lignes. Maquette acceptée : WB-D16 et WB-11.
- **Suite :** lot 1b (section précédente).

## Rangement avant la page (2026-12-25, Claude, session cloud) — plan WB, lot 0, fusionné

- Branche `claude/relaxed-bohr-io4l63`, depuis `4a48708`. Journal : `docs/journal/2026-12-25-wb-lot-0-rangement.md`. Aucun changement visible.
- Fait : actions partagées dans `core/projects.rs`, `core/segments.rs` et `core/terminology/save.rs` ; suivi archivé avec un index ; audits dans
  `docs/audit/` ; carte du code et sa règle.
- Contrôles cloud verts, nombres inchangés : 1044 tests Rust avec `--features cli`, 916 sans (12 ignorés), 244 Vitest ; fmt, Clippy (deux versions),
  typecheck et lint sans erreur.
- **Non vérifié :** app et terminal lancés à la main, Windows.
- PR #52 relue (rien de bloquant : code seulement déplacé, aucun texte perdu) et fusionnée le 2026-12-25 (`553313d`, commit relu `d412714`). Tests non relancés en local.
- Suite : lot 1 (section précédente). CLI recompilé après le lot 0 : `list`,
  `status`, `segments` et `config` répondent.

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
- **Prochaine action :** plan WB, `docs/plans/2026-12-25-page-navigateur.md`, lot 0 fait (section précédente) ; puis lot 1, pas codé. Remplace CL-11 et CL-12. En parallèle, l'utilisateur peut essayer un vrai jeu, 50 lignes d'abord.

## Reste à essayer (relevé le 2026-12-25 dans les sections archivées)

- **Terminal :** ajout et retrait d'un nom, noms qui se contredisent, vrai jeu (CL-10), pod RunPod, Windows. L'app n'a pas été relancée depuis la phase 2.
- **App :** le verrou des quatre commandes liées à la fenêtre n'a pas de test automatique.
- **Avant la prochaine version :** citer ArcoFrio au `CHANGELOG.md` (promis, toujours absent) ; exporter 2 ou 3 jeux MV/MZ ; DD V2 et V4 (exports avant et après) ;
  accents français en jeu Wolf (`BACKLOG.md`, priorité basse).
- **Réponses attendues :** sportsfan30 (modèle, Ollama ?), ArcoFrio (modèles pour 8, 12 et 16 Go).
- **Bakin :** étude close, traduction prouvée en jeu ; rien à coder avant la fin de Wolf et un plan (« Études REA », `tasks/todo.md`).
- **Wolf, lots R et petites suites :** « Restes des plans archivés », `tasks/todo.md`.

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
