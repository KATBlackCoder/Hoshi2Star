# Journal — 2026-12-24 — Vite : ne plus surveiller les dossiers de jeux

**Phase** : F5
**Durée estimée** : non mesurée
**Statut** : ✅ Complété
**Outil** : Claude (session locale)
**Branche et commit de départ** : `main` @ `478df6d`
**Objectif / plan / story** : correction demandée par l'utilisateur (« Corrige Vite »), vue en lançant l'app avant CL-10.

---

## Ce qui a été fait

- Vite ignore `RAE-PLAN/`, `docs/games/` et le dossier `test/` de la racine, en plus de `src-tauri/`.

## Fichiers créés

- `docs/journal/2026-12-24-vite-dossiers-jeux.md`

## Fichiers modifiés

- `vite.config.ts` — `server.watch.ignored`.
- `tasks/handoff.md` — état et prochaine action.

## Corrections et erreurs à ne plus répéter

- Avec `tauri dev`, l'app se rechargeait quand un jeu était copié ou supprimé dans le dépôt (`[vite] page reload RAE-PLAN/…/index.html`)
  → Vite surveille toute la racine et recharge la page pour tout fichier HTML → dossiers de jeux ignorés.
- `test/` est ignoré par son chemin complet, car `**/test/**` aurait aussi ignoré `src/test/`.

## Vérifications et limites

- 2026-12-24, vrai serveur Vite sur une copie de l'arborescence, HTML modifié dans chaque dossier. Avant : rechargement pour
  `RAE-PLAN/`, `test/`, `docs/games/` et `src/test/`. Après : seulement `src/test/`.
- Prettier et ESLint sur `vite.config.ts` : OK. `tsc --noEmit` : OK.
- **Non exécuté :** Vitest et contrôles Rust (aucun code de l'app modifié).
- **Vu, hors périmètre :** `tsc -p tsconfig.node.json` signale une directive `@ts-expect-error` inutile dans `vite.config.ts` (ligne 6, non
  modifiée ici). `pnpm typecheck` ne contrôle pas ce fichier.

## Tâches ROADMAP cochées

- Aucune.

## Prochaine session

- CL-10 (voir `tasks/handoff.md`).

---
*Journal partagé Codex / Claude — Hoshi2Star*
