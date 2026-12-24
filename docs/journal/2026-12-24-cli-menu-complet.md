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
- **Tout faire** (`cli/guided.rs`) : serveur et modèle, noms, nombre de lignes demandé (suite ci-dessous), contrôle, export.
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

- Première partie : aucune. Suite : `rustix` (Unix, option `cli`), voir plus bas.

## Décisions prises

- « Tout faire » ne retient rien : chaque lancement lit l'état du projet. Il lit les données de `--json`, sans nouvelle requête à la base.
- **Un nom en échec arrête avant la traduction des lignes**, pas seulement avant l'export : chaque ligne inventerait sa version du nom. Il
  s'écrit dans l'app, puis « Tout faire » continue.
- Quand plus aucune ligne n'attend, ni serveur ni noms : seulement le contrôle et un nouveau zip.
- « Oui / Non » est une liste : la question de `dialoguer` n'accepte que les touches `y` et `n`.
- Les « Ensuite : hoshi2star-cli … » sont cachés dans les parcours guidés, gardés pour les actions seules.

## Problèmes rencontrés

- Conteneur sans les bibliothèques GTK et WebKit : installées avec `apt-get`, comme dans `cli.yml`.

## Corrections et erreurs à ne plus répéter

- Aucune

## Vérifications et limites

Première partie (`be1e322`), dans le conteneur cloud (Linux) ; contrôles du code final dans la suite :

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
- Hors périmètre, inchangé : une phrase voisine recopiée (`context_leak`) est acceptée pendant la traduction, puis arrête « Tout faire » au contrôle.

## Suite, même session : premier lancement et nombre de lignes (CM-6 à CM-10)

Demande de l'utilisateur, transmise par une autre session Claude : « il est possible que je ne possede pas ollama pour la premiere fois,
comment gere ca? », et indiquer le nombre de lignes à traduire ou tout traduire directement.

- `cli/menu/setup.rs` : un seul parcours pour le premier lancement, « Réglages » et « Tout faire ». Serveur muet : réessayer, autre serveur,
  retour. Modèle absent : ceux du serveur, ou un téléchargement si c'est un Ollama de ce PC.
- `cli/ollama.rs` : programme cherché dans `PATH` seulement, donc « pas trouvé », jamais « pas installé ». Page et commande officielles
  affichées, jamais lancées.
- `llm/ollama.rs::pull_model` : `POST /api/pull`, lu avec `Response::chunk`. Abandonner l'appel ferme la connexion ; Ollama s'arrête et
  reprendra plus tard. Une erreur peut arriver après un HTTP 200.
- `cli/guided.rs` : « N lignes à traduire. Combien ? ». Les lignes d'un lot sont celles écrites après et pas avant : une ligne identique
  remplie en même temps compte donc aussi. 20 au plus sont montrées, les lignes à revoir d'abord.
- **Touches oubliées** avant chaque question (`tcflush`). Sans cela, une touche Entrée impatiente répondait « tout traduire ».

Décisions :

- **`rustix`** ajouté (Unix, option `cli`) : `tcflush` sans code `unsafe`. Déjà dans `Cargo.lock`. Pas d'équivalent Windows.
- Un serveur autre qu'Ollama a les mêmes choix, sans téléchargement.
- Sources lues dans le dépôt officiel `ollama/ollama` : `docs/api.md`, `docs/linux.mdx`, `server/routes.go`. `ollama.com` est bloqué depuis ce
  conteneur. Tailles : manifestes de `registry.ollama.ai`, lus par l'autre session le 2026-12-24 (4,59 et 6,58 Go).
- « Moins fiable » pour `gemma4:e2b` : `docs/audit/2026-10-analyse-complete.md`.

Contrôles du code final :

| Contrôle | Résultat |
|---|---|
| `cargo fmt --check` | propre |
| Clippy `-D warnings --all-targets`, avec et sans `--features cli` | aucun avertissement |
| `cargo test --features cli` | 997 réussis, 0 échec, 12 ignorés |
| `cargo test` | 897 réussis, 0 échec, 12 ignorés |
| `pnpm typecheck`, `pnpm lint` | propres (10 avertissements déjà présents, 0 erreur) |
| `pnpm test` | 244 réussis |

- Vrai menu dans un pseudo-terminal, 16 tests relancés 5 fois : 5 réussites. Le test des touches échoue si `tcflush` est retiré.
- Premier lancement regardé à l'écran, en anglais, avec un faux Ollama.
- **Pas vérifié :** vrai Ollama (téléchargement, arrêt, messages d'erreur), vrai modèle, vrai jeu, Windows, macOS.
- Limites : sous Windows, une touche tapée pendant une étape répond encore à la question suivante. Avec 23 000 lignes déjà traduites, chaque
  lot est précédé et suivi d'environ 6 s de lecture (calculé sur 3 pages de 500, programme de développement).

## Tâches ROADMAP cochées

- Aucune

## Prochaine session

- Relire et fusionner la PR. Puis l'utilisateur compile, et essaie le menu avec Ollama sur une copie d'un vrai jeu (CL-10).

---
*Journal partagé Codex / Claude — Hoshi2Star*
