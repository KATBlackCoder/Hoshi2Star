# Journal — 2026-12-25 — Essai du petit jeu, puis quatre petits défauts

**Phase** : F5
**Statut** : vérifié dans le cloud, sauf une erreur Clippy déjà présente sur `main` ; pas fusionné
**Outil** : Claude (session locale, puis session cloud pour les contrôles)
**Branche et commit de départ** : `main`, `fa4f351`
**Objectif / plan / story** : essai demandé par l'utilisateur (« fait le test »), puis « Corrige les petits défauts » (plan WB, WB-10)

---

## L'essai

Programme compilé par l'utilisateur sur `fa4f351`, page ouverte dans le navigateur de l'app Claude, sur une **copie** de la base et du petit jeu (34 lignes).
Vérifié : ligne corrigée puis page rechargée, nom changé, ligne sans son code `\V[1]` (export refusé), ligne réparée, export depuis la page puis depuis le
terminal, pauses changées dans le menu, programme arrêté. Le zip contient les corrections.

## Corrections

| Symptôme | Cause | Correction |
|---|---|---|
| « 1 lignes ont une erreur critique » | pluriel écrit en dur | `lang.count` ; aussi « lignes ne sont pas traduites », « fichiers », « noms », « termes », lignes enregistrées, lignes par requête |
| Écran Noms : « Enregistré… » revient quand on y retourne | `useNames` vit au-dessus des écrans et garde sa dernière action | `forget`, appelé en quittant l'écran |
| Une ligne signalée redevient « Traduite » après rechargement | dans « Toutes », le résultat du contrôle complet n'était jamais donné à la liste, et rien ne le lançait à l'ouverture | un contrôle à l'ouverture des lignes si aucun n'est connu et si rien ne tourne ; son résultat sert à toutes les listes |
| Un fichier noté hors du dossier du jeu allait à la racine du zip, sans rien dire | `game_relative_path` se rabat sur le nom seul | export refusé, avec le chemin du fichier (`export_misplaced_file`, code 4) ; vaut aussi pour l'app |

Le dernier a été provoqué par la copie mal préparée de l'essai (seul le chemin du projet y était changé). Il n'a pas été vu sur un vrai projet. Wolf n'est pas concerné.

## Décisions prises

- Le contrôle à l'ouverture coûte une lecture complète du jeu (4 s mesurées pour 20 000 lignes au lot 2), en arrière-plan. Il partait déjà après la première correction.
- Hors de « À corriger » et « Signalées », seul un contrôle qui connaît toutes les corrections de la page donne un verdict. Jamais pendant une traduction : une ligne
  traduite depuis passerait pour fausse.

## Vérifications et limites

- Lancé en local : `cargo fmt --check`, `pnpm typecheck`, ESLint sur `src/web` : verts.
- **Non exécuté** : tests Rust, Clippy, Vitest (à lancer dans le cloud, jamais sur le PC de l'utilisateur). Les tests ajoutés n'ont donc jamais tourné :
  `export_refuses_a_file_outside_the_game_folder`, message au singulier dans `export_refuses_critical_qa` (`src-tauri/tests/cli/base.rs`), deux tests de `src/web/App.test.tsx`
  modifiés, un ajouté dans `src/web/names.test.tsx`.
- Page corrigée essayée dans le navigateur (fabriquée à part, devant le programme déjà compilé, sur la copie) : état juste à l'ouverture et après rechargement ; aucune marque ne
  clignote pendant le contrôle qui suit une correction ; un nom changé fait passer sa ligne en « Signalée » ; « Enregistré… » ne revient plus. Un contrôle complet par ouverture.
- Vu pendant cet essai et corrigé : en bas de l'écran Noms, l'aide était écrasée à côté de la longue phrase du terminal (largeur minimale, `NamesScreen.tsx`). Revu à 1024 et 375 px.
- Non essayé : les messages du terminal et le refus d'export (il faut recompiler), un vrai jeu, un vrai modèle.

## Contrôles dans le cloud (2026-12-25, Claude, session cloud, à partir de `a204cc0`)

Les « non exécuté » et « non essayé » ci-dessus décrivent la session locale. Résultats après les deux corrections de cette section :

| Contrôle | Résultat |
|---|---|
| `pnpm install --frozen-lockfile`, `pnpm typecheck` | verts |
| `pnpm lint` | 0 erreur, 10 avertissements (anciens) |
| `pnpm test` | 290 réussis, 52 fichiers (288 avant les deux tests ajoutés ici) |
| `cargo fmt --check` | vert |
| `cargo test` | 932 réussis, 0 échec, 12 ignorés |
| `cargo test --features cli` | 1118 réussis, 0 échec, 12 ignorés |
| Clippy `-D warnings`, sans feature et avec `cli` | **échoue** : `result_large_err`, `commands/project.rs:73` et `:92` |

**Clippy :** fichier non touché par la branche ; les deux mêmes erreurs, seules, sur `main` (`fa4f351`) avec la même version (Clippy 0.1.100). Les contrôles des lots précédents étaient
verts : sans doute une règle devenue plus stricte. Signalé, pas corrigé. Avec `-A clippy::result_large_err` en plus, les deux versions sont vertes, sans autre avertissement.

Deux défauts trouvés :

| Symptôme | Cause | Correction et preuve |
|---|---|---|
| Fichier hors du dossier du jeu : « read Map001.json: No such file or directory », code 1, au lieu du refus prévu | le préalable de l'export (`preflight_export_core`) lit tous les fichiers pour l'instantané avant `write_export` | même refus au début du préalable ; `export_refuses_a_file_outside_the_game_folder` échouait, il passe sans avoir été changé |
| Un contrôle complet partait pendant un export : « Exporter », puis « Lignes » avant la mise à jour suivante de l'état | `status.busy` a jusqu'à 2 s de retard ; la page savait déjà que l'export tournait | `LinesScreen.tsx` attend aussi `exporting.isRunning` ; test ajouté, en échec avant la correction |

Vérifié aussi :

- `refuse_misplaced` : test unitaire ajouté (MV `www/data`, MZ, `js/plugins.js`, barre finale, dossier voisin au nom proche `g2`). Les chemins viennent toujours du dossier du jeu et rien ne
  change `game_path` ensuite. Wolf n'y passe pas.
- `LinesScreen` : un seul contrôle à l'ouverture, jamais pendant une traduction ou un export ; un contrôle en échec n'est demandé qu'une fois, même en quittant puis en rouvrant l'écran (test
  ajouté). Il repart après une correction ou à l'ouverture de « À corriger ». Ces deux-là, comme avant sur `main`,
  ne regardent pas si un export tourne (lecture seule, WB-D10).
- Programme compilé, sur les jeux synthétiques `mv`, `mz` et `mz_coverage`, traductions écrites directement dans la base : export normal, et avec un dossier noté avec une barre finale ;
  « 1 ligne a une erreur critique », « 2 lignes ont une erreur critique », « 1 ligne n'est pas traduite », « 2 lignes ne sont pas traduites » ; fichier hors du dossier, absent ou présent
  ailleurs : « Export refusé : ce fichier n'est pas dans le dossier du jeu : … », code 4, aucun zip.

**Non vérifié :** app lancée, page dans un vrai navigateur après la correction de `LinesScreen.tsx`, vrai jeu, vrai modèle, Windows ; en vrai, les autres pluriels du terminal (noms, termes,
lignes enregistrées) et les messages en anglais.

## Prochaine session

- Décider pour `result_large_err` (à part, `main` est touché aussi), puis relire et fusionner sur l'accord de l'utilisateur.

---
*Journal partagé Codex / Claude — Hoshi2Star*
