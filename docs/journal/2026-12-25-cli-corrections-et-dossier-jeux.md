# Journal — 2026-12-25 — Menu : fuite de contexte, corrections, dossier des jeux

**Phase** : plan CU (suite de CL et CM)
**Statut** : ✅ Implémenté et testé dans le cloud ; pas essayé avec un vrai modèle
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `claude/relaxed-bohr-io4l63`, depuis `main` @ `8a603d0`
**Objectif / plan / story** : plan CU, `tasks/todo.md`. Demande de l'utilisateur après son premier essai du menu, relayée par une autre session Claude.

---

## Ce qui a été fait

- **Fuite de contexte.** Une réponse qui reprend le texte d'une ligne voisine est refusée à la réception, puis la ligne est redemandée seule et sans voisines.
- **Menu.** Lignes bloquantes en mots simples, « Corriger les lignes bloquées », « Quitter » dans un jeu, touches affichées, aucun nom de commande.
- **Dossier des jeux.** `Hoshi2Star/Jeux` par défaut, créé avec accord ; liste dans « Ouvrir un jeu… », changement dans « Réglages ».

## Fichiers créés

- `src-tauri/src/llm/reception.rs` : dernier contrôle d'un lot avant l'écriture.
- `src-tauri/src/cli/reasons.rs`, `cli/menu/correct.rs` : erreurs en mots simples, corrections.
- `src-tauri/src/cli/games.rs`, `cli/menu/games.rs` : recherche des jeux, choix du dossier.
- `src-tauri/tests/cli/leak.rs`.

## Fichiers modifiés

- `llm/pipeline.rs`, `llm/semantic_retry.rs`, `llm/context/`, `core/report.rs` : voisines gardées avec leur identifiant.
- `core/settings.rs` : clé `games_dir`. `src/stores/settings.test.ts` : l'app garde cette clé (aucun changement de code TypeScript).
- `cli/` (`mod.rs`, `menu.rs`, `guided.rs`, `segments.rs`, `glossary.rs`, `quality.rs`, `run.rs`, `server.rs`, `menu/setup.rs`), tests du CLI, docs.

## Dépendances ajoutées

- Aucune.

## Décisions prises

- La règle de `core/qa.rs` n'a pas changé : ni plus sévère, ni plus souple. Seules les données données à la réception changent.
- Quand plusieurs lignes sont suspectes, la plus longue par rapport à sa source est redemandée d'abord : c'est elle qui a avalé l'autre, et sa voisine
  est alors rejugée sans être redemandée.
- Ligne écrite par un lot précédent du même run : redemandée aussi, ou vidée. Ligne d'un run précédent : texte gardé (elle peut être de
  l'utilisateur), statut et score mis d'accord avec `qa`.
- Le verdict d'une correction dans le menu vient de la liste de l'export, pas du contrôle de `set`, qui ne connaît ni les voisines ni les répétitions.
- « Redemander au modèle » dans les corrections : laissé de côté. Aucune commande ne traduit une ligne choisie.
- Texte sur plusieurs lignes : une question par ligne. Un signe tenant lieu de retour à la ligne aurait pu être un code du jeu.
- `commands/pilot.rs::context_leaked` (comparaison A/B) a son propre indicateur : non touché.
- Branche imposée par la session cloud, au lieu de `fix/cli-menu-usage`.

## Corrections et erreurs à ne plus répéter

- `ようこそ、旅人よ！` enregistrée avec la phrase suivante et un score de 100 → traductions des voisines lues avant le lot, donc inconnues à la réception →
  `llm/reception.rs` → tests `a_leak_*` (`pipeline.rs`), `tests/cli/leak.rs`. Règle dans `tasks/lessons.md`.

## Vérifications et limites

Le 2026-12-25, dans le cloud :

- `cargo fmt --check`, `cargo clippy --all-targets -D warnings` avec et sans `--features cli` : propres.
- `cargo test --features cli` : 1015 réussis, 0 échec, 12 ignorés. `cargo test` : 902, 0, 12.
- `pnpm typecheck` : propre. `pnpm lint` : 0 erreur, 10 avertissements anciens. Vitest : 244 réussis.
- Écrans du menu relus dans un terminal simulé.

**Non vérifié :** vrai modèle (dont `gemma4:e4b`, qui a montré le défaut), vrai jeu, app lancée, Windows.

Limites :

- Wolf RPG n'a pas de voisines enregistrées : ni la réception ni `qa` n'y cherchent cette fuite.
- Deux voisines identiques avec une traduction très longue (plus de 4 fois la source) sont déjà refusées par `qa`. Elles le sont maintenant à la
  réception, et restent non traduites.
- Le menu ne corrige ni un nom, ni une ligne qui ne bloque pas.

## Prochaine session

- L'utilisateur recompile le CLI et refait « Tout faire » avec `gemma4:e4b` sur une copie neuve de `mv_mz/mz`, puis sur un vrai jeu (CL-10).

---
*Journal partagé Codex / Claude — Hoshi2Star*
