# Journal — 2026-12-25 — Plan GJ : gros jeux, export et pauses

**Phase** : outils (plan GJ)
**Statut** : ✅ Codé et poussé, à relire
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `claude/relaxed-bohr-io4l63`, `92ae756`
**Objectif / plan / story** : GJ-1 à GJ-3, `tasks/todo.md`

---

## Ce qui a été fait

- **GJ-1** (`c8b3845`) : les listes sans limite connue passent en une seule valeur JSON (`db::json_list`, `json_each`). Test à 33 000 lignes écrit d'abord, en échec avec
  `too many SQL variables`. Il vérifie aussi qu'une liste mêlant deux projets reste refusée, même si l'intrus est le dernier.
- **GJ-2** (`3dd6ae7`) : reproduit d'abord (`src-tauri/tests/export_correction.rs`, export de l'app et du terminal) : la ligne non contrôlée était dans le zip. Un verrou d'export
  (`ProjectLock::for_export`) est gardé du contrôle à la fin du zip ; corriger ou annuler le demande en partage. Le système le libère si le programme plante.
- **GJ-3** (`016009c`) : « Réglages », « Les pauses ».

## Décisions prises

- `json_each` plutôt que des paquets : une seule requête, donc le refus de mélanger deux projets porte encore sur toute la liste.
- Un second verrou plutôt que celui du projet : pendant une traduction, une ligne traduite reste corrigible (CL-D9), et l'export de l'app ne prend pas le verrou du projet (CL-D8).
- Pas de nouvel index : ce serait un changement de base.

## Listes `IN (…)` relues

| Pouvaient dépasser 32 766 | Ne le peuvent pas |
|---|---|
| `resolver.rs` : `project_for_segments`, `load_variants` ; `repository.rs` : `globalize_translation_ids` ; `commands/translate.rs` : les deux requêtes sur la sélection de l'app | Par paquets de 400 au plus : `resolver.rs` (requête principale), `reception.rs`, `llm/context/`, `renamed.rs`, `repository.rs`. Bornées : `tm.rs` (100), `translator.rs` (500), `insert_segments` (90 lignes), `globalize_translations` (10 000), indices d'une requête au modèle |

## Mesures

Jeu MZ fabriqué, 100 562 lignes, 123 fichiers ; version de développement (celle de `pnpm cli:build`), machine cloud.

| Étape | Durée | Mémoire |
|---|---|---|
| Ouvrir | 11 s | 248 Mo |
| Chercher les noms (avant : pas fini après 10 min) | 136 s | 63 Mo |
| `qa` | 32 s | 423 Mo |
| `export`, contrôle compris | 42 à 45 s | 424 Mo |
| Page : première ouverture de « À corriger » | 27 à 45 s | |
| Page : liste, page au milieu, enregistrer une ligne | 0,3 à 0,8 s | |
| Retirer le projet | 7 s | |

- Traduction : 9 000 lignes par un modèle simulé instantané, soit environ 50 ms de travail du programme par ligne. Les 91 000 autres ont été remplies dans la base d'essai.
- L'essai lourd n'est pas dans la suite de tests. Celui de 33 000 lignes y est ; il ne la ralentit pas de façon sensible.

## Écarts au plan

- La recherche des noms était inutilisable à cette taille : corrigée aussi (deux requêtes suivent maintenant un index).
- App : après un refus, la case se croyait enregistrée et Entrée ne faisait plus rien. Corrigé pour toute erreur d'enregistrement.
- Terminal : après une pause, « encore 0 s » restait affiché pendant la requête suivante. Corrigé.

## Problèmes rencontrés

- `json_each` seul a fait choisir à SQLite un plan bien plus lent pour les indices : filtre `project_id` ajouté.
- Un test du menu échouait par moments : son aide prenait le premier fichier de verrou au nom du projet, et il y en a deux maintenant. Aide corrigée.
- `sigterm_and_sighup…` échoue sous `nohup`, qui fait ignorer SIGHUP : lancer la suite sans lui.

## Vérifications et limites

- fmt, Clippy avec et sans `--features cli` ; 1114 tests Rust avec, 931 sans (12 ignorés) ; typecheck, lint (0 erreur), 284 Vitest.
- Essai réel : menu dans un pseudo-terminal (pause après une minute, décompte, reprise, Ctrl+C pris en compte en 3 s au plus) ; page dans Chromium pendant un export du terminal.
- Non vérifié : vrai jeu, vrai modèle, Wolf à cette taille, app lancée, Windows.
- Noté, pas corrigé : les 50 ms par ligne (index à ajouter) ; une traduction lancée pendant un export de l'app n'est pas empêchée (CL-D8, comme avant).

## Prochaine session

- Relire la branche. Ensuite lot 3 du plan WB, sur l'accord de l'utilisateur.

---
*Journal partagé Codex / Claude — Hoshi2Star*
