# Journal — 2026-12-25 — Plan WB, lot 1c : exporter depuis la page

**Phase** : F5
**Statut** : ✅ Complété, à relire
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `claude/relaxed-bohr-io4l63`, depuis `f859c69`
**Objectif / plan / story** : `docs/plans/2026-12-25-page-navigateur.md`, WB-12 (WB-D17) et WB-13. Pas le lot 2.

---

## Ce qui a été fait

| Commit | Contenu |
|---|---|
| `4ece6b4` | Zip remplacé d'un seul coup : écrit à côté, puis renommé. App et terminal aussi. Contenu inchangé. |
| `9a2087d` | Programme : routes `export` et `export/folder`, attente à l'arrêt, attente de « Tout faire ». |
| `c858456` | Page : bouton « Exporter le jeu » et son résultat. |
| `45175c3` | WB-13 : numéro de page sur une liste vide. |
| `c1fb51b` | Page : une phrase affichée deux fois après un refus ; un test du lot 1b rendu indépendant de la vitesse de frappe. |

- **Une seule fonction d'export** : `cli/quality.rs::export_project`, pour les commandes, le menu et la page. Aucune option, aucun moyen de passer outre un refus.
- **L'export ne dépend pas de l'onglet** : il tourne dans sa propre tâche. Le programme garde sa dernière réponse : un onglet rechargé, ou un autre, la voit.
- **Arrêt pendant un export** : quitter le menu ou Ctrl+C sur `web` attend sa fin et le dit. Un second Ctrl+C l'abandonne ; l'ancien zip reste.
- **« Tout faire » qui attend** : si la page exporte encore, Entrée dit d'attendre. Ensuite, il reprend et dit « Rien de nouveau ».

## Fichiers créés

- `src-tauri/src/cli/web/export.rs`, `src/web/ExportPanel.tsx`, `src/web/useExport.ts`.

## Dépendances ajoutées

- Aucune.

## Écarts au plan et choix à connaître

- **Aucune correction n'est enregistrée depuis la page pendant son export**, même sur une ligne déjà traduite. Le plan parlait d'une « correction refusée à ce moment » ;
  en réalité, le verrou du projet ne refuse que les lignes non traduites. Sans ce refus, une correction arrivée après le contrôle pouvait entrer dans le zip sans être contrôlée.
  La saisie est gardée.
- **La page ne disait pas « Traduction en cours » hors d'une traduction**, mais « Travail en cours sur ce jeu ». Pendant un export de la page, elle dit « Export en cours ». Un export
  lancé dans le terminal ou l'app affiche encore « Travail en cours ».
- **Les consignes du terminal ne sont pas envoyées à la page**, seulement la raison et les avertissements. La commande qui suit l'avertissement sur les textes trop longs n'y est donc pas.

## Défaut antérieur trouvé, pas corrigé

Le même risque existe entre deux programmes : une ligne déjà traduite, corrigée pendant un export lancé **ailleurs** (terminal, app), est acceptée, et peut entrer dans le zip
sans avoir été contrôlée. Trouvé à la lecture, pas reproduit. Noté dans `tasks/todo.md`, « À planifier ».

## Corrections

- **WB-13. Symptôme :** recherche sans résultat, Entrée dans le numéro de page : une erreur au lieu de la liste vide. **Cause :** position négative demandée au programme.
  **Solution :** `src/web/rows.ts::pageStart` ne descend plus sous 0. **Preuve :** le test échouait avec l'ancien code.
- **Test du lot 1b en échec une fois sur sept** (« does the same with Enter… ») : une pause entre deux lettres simulées pouvait faire lire la liste deux fois, et le test changeait
  les données avant la seconde lecture. Cause déduite de la lecture, l'échec n'a pas pu être provoqué. Le texte est maintenant saisi d'un coup.

## Vérification

- `cargo fmt --check`, Clippy (deux versions) : verts. `cargo test` : 1095 avec `--features cli`, 927 sans, 0 échec, 12 ignorés.
- Vitest : 273. Typecheck vert, lint 0 erreur (10 avertissements déjà là). Fichiers de l'app identiques avant et après.
- **Chromium, programme réel, 20 030 lignes** : refus (526 lignes non traduites) ; export réussi en 9 s ; correction refusée pendant ce temps, saisie gardée ; saisie non enregistrée
  annoncée avant l'export ; onglet fermé, la fin est vue dans un autre ; onglet rechargé ; double clic ; Ctrl+C pendant l'export (8 s d'attente, zip fini) ;
  second Ctrl+C (ancien zip inchangé, aucun fichier temporaire). Zip identique octet pour octet à celui du terminal. Aucune erreur de politique de contenu.
- **Chromium et menu, petit jeu** : « Tout faire » bloqué par une ligne, corrigée dans la page, export depuis la page, dossier ouvert, puis Entrée : 34 sur 34, « Rien de nouveau ».

**Non vérifié :** vrai jeu, Wolf, Firefox, Windows, app lancée, ouverture d'un vrai gestionnaire de fichiers (remplacé par un programme témoin).
Un programme tué pendant l'écriture même du zip peut laisser un `.hoshi2star.zip.….tmp` à côté de l'ancien zip intact.

## Prochaine session

- Relire, puis PR. Essai par l'utilisateur (WB-10) : `pnpm cli:build`, puis exporter depuis la page. Lot 2 (Noms) sur son accord.
