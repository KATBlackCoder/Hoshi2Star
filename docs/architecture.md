# Hoshi2Star — carte du code

> Mise à jour : 2026-11-18, après la fusion du plan DD (`main` @ `e7fe775`) ; plan UWF (déchiffrement Wolf dans
> l'app, `engines/wolf/unpack.rs`, commandes `wolf_unpack.rs`, `WolfUnpackDialog`) ; 2026-12-24, plan CL phase 1
> (`RunEvents`, cœurs `*_core` des commandes, verrou par projet, base en WAL), puis phase 2 (programme
> `hoshi2star-cli`, `cli/`, ADR-011) ; 2026-12-25, plan WB lot 0 (actions partagées sur les projets, les lignes et les
> termes dans `core/`), puis lot 1 (page dans le navigateur : `cli/web/`, `src/web/`, ADR-012) lot 1b (lignes en tableau), lot 1c (exporter depuis la page) lot 2 (noms dans la page), lots 3 et 4 (menu plus court, page plus claire).
> Ce document est une **carte** : où vit chaque responsabilité, comment les parties s'enchaînent et où intervenir.
> Il ne liste pas les fonctions : le code et ses commentaires font foi. Les règles et conventions détaillées sont
> dans `CONTEXT.md`, les décisions dans `docs/adr/`.
>
> **Règle de mise à jour** (`AGENTS.md`) : tout lot qui crée, déplace ou supprime une frontière de module met
> cette carte à jour dans la même PR.

Documents liés : [terminologie](architecture/terminology.md) (architecture détaillée), [guide terminologie](terminology.md),
[Wolf RPG](engines/wolf-uberwolf.md) (ouvrir et déchiffrer un jeu), [terminal](cli.md) et
[mode d'emploi pour une IA](cli-ia.md).

---

## Vue d'ensemble

```
┌──────────────────────────────────────────────────────────────────┐
│  Interface   src/            React 19 · Zustand · TanStack Query │
│              lib/api/* ──invoke()──►        ◄── events h2s://…    │
├──────────────────────────────────────────────────────────────────┤
│  IPC         src-tauri/src/commands/   56 commandes, un seul     │
│                                        generate_handler! (lib.rs)│
├───────────────────────┬──────────────────────────────────────────┤
│  LLM   llm/           │  Métier   core/                          │
│  pipeline, provider,  │  TM, QA, rapport, terminologie,          │
│  tokenizer, contexte  │  mise en page (text_fit), originaux, .h2s │
├───────────────────────┴──────────────────────────────────────────┤
│  Moteurs   engines/   detector · mv_mz/ · wolf/ · vx_ace/ (inactif)│
├──────────────────────────────────────────────────────────────────┤
│  Données   db/ (SQLite sqlx, migrations)  ·  domain/types.rs (IPC)│
└──────────────────────────────────────────────────────────────────┘
```

Le programme `hoshi2star-cli` (`cli/`, ADR-011) remplace les deux premières couches : il appelle directement les cœurs
`*_core` de `core/` et de `commands/`, et `llm/`. Il sert aussi une page web (`src/web/`, ADR-012), à ce PC seulement. Le terminal prépare et lance, la page sert à lire et à décider (WB-D18) :

```
navigateur ── src/web/ ──HTTP 127.0.0.1──► cli/web/ ──► core/ ──► SQLite
terminal   ── cli/menu/ ────────même programme──┘
```

L'export n'est pas une couche à part : il est orchestré par `commands/export.rs`, qui appelle les injecteurs et les
gardes d'intégrité de chaque moteur et la mise en page de `core/text_fit/`.

---

## Back : `src-tauri/src/`

### Entrée et état

| Chemin | Rôle |
|---|---|
| `lib.rs` | Entrée de l'app (ADR-005) : plugins, pool SQLite, `AppState`, l'unique `generate_handler!`. Pont MCP en debug seulement. |
| `main.rs` | Garde console Windows, appelle `run()`. |
| `bin/hoshi2star-cli.rs` | Entrée du terminal, appelle `cli::main()`. Compilée avec `--features cli` seulement. |
| `state.rs` | `AppState` : base, drapeau d'annulation de traduction, service terminologique, `data_dir`, profils, cache de police, drapeaux du déchiffrement Wolf (annulation, en cours). |
| `domain/types.rs` | Types échangés avec le front (miroir TS : `src/lib/types.ts`). |
| `utils/` | `text.rs` (échappement XML/HTML), `time.rs` (dates sans dépendance), `atomic.rs` (fichier remplacé d'un coup), `language.rs` (codes de langue). |

### `cli/` — le terminal (ADR-011)

Aucune règle métier : options, présentation, signaux. Le contrat (`--json`, codes) est dans `docs/cli.md`.

| Chemin | Rôle |
|---|---|
| `mod.rs` | `Context` (dossier de données, langue, base), aiguillage des commandes, codes de sortie. |
| `args.rs` | Commandes et options (`clap`) ; aide en français et table anglaise. |
| `output.rs`, `progress.rs` | `Outcome` et `CliError`, affichés en texte ou en JSON ; couleurs, tableaux, clé masquée ; barre d'un run. |
| `projects.rs`, `segments.rs`, `options.rs`, `glossary.rs`, `server.rs`, `quality.rs` | Une famille de commandes chacun. |
| `run.rs` | `translate` : reçoit les `RunEvents`, tient l'état du run et l'affichage. |
| `menu.rs` | Menu sans argument, dans un terminal : questions (langues, nombre de lignes) ; il construit des lignes de commande, sauf pour les corrections et le retrait d'un projet. |
| `menu/games.rs`, `games.rs` | « Ouvrir un jeu… » et choix du dossier des jeux ; recherche des jeux de ce dossier, en lecture seule. |
| `entries.rs` | Entrées du menu d'un jeu : six au premier niveau, puis « Plus d'options… », puis « Corriger sans navigateur… ». Les messages y prennent leur nom : ils ne peuvent pas en citer une absente. |
| `menu/ending.rs` | Fin d'un export : résumé, puis question ; ouverture du dossier dans le gestionnaire de fichiers. |
| `menu/names.rs`, `menu/project.rs` | Relire, corriger, ajouter, retirer les noms (`glossary …`), noms qui se contredisent ; dossier introuvable et retrait d'un projet (`delete_project_core`). |
| `menu/correct.rs`, `reasons.rs` | Lignes bloquées ou signalées, par le code de `set` et la liste de l'export ; erreurs QA en mots simples, pour le menu seul. |
| `menu/setup.rs` | Serveur et modèle choisis dans le menu : premier lancement, « Réglages », « Tout faire ». |
| `ollama.rs` | Ollama dans le menu : trouvé ou non, comment l'installer ou le démarrer, téléchargement d'un modèle avec sa barre. |
| `guided.rs` | « Tout faire » du menu : ordre des commandes d'un jeu entier, décidé sur les données qu'elles rendent. Sans question ni terminal (trait `Steps`). |
| `signals.rs` | Ctrl+C, SIGTERM, terminal fermé : arrêt propre pour la commande qui écoute, arrêt immédiat pour les autres. |

#### `cli/web/` — la page (ADR-012)

Aucune règle métier non plus. Erreurs : `{ "error": { "code", "message" } }`, mêmes codes que `--json`.

| Chemin | Rôle |
|---|---|
| `mod.rs`, `command.rs` | Vue d’ensemble du module ; ouverture de la page et commande `web`. |
| `server.rs` | Serveur sur `127.0.0.1`, port libre, dans son propre fil ; routes ; arrêt. |
| `access.rs` | Sécurité, avant toute route : ticket à usage unique, clé de session, `Host`, `Origin`, tailles, en-têtes. |
| `read.rs`, `write.rs` | Routes de lecture ; correction, annulation, position. Appellent `core/` et `cli/segments.rs::control`. |
| `names.rs` | Noms : liste, ajout, correction, retrait, par `cli/glossary.rs` et `core/terminology/save.rs`. Prend le verrou du projet : refusé pendant un run, un scan ou un export. |
| `export.rs` | Export lancé par la page, un par jeu, par `cli/quality.rs::export_project` ; va au bout sans l'onglet, attendu à l'arrêt ; dossier du zip. |
| `answer.rs`, `link.rs` | Réponses et erreurs JSON ; ce que le terminal et la page partagent : jeu et écran attendus, lignes bloquées, noms corrigés dans la page dont les lignes restent à proposer. |
| `position.rs`, `lines_per_page.rs` | Dernière ligne lue de chaque jeu, lignes par page (et leur limite, 200) : petits fichiers du dossier de données. |
| `page.rs` | Page incluse dans le programme (`rust-embed`), depuis `dist-web/`. Sans elle, tout compile et le programme dit comment la fabriquer. |
| `../menu/web.rs`, `../opening.rs` | Entrées du menu, attente de la page (lignes, noms), suite dans le terminal si le navigateur ne s'ouvre pas ; ouverture du navigateur et des dossiers. |

### `commands/` — couche IPC

Une commande valide ses arguments, charge le contexte et délègue ; elle rend `Result<T, String>`.

Les commandes utilisées aussi par `cli/` sont une enveloppe d'une ligne autour d'un cœur `<commande>_core(&AppState, …)`,
sans type Tauri (plan CL).

**Une action utilisée par deux interfaces vit dans `core/`** (plan WB, WB-D15) : `core/projects.rs`, `core/segments.rs`,
`core/terminology/save.rs`. `core/` n'importe jamais `commands/`. Restent ici, avec leur cœur, tant que rien n'oblige à les
déplacer : ouvrir, traduire tout, exporter, pré-contrôle, couverture, mise en page, déchiffrement Wolf, scan et traduction
des termes.

| Fichier | Domaine |
|---|---|
| `project.rs` | Ouvrir un jeu (`open_project_core`), fichiers, dump de debug ; enveloppes de `core/projects.rs` et `core/segments.rs` (édition, stats, liste, suppression). |
| `translate.rs` | Traduire une sélection ou tout le projet (`translate_all_core`), annuler, lister les modèles du fournisseur. |
| `run_events.rs` | `AppRunEvents` : envoie à la fenêtre les événements d'une traduction (implémentation de `llm::progress::RunEvents`). |
| `qa.rs` | QA d'un segment (enveloppe de `core/segments.rs`), rapport QA du projet, suggestions TM. |
| `export.rs` | Export du jeu (zip), pré-contrôle, export de debug, rapport QA, TM/TMX, JSON de debug, préfixes de police. |
| `text_fit.rs` | Réglages, scan, aperçu et exceptions de mise en page ; aiguillage `FitEngine`. |
| `wolf_text_fit.rs` | Fenêtre de message Wolf et ajustement Wolf à l'export (`WolfExportFit`). |
| `wolf_unpack.rs` | Déchiffrer un jeu Wolf empaqueté (`unpack_wolf_game`, `cancel_wolf_unpack`) : un seul à la fois, travail dans un `spawn_blocking`, progression `h2s://wolf/unpack-progress` (au plus toutes les 100 ms), clés Pro dans `<data_dir>/unwolf/UberWolfConfig.json` (ADR-010). |
| `coverage.rs` | Couverture de texte MV/MZ (scan, statut, catégories). |
| `resync.rs` | Réaligner un projet MV/MZ après une mise à jour du jeu. |
| `search.rs` | Recherche dans tout le projet, pour l'app (résultats limités, avec leur position). |
| `terminology.rs` | Bibliothèque terminologique de l'app : CRUD, scan, traduction, interlocuteurs Wolf. |
| `pack.rs`, `pack_terminology.rs` | Pack d'échange `.h2s` (export, aperçu, import) et sa partie terminologie. |
| `pilot.rs` | Pilote MV/MZ sur une base jetable. |
| `app.rs` | Capacité de mise à jour automatique (ADR-007). |

### `core/` — métier, sans Tauri

| Chemin | Rôle |
|---|---|
| `projects.rs` | Projets : liste, compteurs, suppression. |
| `segments.rs` | Lignes d'un projet : liste filtrée, contrôle d'une ligne (`check_segment_live`), correction d'une ou plusieurs, refus d'une ligne qu'un run va traduire, règle des lignes à traduire (`RESUMABLE_SEGMENT`). |
| `tm.rs` | Mémoire de traduction globale à l'installation (ADR-003) : exact + approché, export TMX. |
| `qa.rs` | Règles QA d'un segment (enum `QaError`) et score. |
| `report.rs` | Aperçu QA, audit avant export (bloque sur erreur critique), rapport HTML. |
| `text_fit/` | **Mise en page commune** (ADR-009) : trait `TextBox` et échelle unique `fit()` (`fit.rs`), réglages et choix de l'adaptateur `engine_fit()` (`settings.rs`), polices (`font.rs`), coupure des lignes (`wrap.rs`), jetons (`token.rs`), fenêtre mesurée (`measured.rs`), scan (`scan.rs`). Seul `engine_fit()` lit le moteur. |
| `terminology/` | Analyse japonaise, scan, dépôt SQL, résolveur commun au LLM et à la QA ([détail](architecture/terminology.md)). `names.rs` : ordre de la liste courte (`names_only`, dans `repository.rs`), noms liés, contradictions. `renamed.rs` : lignes à retraduire après un changement de nom, sans celles d'une personne. `save.rs` : ajouter, corriger ou retirer un terme comme une personne le donne, en une transaction ; les formes de la page refusent d'écraser une traduction qu'elle ne montrait pas. |
| `originals.rs` | Instantané d'origine des fichiers MV/MZ (le format est dans `engines/mv_mz/originals.rs`). |
| `project_lock.rs` | Verrou par projet entre opérations et entre programmes (`<data_dir>/locks/`, libéré par le système si le programme plante) : `ProjectLock::acquire` pour opérer, `for_edit` pour écrire une ligne ; `for_export` garde les lignes telles quelles du contrôle au zip, `against_export` pour les corriger ; `WolfUnpackLock` pour le déchiffrement Wolf. |
| `run_status.rs` | État du dernier run d'un projet, dans un fichier que tout programme peut lire. |
| `settings.rs` | `settings.json` côté Rust, pour le terminal : lecture, contrôle et écriture sans perdre les clés inconnues. |
| `manifest.rs` | `.hoshi2star.json` à la racine du jeu : réouverture sans réextraction. |
| `h2s_pack.rs` | Format du pack `.h2s` (données seulement). |

### `llm/` — pipeline de traduction

| Chemin | Rôle |
|---|---|
| `pipeline.rs` | Orchestration par lots : dédoublonnage, TM, ligne égale à un nom du glossaire, jetons, contexte, appel, restauration, QA, écriture, événements, pauses. |
| `provider.rs` | Trait `LlmProvider` et `OpenAiCompatibleProvider` (Ollama et API compatibles). |
| `ollama.rs` | Propre à Ollama : télécharger un modèle (`/api/pull`), modèles conseillés et leur taille. |
| `tokenizer.rs` | Codes d'échappement → `⟦ph_N⟧` avant envoi, restauration après (ADR-002). `unknown_marks` : règle unique des marques inventées par le modèle, pour la réception, la QA et la TM. |
| `gateway.rs` | Délais dépassés (HTTP 524) : taille de lot qui passe, panne après trois lignes ou termes seuls. |
| `split.rs`, `semantic_retry.rs` | Découpe récursive d'un lot en échec ; nouvel essai d'un seul segment, sans ses voisines. |
| `reception.rs` | Dernier contrôle avant l'écriture : règle de `core/qa.rs`, avec les traductions des voisines du même lot ; redemande la ligne fautive seule, et une fois celle à qui il manque un nom ; une ligne retraduite (`pipeline::rerun`) garde son texte sauf réponse meilleure. |
| `batch.rs`, `progress.rs`, `prompts.rs` | Lots et dédoublonnage ; événements `h2s://llm/*` (`RunEvent`, trait `RunEvents` : le pipeline ne connaît pas Tauri) ; gabarits (`src-tauri/prompts/`). |
| `context/` | Contexte envoyé au LLM, par moteur (`mv_mz.rs`, `wolf.rs`). |

### `engines/` — lecture et écriture par moteur

| Chemin | Rôle |
|---|---|
| `detector.rs` | Enum `Engine` (`db_str` / `from_db_str`), détection : MV/MZ puis Wolf ; VX Ace désactivé. |
| `filter.rs`, `terminology.rs` | Filtre commun « à traduire » ; adaptateurs terminologiques par moteur (MV/MZ seulement). |
| `mv_mz/` | Extracteur, injecteur, garde d'intégrité, instantanés, déchiffrement des assets, `plugins.js`, locale, resync, `coverage/`, `layout/` (adaptateur `MzTextBox` et simulation de la fenêtre). |
| `wolf/` | Fichiers libres de `Data/` seulement (ADR-008) : `sources.rs` (`WolfSources`, refuse les archives de texte ; `packed_state` repère un jeu encore empaqueté, marqueur `wolf_packed`), `unpack.rs` (déchiffrement d'un jeu empaqueté par la crate `unwolf`, **seul module qui importe unwolf**, ADR-010), `sites.rs` (sites de texte des commandes 101/102 communs à l'extracteur et à l'injecteur), extracteur, injecteur, garde d'intégrité, filtre, `dat_parser.rs`, `encoding.rs`, `v3_format/`, `layout/` (adaptateur `WolfTextBox`). |
| `vx_ace/` | Extracteur et injecteur conservés, inatteignables tant que la détection est désactivée. |

### `db/`

| Chemin | Rôle |
|---|---|
| `pool.rs` | Pool SQLite en WAL (une écriture attend l'autre jusqu'à 60 s), `begin_write` (transaction qui lit puis écrit), migrations embarquées (`src-tauri/migrations/`, dernière : `0013`), réparation `translation_secs`. |
| `project_context.rs` | `ProjectContext::load` : une lecture du projet, moteur typé, fichiers sources. |

---

## Front : `src/`

| Chemin | Rôle |
|---|---|
| `main.tsx`, `App.tsx` | Entrée (i18n, `QueryClientProvider`) ; coquille et modes (`library`, `terminology`, `patch`). |
| `lib/api/` | **Seul accès à Rust** avec `features/terminology/api.ts` : un objet typé par domaine (`project`, `export`, `textFit`, `coverage`, `resync`, `qa`, `tm`, `llm`, `pack`, `app`, `wolf`). |
| `lib/` | `types.ts` (miroir des types Rust), `engine.ts` (capacités par moteur), `events.ts` (noms `h2s://`), `queryClient.ts` (clés et invalidations), `projectError.ts` (erreurs d'ouverture → clés i18n), `utils.ts` (`errorMessage`, qui explique aussi un projet occupé), `segmentUpdates.ts`, `constants.ts`. |
| `stores/` | Zustand : `project`, `llm`, `editor`, `search`, `settings`, `ui`, `updater`, `pilot`, et l'état des dialogues `textFit`, `coverage`, `resync`, `wolfUnpack` (ce dernier porte aussi `openGameFolder`, l'ouverture d'un dossier de jeu qui propose le déchiffrement Wolf). |
| `hooks/` | `useAppHandlers` (traduction, export), `useProjectDataSync` (réaction unique aux écritures du back), `useCoalescedSegmentUpdates`, `useTauriEvent`, `useExportToFile`. |
| `components/` | `shell/` (coquille, panneaux), `editor/` (liste des projets, grille, panneaux TM/QA/terminologie/aperçu), `settings/`, `pilot/`, `patch/`, dialogues d'export, de mise en page et de déchiffrement Wolf (`WolfUnpackDialog`), `ui/` (shadcn, ne pas éditer à la main). |
| `features/` | `terminology/` (espace terminologique autonome, TanStack Query) ; `editor/columns.tsx` (colonnes de la grille). |
| `locales/` | `fr.json` (langue par défaut) et `en.json`, mêmes clés. |

---

### `src/web/` — la page du terminal (ADR-012)

Une seconde entrée Vite (`vite.web.config.ts`, sortie `dist-web/`), fabriquée par `pnpm cli:build`. Elle partage avec l'app le thème
(`src/theme.css`), quelques composants `ui/` et le surlignage des codes ; jamais Tauri, `lib/api/` ni `stores/` (`boundaries.test.ts`).

| Chemin | Rôle |
|---|---|
| `main.tsx`, `session.ts`, `api.ts` | Ticket échangé contre une session, gardée par l'onglet ; appels HTTP. |
| `App.tsx`, `Header.tsx` | Jeu et écran montrés, bandeaux, programme arrêté. |
| `LinesScreen.tsx`, `LineList.tsx`, `LineRow.tsx` | Filtres, fichier, recherche et page demandée ; rangées relues toutes les 2 s ; une ligne corrigée sur place. |
| `PageTable.tsx`, `Pager.tsx`, `rows.ts` | Tableau et choix de la page, communs aux lignes et aux noms. |
| `NamesScreen.tsx`, `NameList.tsx`, `NameRow.tsx`, `NameForm.tsx`, `useNames.ts` | Noms : recherche et page demandée ; contradictions en haut ; un nom corrigé ou retiré sur place ; ajout ; écritures, une à la fois. |
| `StateMark.tsx`, `Gauge.tsx` | État d'une ligne ou d'un nom, le même partout (couleur, icône, mot ; couleurs dans `web.css`) ; part traduite d'un jeu. |
| `Changed.tsx` | Texte changé ailleurs pendant la saisie : les deux, et le choix. |
| `useDrafts.ts`, `useCorrections.ts`, `useCheck.ts` | Saisies non enregistrées ; enregistrer et annuler, une à la fois ; contrôle de tout le jeu. |
| `useExport.ts`, `ExportPanel.tsx` | Export demandé, en cours, fini ou refusé, pour les écrans Lignes et Avancement. |
| `ProgressScreen.tsx`, `ProjectsScreen.tsx`, `locales/` | Avancement ; choix d'un jeu ; textes de la page. |

## Parcours

**Ouvrir un jeu.** `AppToolbar` ou `ProjectList` → `stores/wolfUnpack.openGameFolder` →
`stores/project.openProject` → `projectApi.open` → `commands/project.rs::open_project` : manifeste (réouverture
directe si connu) → sinon `detect_engine` (sur « moteur non détecté », `wolf::sources::packed_state` donne
`wolf_packed` pour un jeu Wolf empaqueté) → extraction (`engines/<moteur>/extractor`) → insertion des fichiers et
segments en une transaction → instantané MV/MZ (`core/originals.rs`) → manifeste écrit. Erreurs Wolf traduites par
`src/lib/projectError.ts`.

**Déchiffrer un jeu Wolf** (ADR-010). `wolf_packed` ou `wolf_archive_present` à l'ouverture → `WolfUnpackDialog`
(confirmation) → `wolfApi.unpackGame` → `commands/wolf_unpack.rs` → `engines/wolf/unpack.rs::unpack_game` (crate
`unwolf`) : archives de texte extraites, protection Pro 3.5 levée, jeu contrôlé lisible, archives déplacées dans
`<jeu>/Hoshi2Star-archives/` → rapport → nouvelle ouverture du même dossier.

**Traduire.** `stores/llm` → `llmApi.run('translate_*')` → `commands/translate.rs` (contexte projet, fournisseur) →
`llm/pipeline.rs` : TM → jetons → contexte et règles terminologiques → `split` → fournisseur → restauration et QA →
écriture en base → événements `h2s://llm/*` → `useProjectDataSync` et la grille se rafraîchissent.

**Contrôler (QA).** `QAPanel` / `TMPanel` (panneau de droite) → `commands/qa.rs` → `core/qa.rs` (+ résolveur
terminologique) ; rapport par `core/report.rs`.

**Exporter.** `useAppHandlers.handleExportAll` → dialogue de police → `commands/export.rs::export_project` :
audit QA (bloquant) → MV/MZ : instantané à jour → mise en page (`commands/text_fit.rs` → `core/text_fit` →
`MzTextBox`) → `mv_mz/injector` → garde d'intégrité ; Wolf : `WolfExportFit` → `wolf/injector` en mémoire
(`WolfSources`, garde d'intégrité) → zip. Une anomalie d'intégrité bloque l'export
(`ExportIntegrityDialog`). `preflight_export` vérifie avant (version et encodage Wolf).

**Autres.** Resync MV/MZ (`commands/resync.rs` → `engines/mv_mz/resync`, événement `h2s://project/resynced`) ;
couverture MV/MZ (`commands/coverage.rs` → `engines/mv_mz/coverage/`) ; packs `.h2s` (`commands/pack.rs`,
événement `h2s://project/import-done`) ; terminologie (`features/terminology/` → `commands/terminology.rs` →
`core/terminology/`).

---

## Où changer quoi

| Besoin | Où |
|---|---|
| Nouvelle commande IPC | Fonction dans `commands/<domaine>.rs` → ajout à l'unique `generate_handler!` de `lib.rs` → types dans `domain/types.rs` et `src/lib/types.ts` → fonction dans `src/lib/api/<domaine>.ts`. Jamais d'`invoke` ailleurs. |
| Nouvel événement back → front | `app.emit("h2s://<domaine>/<action>")` → nom dans `src/lib/events.ts` → `useTauriEvent`. |
| Nouvelle règle QA | Variante de `QaError` et score dans `core/qa.rs` ; vérifier `core/report.rs`, `src/lib/types.ts`, `QAPanel` et les trois listes de `src/locales/` (`qaPanel.errors`, `llmRun.qaTypes`, `pilot.qaError`). |
| Mise en page d'un seul moteur | Son adaptateur seulement : `engines/<moteur>/layout/fit.rs` et `text.rs`. `core/text_fit/` est commun (ADR-009). |
| Nouveau moteur | `engines/detector.rs` (variante, `db_str`, `from_db_str`, détection) et `engines/<moteur>/` ; puis les `match` exhaustifs sur `Engine` (`commands/project.rs`, `commands/text_fit.rs` `FitEngine`, `core/text_fit/settings.rs` `engine_fit`, `engines/terminology.rs`, `llm/context/mod.rs`, export) ; mise en page : `TokenRules` → `XxxTextBox` (`TextBox` + `FitAdapter`) ; capacités front dans `src/lib/engine.ts`. Le compilateur signale chaque `match` oublié (ADR-006). |
| Capacité d'un moteur dans l'interface | Un prédicat dans `src/lib/engine.ts` (et son test), pas de `engine === "…"` dans les composants. |
| Nouveau dialogue global | Composant dans `src/components/`, état dans un petit store (`stores/textFit` comme modèle), monté dans `AppDialogs.tsx`. |
| Texte d'interface | Même clé dans `src/locales/fr.json` et `en.json`. |
| Opération qui remplace ou traduit les segments d'un projet | Prendre `ProjectLock::acquire` au début, une seule fois par opération, et le relâcher avant d'annoncer la fin. |
| Requête sur une liste d'identifiants sans limite connue | `IN (SELECT value FROM json_each(?))` avec `db::json_list` : SQLite accepte 32 766 paramètres au plus. Donner aussi `project_id`, pour que l'index serve. |
| Nouveau réglage | `AppSettings`, `DEFAULT_SETTINGS` et `STORE_KEYS` dans `src/stores/settings.ts` : lecture et enregistrement en découlent. |
| Nouvelle tâche qui appelle le LLM depuis l'interface | Prendre le serveur par `freshProviderConfig()` (`src/stores/settings.ts`) juste avant de lancer : un autre programme a pu le changer. |
| Action utilisée par deux interfaces (app, terminal, page) | Dans `core/`, avec ses tests ; la commande Tauri et `cli/` l'appellent. |
| Commande ou option du terminal | `cli/args.rs` (avec son texte anglais) → la famille de commandes dans `cli/`, qui appelle un cœur `*_core` → test dans `tests/cli/` → `docs/cli.md`, et `docs/cli-ia.md` si le parcours change. |
| Écran ou route de la page | Route dans `cli/web/{read,write,names,export}.rs`, qui appelle `core/` → test dans `cli/web/tests.rs` → `src/web/api.ts` et `types.ts` → écran, avec ses textes dans les deux `src/web/locales/`. |
| Schéma de base | Nouvelle migration dans `src-tauri/migrations/` ; jamais modifier une migration publiée. |

---

## Règles à ne jamais casser

| Règle | Référence |
|---|---|
| SQLite côté Rust seulement (sqlx async), jamais depuis le JS | ADR-001 |
| Codes d'échappement tokenisés avant le LLM, restaurés après | ADR-002 |
| TM globale à l'installation | ADR-003 |
| `lib.rs` est l'entrée de l'app | ADR-005 |
| Moteur aiguillé par `match` sur l'enum `Engine`, pas d'objets-traits | ADR-006 |
| Mise à jour automatique signée, limitée aux installations qui la supportent | ADR-007 |
| Wolf lu et exporté depuis les fichiers libres de `Data/` ; archive de texte présente ⇒ refus | ADR-008 |
| Mise en page : une échelle commune, un adaptateur par moteur, dispatch statique | ADR-009 |
| La crate `unwolf` n'est importée que par `engines/wolf/unpack.rs` ; archives déplacées, jamais supprimées | ADR-010 |
| Une action utilisée par deux interfaces vit dans `core/` ; `core/` n'importe ni `commands/` ni `cli/` | Plan WB, WB-D15 |
| Le pipeline LLM et les cœurs `*_core` ne dépendent pas de Tauri | Plan CL, `llm/progress.rs` |
| Une transaction qui lit puis écrit s'ouvre par `begin_write` | `db/pool.rs` |
| `cli/` ne contient aucune règle métier ; ses codes de sortie et `error.code` ne changent pas de sens | ADR-011 |
| La page n'est servie qu'à `127.0.0.1` ; aucun contrôle de `cli/web/access.rs` ni la politique de contenu ne s'assouplit pour un composant | ADR-012 |
| Une correction de la page porte le texte qu'elle montrait (`expected`), vérifié dans la requête d'écriture | Plan WB, WB-D6 |
| Un export ne sort jamais sans passer la garde d'intégrité du moteur | `engines/*/integrity.rs` |

---

## Tests

| Niveau | Où |
|---|---|
| Unitaires Rust | `#[cfg(test)] mod tests` dans chaque module ; tests sur vrais jeux en `#[ignore]` (variables `H2S_*`). |
| Intégration Rust | `src-tauri/tests/` : parcours complet (`e2e_project_flow.rs`), export, mise en page (dont le corpus figé `text_fit_corpus.rs`), couverture, terminologie, migrations. `tests/cli/` lance le vrai programme sur une base temporaire et un serveur simulé (`--features cli`). |
| Front | `src/**/*.test.{ts,tsx}` (Vitest, jsdom) ; IPC simulé par `mockIPC`, serveur de la page par `src/web/fakeServer.ts` ; `src/test/setup.ts`, `src/test/renderWithQuery.tsx`. |

Gate : `pnpm typecheck && pnpm test && cargo clippy -- -D warnings && cargo test`, puis Clippy et les tests avec
`--features cli` si le terminal ou un cœur `*_core` change (en session cloud : la compilation
gèle le poste de développement).

---

## Pas dans cette version

- **VX Ace** : code conservé, détection désactivée.
- **Polices WolfX** : non déchiffrées par l'app (choix de la police d'ajustement Wolf : `BACKLOG.md`). Pro V1/V2 :
  UberWolf en recours.
- **RPG Developer Bakin** : non pris en charge.
- **Passes LLM de relecture et de ton** : seule la passe de traduction existe.
- **Synchronisation Git collaborative** : non commencée.
