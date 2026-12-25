# Journal — 2026-12-25 — Menu : une fin visible, relire et ranger

**Phase** : plan CV (suite de CL, CM et CU)
**Statut** : ✅ Implémenté et testé dans le cloud ; pas essayé avec un vrai modèle
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `claude/relaxed-bohr-io4l63`, depuis `main` @ `37d8a9c`
**Objectif / plan / story** : plan CV, `tasks/todo.md`. Demande de l'utilisateur après son second essai du menu, relayée par une autre session Claude.

---

## Ce qui a été fait

- **Fin d'un export.** Bloc séparé (lignes, zip, quoi en faire), puis question : ouvrir le dossier, retour, quitter.
- **Rien de nouveau.** Dit quand le zip a le même contenu que le précédent.
- **Menu à deux niveaux**, « Corriger les lignes bloquées (N) » au premier niveau quand N est connu.
- **Lignes signalées** montrées par 8, gardées ou corrigées. **Noms** corrigés dans « Relire les noms ».
- **Projet retiré** après un oui ; **dossier introuvable** marqué dans `list`, `status` et le menu.
- **`qa`** compte les lignes par type d'erreur.

## Fichiers créés

- `src-tauri/src/cli/entries.rs`, `cli/menu/ending.rs`, `cli/menu/names.rs`, `cli/menu/project.rs`

## Fichiers modifiés

- `src-tauri/src/cli/` : `menu.rs`, `menu/correct.rs`, `menu/games.rs`, `guided.rs`, `quality.rs`, `projects.rs`, `segments.rs`, `glossary.rs`, `mod.rs`
- `src-tauri/src/commands/project.rs` (`delete_project_core`), `commands/export.rs` (`zip_content`), `core/report.rs` et `domain/types.rs` (`lines_by_type`)
- `src-tauri/tests/cli/` : `menu.rs`, `stop.rs`, `terminal.rs` ; `docs/`, `CHANGELOG.md`, `tasks/`

## Fichiers supprimés

- Aucun.

## Dépendances ajoutées

- Aucune.

## Décisions prises

- **« À jour » n'est pas prédit.** Savoir d'avance si le zip est à jour demanderait d'enregistrer une empreinte de tout ce que l'export lit. Le
  zip est refait, puis comparé au précédent, fichier par fichier (nom, somme de contrôle, taille). C'est exact quelle que soit la cause du
  changement, et cela coûte un export. « Refaire le zip » n'a donc plus de sens : c'est déjà fait.
- **Pas de commande CLI pour retirer un projet** : le menu n'en a pas besoin, et une IA ne peut pas s'en servir par erreur.
- **Pas de nouvel emplacement pour un jeu déplacé** : `check_reopen` refuse un dossier différent (`CopiedGame`), et rien dans le code ne
  change `game_path`. À faire à part si le besoin se confirme.
- **Un nom exigé (`required`)** bloque les lignes sans lui : le message renvoie alors aux lignes bloquées, pas aux lignes signalées.
- `delete_project_core` laisse en place le `.hoshi2star.json` d'un autre projet (dossier réutilisé). Le bouton de l'app en profite.

## Problèmes rencontrés

- Une ligne de liste plus large que le terminal est mal redessinée par `dialoguer` : elle est coupée avec « … ».
- `linesByType` ajouté à la réponse de l'app faisait échouer `project_context_errors` : le champ ne sort plus que dans `qa` du terminal, la
  référence n'est pas changée.
- Tests instables : chaque flèche redessine la liste, prise pour la liste suivante. `Terminal::pick` attend la fin du dessin avant Entrée.

## Corrections et erreurs à ne plus répéter

- Zip refait quatre fois → le menu revenait aussitôt sur la même liste et « Terminé » passait inaperçu → fin séparée qui attend une réponse →
  test `the_end_of_an_export_is_seen_and_leads_somewhere`. Règle reportée dans `tasks/lessons.md`.

## Vérifications et limites

- 2026-12-25, cloud : 1022 tests Rust avec `--features cli`, 902 sans, 244 Vitest ; fmt, Clippy (deux versions), typecheck et lint sans erreur.
- Écrans relus dans un terminal simulé (110 × 48) : fin, rien de nouveau, lignes signalées, noms, retrait, deux niveaux.
- Non vérifié : vrai modèle, vrai jeu, vrai gestionnaire de fichiers (les tests en utilisent un faux), Windows, app lancée.
- Les lignes traduites par le modèle ne sont pas dans la mémoire de traduction : retirer un projet les perd vraiment. Le menu le dit.

## Tâches ROADMAP cochées

- Aucune.

## Prochaine session

- Relire la PR, puis essai de l'utilisateur sur son projet déjà traduit et sur un vrai jeu.

---
*Journal partagé Codex / Claude — Hoshi2Star*
