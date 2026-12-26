# Journal — 2026-12-26 — Clippy : une erreur trop grosse

**Phase** : F5
**Statut** : corrigé, à vérifier dans le cloud
**Outil** : Claude (session locale)
**Branche et commit de départ** : `fix/clippy-open-refusal`, depuis `main` `d2ae401`
**Objectif / plan / story** : « Corrige Clippy » (utilisateur, 2026-12-26)

---

## Correction

- **Symptôme :** Clippy 0.1.100 avec `-D warnings` échoue sur `main` : `result_large_err`, `src-tauri/src/commands/project.rs:73` et `:92`.
- **Cause :** `OpenRefusal` portait un `Project` entier dans deux de ses variantes : chaque `Result` prenait cette place, même en cas de succès.
- **Correction :** `LanguageMismatch` et `CopiedGame` portent un `Box<Project>`. Messages, codes et comportement inchangés ; `cli/projects.rs` lit les champs comme avant.

## Vérifications et limites

- Lancé en local : `cargo fmt --check`, vert.
- **Non exécuté en local :** Clippy et tests Rust (cloud seulement).

## Prochaine session

- Lire le résultat du cloud, relire, puis fusionner sur l'accord de l'utilisateur.

---
*Journal partagé Codex / Claude — Hoshi2Star*
