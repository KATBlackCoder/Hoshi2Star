# Journal — 2026-12-25 — Un glossaire simple (plan GS)

**Statut** : ✅ Complété, à relire
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `claude/relaxed-bohr-io4l63`, `85fd421`
**Objectif / plan / story** : plan GS, en tête de `tasks/todo.md`

---

## Ce qui a été fait

- Liste courte (`names_only`) : noms propres et termes de l'utilisateur toujours ; objets, compétences, classes, états et mots de menu à partir de
  deux lignes. Sur le jeu d'essai `mz` : 10 noms au lieu de 21, sur 74 termes. Rien n'est supprimé en base.
- « Relire les noms » : `リン → Rin · 12 lignes`, les plus utilisés d'abord, noms liés ensemble ; corriger, ajouter, retirer.
- Noms propres qui se contredisent : montrés avant les lignes, dans le menu ; annoncés dans `glossary list` et `glossary translate`.
- Pipeline : ligne égale à un nom reprise sans appel ; ligne sans un nom attendu redemandée seule, une fois.
- `translate --again <TERME>` : retraduire les lignes qui n'ont pas le nouveau nom.
- `commands/export.rs` : commentaire de `write_zip` remis à sa place.

## Changements visibles dans l'app

- Une ligne qui est exactement un nom du glossaire est remplie sans appel au modèle (pas pour `contextual`).
- Une ligne traduite sans un nom attendu coûte un appel de plus, au maximum. Elle est comptée dans les nouveaux essais des mesures du run.
- L'écran de terminologie de l'app ne change pas : il n'utilise pas la liste courte.

## Fichiers créés

- `src-tauri/src/core/terminology/names.rs`, `src-tauri/src/core/terminology/renamed.rs`, `src-tauri/src/llm/pipeline/tests/names.rs`

## Fichiers modifiés

- Cœur : `core/terminology/{repository,resolver,types}.rs`, `core/qa.rs`, `llm/{pipeline,reception,semantic_retry}.rs`, `commands/translate.rs`
- Terminal : `cli/{args,glossary,guided,menu,run}.rs`, `cli/menu/names.rs`, tests `tests/cli/`
- Docs : `docs/cli.md`, `docs/cli-ia.md`, `docs/architecture.md`, `docs/architecture/terminology.md`, `CHANGELOG.md`

## Dépendances ajoutées

- Aucune.

## Décisions prises

- **Qui a écrit une ligne ?** Le statut ne le dit pas. Une correction à la main entre dans `tm_entries`, le modèle n'y écrit jamais. Toute ligne
  dont le texte source y figure est protégée, **quelle que soit la traduction en mémoire** : la mémoire garde une seule entrée par source, une seconde
  correction remplace donc la première. Protégées aussi : lignes `reviewed`, et traductions qui n'ont pas pu entrer en mémoire (marque technique).
- **Ordre** : correction à la main de cette ligne, puis glossaire, puis même nom ailleurs dans le jeu, puis modèle. En MV/MZ, la mémoire reste
  limitée comme avant pour les dialogues.
- **Meilleure réponse** : score QA strictement plus haut, aucune erreur critique, pas plus d'erreurs critiques chez les voisines. Un run `--again`
  n'écrit que si la ligne a encore le texte lu au départ : une correction faite pendant le run gagne.
- **Contradictions** : noms propres seulement. リン n'est pas cherché dans プリン : des kana qui continuent forment un seul mot.
- **Retirer** reste global. Le statut est porté par l'entrée, commune aux projets ; le limiter à un projet demanderait un changement de schéma.
  Le menu le dit avant le oui (Non par défaut).

## Problèmes rencontrés

- Les réponses du faux serveur (`Texte 5`, `Texte 9`) se contredisaient pour リン et 魔法使いリン : il répond maintenant « Rin » et « Rin le mage ».

- Un test du menu échouait au hasard. Cause : `cli/server.rs` cherchait « 401 » ou « 403 » dans tout le message, adresse comprise ; un serveur
  éteint sur le port 40359 était annoncé « accès refusé, vérifie ta clé ». Défaut antérieur à ce lot, corrigé (`is_denied`) avec un test.
- `terminology_e2e` attendait un appel pour une ligne qui est exactement un nom : attente changée, c'est la règle demandée. Les consignes envoyées
  au modèle restent testées dans `llm/pipeline.rs`.
- Lancer les tests du CLI avec `nohup` fait échouer celui de SIGHUP : le programme respecte ce réglage exprès.

## Vérifications et limites

- Contrôles cloud verts : 1044 tests Rust avec `--features cli`, 916 sans (12 ignorés), 244 Vitest ; fmt, Clippy (deux versions), typecheck et lint sans erreur.
- Appels ajoutés, comptés dans les tests : 0 si les noms sont respectés ou `contextual`, 1 par ligne sinon, même si l'appel échoue ; une ligne
  identique avec la même première réponse ne coûte rien de plus.
- Écrans relus dans un terminal simulé : contradiction, correction, ajout, retraduction, retrait refusé, fin.
- **Non vérifié** : vrai modèle, vrai jeu, app lancée, Windows.
- Un nom composé (炎の剣) n'est compté que là où l'analyse l'a découpé, donc surtout sur sa propre ligne : un objet cité dans des dialogues peut
  manquer à la liste courte. L'utilisateur peut l'ajouter.
- Un nom retiré peut revenir si un nouveau jeu, ou une ligne modifiée, le contient (comportement existant du scan).
- Des lignes importées d'un pack sans sa mémoire ne se distinguent pas de celles du modèle. Atténué : Non par défaut, et seulement si c'est meilleur.

## Prochaine session

- Relire la branche, puis essai par l'utilisateur avec Ollama et `gemma4:e4b` sur une copie neuve de `mz`.

---
*Journal partagé Codex / Claude — Hoshi2Star*
