# Journal — 2026-12-25 — Plan WB, lot 0 : ranger avant la page web

**Phase** : F5
**Statut** : ✅ Complété, à relire
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `claude/relaxed-bohr-io4l63` @ `4a48708`
**Objectif / plan / story** : `docs/plans/2026-12-25-page-navigateur.md`, WB-D15 et lot 0 (WB-0a à WB-0d) seulement. Aucun changement visible.

---

## Ce qui a été fait

- **WB-0a, déplacement pur de `commands/` vers `core/`** :
  - `core/projects.rs` : `list_projects_core`, `fetch_project_stats`, `delete_project_core` ;
  - `core/segments.rs` : `RESUMABLE_SEGMENT`, `containing`, `SegmentFilter`, `list_project_segments`, `check_segment_live`, `update_segment_core`,
    `update_segments_core`, `refuse_pending_segment`, `SEGMENT_PENDING_IN_RUN`, `SegmentEdit`, `EditRefusal` ; avec cinq tests ;
  - `core/terminology/save.rs` : `save_term_core`, `TermChange`.
- **WB-0b** : `tasks/handoff.md` passe de 659 à moins de 100 lignes, `tasks/todo.md` de 4 238 à 629. Le reste est dans `tasks/archive/`, avec un index
  qui donne l'état réel des sections restées « en cours ».
- **WB-0c** : six fichiers d'audit déplacés dans `docs/audit/`, chemins corrigés dans dix documents. Aucun lien dans le code.
- **WB-0d** : `docs/architecture.md`, avec la règle « une action utilisée par deux interfaces vit dans `core/` ».

## Décisions prises

- **`save_term_core` ajouté à la liste du plan.** Le plan demandait de la revoir après GS : l'écran Noms devra ajouter et corriger un nom, et cette fonction
  n'était utilisée que par le terminal.
- **Laissés dans `commands/`** :
  - ouvrir, traduire, exporter, déchiffrer, scanner et traduire les termes (WB-D15) ;
  - `search_project_segments` : une seule interface, l'app. Elle partage `containing`, d'où sa visibilité `pub(crate)` ;
  - le test `test_counter_semantics_one_segment_per_status` : il contrôle aussi `fetch_source_files`, qui reste dans `commands/project.rs`. Le couper aurait
    changé le test.
- **`docs/prompt-remediation.md` reste à la racine de `docs/`** : c'est un prompt, pas un audit. Ses chemins sont corrigés.
- Dans les fichiers actifs, des statuts faux ont été corrigés : R2 et RW sont fusionnés (PR #12 et #13) ; trois points du Backlog sont faits et un l'est à
  moitié (`update_segment` note encore une ligne sans les termes du glossaire).

## Vérifications et limites

- Référence avant le lot : 1044 tests Rust avec `--features cli`, 916 sans, 244 Vitest. Après : 1044, 916 et 244, 0 échec, 12 ignorés. fmt, Clippy (deux
  versions), typecheck OK ; lint 0 erreur, 10 avertissements connus.
- `git diff --color-moved` sur le code : hors déplacements, seulement des imports, des chemins, `pub(crate)` sur `containing` et des commentaires de documentation.
- Aucun import de `commands/` ou de `cli/` dans `core/`.
- Textes archivés comparés par script aux fichiers de `4a48708` : aucune ligne perdue. Seules les dix lignes de statut citées plus haut diffèrent, dans
  `tasks/todo.md`, et la « prochaine action » du plan GS dans `tasks/handoff.md`. Dans les archives, seuls changent les chemins des audits (WB-0c) et des titres ajoutés (en-tête du fichier, plans détaillés R et RW).
- Liens Markdown contrôlés par script avant et après : aucun nouveau lien cassé. Restent 42 liens cassés **déjà avant**, tous dans
  `docs/audit/audit-mv-mz-ia-2026-09-05.md` : des chemins absolus d'une autre machine, avec des numéros de ligne de septembre.
- **Non exécuté** : app et terminal lancés à la main, Windows, vrai modèle.

## Prochaine session

- Relecture et PR par la session locale, puis lot 1 (WB-1 à WB-7) sur accord de l'utilisateur.

---
*Journal partagé Codex / Claude — Hoshi2Star*
