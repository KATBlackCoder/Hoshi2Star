# Journal — 2026-12-25 — Essai du petit jeu, puis quatre petits défauts

**Phase** : F5
**Statut** : code écrit, tests non lancés
**Outil** : Claude (session locale)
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

## Prochaine session

- Lancer les contrôles complets dans le cloud sur ces changements, corriger ce qui échoue, puis fusionner sur l'accord de l'utilisateur.

---
*Journal partagé Codex / Claude — Hoshi2Star*
