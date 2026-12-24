# Journal — 2026-12-24 — Marques techniques inventées par le modèle (plan MI)

**Phase** : plan CL, phase 3 (défaut trouvé pendant CL-10)
**Statut** : ✅ Corrigé et vérifié en cloud ; PR à relire en local, non fusionnée
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `fix/marques-inventees`, depuis `main` @ `1153ecd`
**Objectif / plan / story** : `tasks/todo.md`, « Plan — MI » ; accord de l'utilisateur (« Lance la correction »)

---

## Ce qui a été fait

- **Règle unique** `llm/tokenizer.rs::unknown_marks(source, texte)` : les marques du texte que la source n'a pas. Reconnaît `⟦ph_7⟧`,
  `⟦ph_N⟧`, et des formes abîmées (casse, espace, tiret, `⟦0⟧`, `⟦⟧`, `〚ph_0〛`, crochet perdu, `ph_0` seul).
- **Réception** : `Tokenized::restore` refuse la réponse (`UnknownPlaceholder`). Le pipeline, la découpe (`split.rs`), le nouvel essai
  sémantique et l'essai A/B (`pilot.rs`) passent tous par là : 3 essais, découpe du lot, puis ligne en échec, sans écriture.
- **Termes du glossaire** : `translator.rs::validate_response` refuse la réponse, comme un terme recopié du japonais.
- **QA** : erreur critique `QaError::UnknownPlaceholder` (`unknown_placeholder`, −25), une par marque différente. Libellés fr/en, rapport HTML
  (couleur, filtre), `types.ts`, `QAPanel`, trois listes de `src/locales/`. Le CLI l'affiche sans changement : il lit `type_key` et `label`.
- **TM** : ni écriture (`insert`, `insert_if_absent`, pack `.h2s`), ni réutilisation (exacte, suggestions, noms répétés du projet).
- **Consigne** : la règle des marques part seulement si le lot en contient. Avec des marques, la consigne est la même qu'avant.
- **Collision** : une source qui contient déjà `⟦ph_0⟧` et un code du jeu donnait deux fois la même marque, et n'était jamais traduite. Nos
  numéros commencent maintenant après ceux du jeu.

## Constats

- La QA est recalculée à chaque `qa` (`preview_project`) et à chaque export (`audit_project`). Un ancien score 100 ne passe donc pas : rien à
  corriger, un test CLI le fixe. `segments` sans `--critical` montre encore le score enregistré jusqu'au prochain export.
- Le pipeline n'écrit pas dans la TM ; seuls l'édition, la resync et l'import de pack le font.

## Fichiers créés

- `src-tauri/tests/cli/marks.rs`, ce journal.

## Fichiers modifiés

- `src-tauri/src/llm/` : `tokenizer.rs`, `pipeline.rs`, `provider.rs`, `prompts.rs` ; `src-tauri/prompts/translate/default.toml`.
- `src-tauri/src/core/` : `qa.rs`, `report.rs`, `tm.rs`, `terminology/translator.rs` ; `src-tauri/src/commands/pack.rs`.
- `src-tauri/tests/cli/` : `main.rs`, `server.rs` (`answer_once`).
- `src/` : `lib/types.ts`, `components/editor/QAPanel.tsx` et son test, `locales/fr.json`, `locales/en.json`.
- Docs : `CHANGELOG.md`, `docs/architecture.md`, `docs/cli.md`, `docs/cli-ia.md`, `docs/engines/mv-mz-placeholders.md`, suivi `tasks/`.

## Décisions prises

- La marque est comparée à la source : ce qui y est déjà est accepté. `⟦謎⟧` ou `⟦Save⟧` ne sont pas des marques.
- Test remplacé : `test_system_prompt_contains_placeholder_instruction` attendait la règle pour un lot sans marque. Le nouveau vérifie
  les deux cas.

## Vérifications et limites

- Tests vus rouges avant le code : 14 unitaires Rust, 3 CLI, 1 Vitest. Verts après.
- `cargo fmt --check` OK ; `cargo clippy --locked --all-targets -- -D warnings` OK, sans et avec `--features cli`.
- `cargo test --locked` : 894 réussis / 0 échec / 12 ignorés. Avec `--features cli` : 963 réussis / 0 échec / 12 ignorés.
- `pnpm typecheck` OK ; `pnpm lint` 0 erreur, 10 avertissements (aucun fichier de ce lot) ; `pnpm test` 244 réussis (49 fichiers).
- **Non vérifié :** aucun vrai modèle dans le cloud. L'effet de la consigne allégée n'est pas mesuré ; que le modèle ait recopié
  l'exemple reste l'explication la plus probable, pas une preuve. App non lancée, Windows non essayé.
- **Limites :** une ligne déjà enregistrée avec une marque n'est pas retraduite seule (`segments --critical`, puis `set`, ou l'éditeur). Les
  anciennes entrées de TM avec une marque restent en base, donc dans un export TMX ou un pack ; elles ne sont plus proposées. Un terme de
  glossaire saisi à la main avec une marque n'est pas contrôlé.

## Tâches ROADMAP cochées

- Aucune.

## Prochaine session

- Relire la PR en local, la fusionner, recompiler, puis reprendre CL-10 (`セーブしますか？` d'abord).

---
*Journal partagé Codex / Claude — Hoshi2Star*
