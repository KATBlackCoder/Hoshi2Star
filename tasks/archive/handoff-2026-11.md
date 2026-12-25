# Reprise — novembre 2026

> Archive du 2026-12-25 : sections retirées de `tasks/handoff.md`, texte inchangé, statuts et « prochaines actions » de l'époque.
> Index et ce qui reste ouvert : [README.md](README.md).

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
