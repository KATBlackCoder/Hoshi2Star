# Journal — 2026-12-24 — Menu complet de `hoshi2star-cli` (plan CM)

**Phase** : F5, plan CL
**Statut** : ✅ Fait et vérifié en cloud avec un faux serveur ; PR à relire, non fusionnée
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `feat/cli-menu-complet`, depuis `main` @ `de6a482`
**Objectif / plan / story** : `tasks/todo.md`, « Plan — CM ». Demande de l'utilisateur : « il faut que je puisse le faire aussi sans toi », puis
« Lance l'amélioration »

---

## Ce qui a été fait

- **Ouvrir un jeu** (`cli/menu.rs`) : dossier avec guillemets ou `~`, langue du jeu, langue de traduction (liste de l'app, réglages
  présélectionnés), puis `open --from --to`. Ensuite, directement les actions du projet.
  - Jeu Wolf empaqueté : explication, copie conseillée, question (« Non » par défaut), puis `--unpack`.
  - Jeu déjà connu avec d'autres langues : proposition de le rouvrir avec les siennes.
- **Réglages** : affichage, serveur, adresse (garder ou donner), modèle choisi dans la liste du serveur. Rien n'est écrit avant la dernière
  réponse. Une clé n'est jamais demandée ; une adresse avec mot de passe est refusée.
- **Tout faire** (`cli/guided.rs`) : serveur et modèle, noms, essai de 20 lignes, accord, reste, contrôle, export.
- `cli/signals.rs::take_stop` : dit si Ctrl+C est venu pendant une commande, même trop tard pour la couper.

## Fichiers créés

- `src-tauri/src/cli/guided.rs`, `src-tauri/tests/cli/menu.rs`, `src-tauri/tests/cli/terminal.rs` (pseudo-terminal, sorti de `stop.rs`)

## Fichiers modifiés

- `src-tauri/src/cli/` : `menu.rs`, `mod.rs` (réponse séparée de son affichage), `server.rs` (messages simples, modèle présent), `signals.rs`,
  `segments.rs` et `output.rs` (deux fonctions rendues visibles)
- `src-tauri/src/core/settings.rs` : `GAME_LANGUAGES`, copie de `src/lib/constants.ts`, avec un test qui compare les deux
- `src-tauri/src/llm/provider.rs` : `model_matches` visible dans la crate
- `src-tauri/tests/cli/main.rs`, `stop.rs` ; `docs/cli.md`, `docs/architecture.md`, `CHANGELOG.md`, suivi

## Dépendances ajoutées

- Aucune

## Décisions prises

- « Tout faire » ne retient rien : chaque lancement lit l'état du projet. Il lit les données de `--json`, sans nouvelle requête à la base.
- **Un nom en échec arrête avant la traduction des lignes**, pas seulement avant l'export : chaque ligne inventerait sa version du nom. Il
  s'écrit dans l'app, puis « Tout faire » continue.
- L'essai vise 20 lignes traduites en tout. Interrompu à 8, il se termine à la reprise. Pas d'essai si le reste tient dans l'essai.
- « Non » après l'essai : le prochain « Tout faire » traduit le reste sans reposer la question.
- Quand plus aucune ligne n'attend, ni serveur ni noms : seulement le contrôle et un nouveau zip.
- « Oui / Non » est une liste : la question de `dialoguer` n'accepte que les touches `y` et `n`.
- Les « Ensuite : hoshi2star-cli … » sont cachés dans les parcours guidés, gardés pour les actions seules.

## Problèmes rencontrés

- Conteneur sans les bibliothèques GTK et WebKit : installées avec `apt-get`, comme dans `cli.yml`.

## Corrections et erreurs à ne plus répéter

- Aucune

## Vérifications et limites

Exécutées le 2026-12-24, dans le conteneur cloud (Linux) :

| Contrôle | Résultat |
|---|---|
| `cargo fmt --check` | propre |
| Clippy `-D warnings --all-targets`, avec et sans `--features cli` | aucun avertissement |
| `cargo test --features cli` | 986 réussis, 0 échec, 12 ignorés |
| `cargo test` | 895 réussis, 0 échec, 12 ignorés |
| `pnpm typecheck`, `pnpm lint` | propres |
| `pnpm test` | 244 réussis |

- Nouveaux tests : 9 de l'enchaînement sans terminal, 4 de `menu.rs` et `server.rs`, 1 des langues, 9 du vrai menu dans un pseudo-terminal
  avec le faux serveur (dont Ctrl+C dans la quatrième commande, puis reprise). Ces derniers et `stop.rs` relancés 5 fois : 5 réussites.
- **Pas vérifié** : vrai modèle, vrai jeu, Windows, LM Studio, OpenAI, Hugging Face. Menu en anglais : textes écrits, pas essayés.
- Limite connue : une touche Entrée tapée pendant une longue étape répond à la question suivante du menu.
- Hors périmètre, inchangé : une phrase voisine recopiée (`context_leak`) est acceptée pendant la traduction, puis arrête « Tout faire » au contrôle.

## Tâches ROADMAP cochées

- Aucune

## Prochaine session

- Relire et fusionner la PR. Puis l'utilisateur compile, et essaie le menu avec Ollama sur une copie d'un vrai jeu (CL-10).

---
*Journal partagé Codex / Claude — Hoshi2Star*
