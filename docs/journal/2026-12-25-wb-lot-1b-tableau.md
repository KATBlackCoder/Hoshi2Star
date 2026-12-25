# Journal — 2026-12-25 — Plan WB, lot 1b : les lignes dans un tableau

**Phase** : F5
**Statut** : ✅ Complété, à relire
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `claude/relaxed-bohr-io4l63`, depuis `8d4f2af`
**Objectif / plan / story** : `docs/plans/2026-12-25-page-navigateur.md`, WB-11 (WB-D16). Pas le lot 2.

---

## Ce qui a été fait

| Commit | Contenu |
|---|---|
| `856d252` | Programme : numéro stable, liste des fichiers, fichier et recherche avec tous les filtres, 200 lignes au plus, lignes par page gardées. |
| `60e01b6` | Page : tableau, choix de la page, choix du fichier. |

- **Numéro** : place de la ligne dans tout le jeu, calculée par la base dans l'ordre déjà utilisé partout (fichier, puis ordre du jeu).
- **Lignes par page** : `web-lines-per-page.json` dans le dossier de données, un choix pour tous les jeux. Seuls 25, 50, 100 et 200 sont acceptés.
- **Tableau** : `PageTable.tsx` et `Pager.tsx` ne savent rien des lignes. L'écran Noms du lot 2 pourra les reprendre.

## Fichiers créés

- `src-tauri/src/cli/web/lines_per_page.rs`, `src/web/PageTable.tsx`, `src/web/Pager.tsx`.

## Dépendances ajoutées

- Aucune.

## Décisions prises

- **Un `<table>` avec les composants de `components/ui/table.tsx`, pas `@tanstack/react-table`**, pourtant déjà dans le projet. Le tri, les filtres et les pages
  sont faits par le programme : il ne resterait à cette bibliothèque que l'affichage de cinq colonnes fixes. Pas de liste virtuelle non plus : 200 rangées
  au plus, et les mesures sont bonnes.
- **Seule la rangée où l'on tape est redessinée** (`memo`), sinon chaque touche redessinerait 200 rangées.
- **Fenêtre étroite (moins de 768 px)** : chaque rangée devient un petit bloc, sans titres de colonnes visibles. Les rôles de tableau sont écrits pour les lecteurs d'écran.
- **La liste et le compte des pages sont lus par `LinesScreen`** : les boutons ne clignotent pas quand la page change.

## Écarts au plan et effets à connaître

1. **La recherche marche maintenant avec « À corriger » et « Signalées ».** Avant, choisir un de ces filtres l'effaçait. C'est demandé par WB-11.
2. **Une ligne sans traduction** montre « Non traduite » dans la colonne État, sans répéter la raison dessous.
3. **« Tout montrer »**, ajouté à côté du message « La liste ne montre qu'une partie », enlève le fichier et la recherche.
4. **Dernière page vidée par les corrections** : la page montre celle d'avant, au lieu de dire à tort qu'il n'y a plus rien.
5. L'ordre de « À corriger » ne change pas (les erreurs, puis les lignes non traduites) : les numéros n'y sont donc pas toujours croissants.

## Problèmes rencontrés

- Changer le nombre de lignes faisait reculer d'une ligne à chaque fois : une rangée cachée sous les titres, au pixel près, comptait comme visible. Corrigé
  (`rows.ts::seenLine`), vérifié dans Chromium : la ligne 264 reste en haut de 25 à 200 lignes.
- « Pas encore enregistré » était coupé dans la colonne État pendant un conflit. Vu sur capture, corrigé.

## Mesures

20 030 lignes, 200 affichées, programme compilé sans optimisation, base sur le disque du cloud.

| Mesure | Temps |
|---|---|
| Lire une page de 200 lignes (début, fin du jeu) | 60 à 120 ms |
| Ouvrir une page dans Chromium, rangées affichées | 160 à 520 ms |
| Une touche tapée, 200 rangées à l'écran | 20 à 40 ms |
| Relecture des 200 lignes toutes les 2 s | 100 à 170 ms, sans blocage de la page (aucune tâche de plus de 50 ms) |
| Recherche ; fichier et recherche ensemble | 75 ms ; 50 ms |
| Enregistrer ; annuler | 90 à 180 ms ; 110 ms |
| Contrôle de tout le jeu, inchangé | environ 5 s |

## Vérifications et limites

- Rust : **1090** tests avec `--features cli`, **926** sans (12 ignorés, 0 échec) ; fmt et Clippy (deux versions) sans erreur.
- Page et app : **264** tests Vitest, typecheck sans erreur, lint 0 erreur (10 avertissements, déjà là). `pnpm build` : fichiers de l'app identiques à ceux d'avant.
- **Chromium**, clair, sombre, 1280, 900 et 390 px : aucun défilement de côté, aucune erreur dans la console. Essayé : erreur et sa raison, conflit, « Lignes
  autour », fichier, saut de page, saisies gardées, 25e ligne puis page suivante, annulation, choix retrouvé après relance du programme.
- **Tests ajoutés :** fichier avec chaque filtre et la recherche, numéro stable, choix gardé et valeurs refusées (Rust) ; saut de page, trop grand numéro, saisies
  gardées, même ligne à l'écran, fichier et recherche dans « À corriger », dernière page vidée (Vitest). Déjà là et toujours verts : dernière rangée, saisie japonaise.
- **Non vérifié :** vrai jeu, vrai modèle, page pendant une vraie traduction, Firefox, Safari, Windows, lecteur d'écran, app lancée. La saisie japonaise est
  simulée par les tests, pas essayée avec un vrai clavier japonais.
- Le défaut au-delà d'environ 32 000 lignes est inchangé (`tasks/todo.md`).

## Prochaine session

- Relire, puis PR. Essai par l'utilisateur (WB-10) : `pnpm cli:build`, puis le menu. Lot 2 (Noms) sur son accord.

---
*Journal partagé Codex / Claude — Hoshi2Star*
