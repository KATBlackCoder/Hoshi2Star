# Journal — 2026-12-24 — Plan CL, phase 2 : deux corrections après relecture

**Phase** : F5
**Statut** : ✅ Complété (PR à fusionner par l'utilisateur)
**Outil** : Claude (session cloud)
**Branche et commit de départ** : `feat/cl-phase-2` @ `0d1a275`
**Objectif / plan / story** : deux points relevés à la relecture de la PR #46 et approuvés par l'utilisateur (« Corrige les deux
points »), transmis par la session de relecture. Suite de `docs/journal/2026-12-24-cl-phase-2.md`.

---

## Corrections

### 1. `glossary translate` ne survivait pas à une erreur 524 (`0f87a44`)

- **Symptôme** : une demande de termes coupée par la passerelle était renvoyée telle quelle, puis la commande s'arrêtait (code 5). La
  relancer échouait au même endroit. `batch_size` des réglages était aussi ignoré : seule l'option `--batch-size` comptait.
- **Cause confirmée** : `chat` traite 524 comme une panne passagère ; CL-8 n'avait changé que `translate`.
- **Correction** : `LlmProvider::chat_batch(system, user, nombre)` rend `GatewayTimeout` dès le premier 524 et partage la mémoire de
  `llm/gateway.rs`. Le CLI garde le même fournisseur pour toutes ses demandes, coupe en deux, et compte un terme seul en échec.
  Les termes par requête sont bornés par le profil **et** par `batch_size`.
- **Preuve** : 4 tests du CLI et 5 tests unitaires vus rouges, puis verts. Essai réel, serveur simulé qui coupe au-delà de 6 termes :
  demandes de 20 (524), 10 (524), 5, 5, 5, 5, 1 ; 21 noms sur 21, code 0.

**Pour l'app** (`translate_selected`, même traduction des termes) :
- Avant, un 524 répété faisait perdre toute la sélection. Maintenant, la demande est coupée ; un terme coupé même seul est laissé
  sans traduction (noté dans le journal technique) et les autres sont enregistrés. Le message de fin compte les termes traduits.
- Un seul terme sélectionné garde son second essai (le premier peut échouer pendant le chargement du modèle).
- Trois termes seuls d'affilée arrêtent la demande, sans rien enregistrer, comme avant.
- `batch_size` ne borne pas les termes dans l'app : son comportement hors 524 ne change pas.
- `chat` lui-même n'a pas changé.

### 2. Ctrl+C n'arrêtait plus certaines commandes (`8abf2fa`)

- **Reproduit** dans un pseudo-terminal, base bloquée pour faire attendre `open` : sans scan avant, arrêt immédiat ; après un
  `glossary scan` dans le menu, `open` tournait encore 6 s après Ctrl+C. Même défaut en appel direct : `open --unpack` une fois le
  déchiffrement fini.
- **Cause confirmée** : tokio garde le signal pour toute la vie du processus, et plus rien ne l'écoutait.
- **Correction** : un seul fil surveille les signaux jusqu'à la fin. `signals::listen` rend une garde ; tant qu'elle vit, la commande
  s'arrête proprement. Sinon, le programme s'arrête tout de suite (code 130 pour Ctrl+C).
- **Preuve** : `tests/cli/stop.rs`, deux tests vus rouges puis verts, dont un dans un vrai terminal (`script`, Linux). Même essai manuel
  après correction : arrêt immédiat, code 130. Les tests d'arrêt propre de `translate` passent toujours.

## Fichiers modifiés

- `src-tauri/src/cli/{signals,run,glossary,projects}.rs`, `src-tauri/src/llm/provider.rs`,
  `src-tauri/src/core/terminology/{mod,translator}.rs`, `src-tauri/src/commands/terminology.rs`
- `src-tauri/tests/cli/{stop,glossary,main}.rs`
- `docs/cli.md`, `docs/cli-ia.md`, `docs/architecture.md`, ADR-011, `CHANGELOG.md`, `tasks/`

## Vérifications et limites

Sur le code de `0f87a44`, session cloud :

- `cargo fmt --check` : OK. `cargo clippy --locked --all-targets -- -D warnings`, sans puis avec `--features cli` : OK.
- `cargo test --locked` : 881 réussis, 0 échec, 12 ignorés. Avec `--features cli` : 947 réussis, 0 échec, 12 ignorés.
- `pnpm typecheck` : OK. `pnpm lint` : 0 erreur, 10 avertissements. `pnpm test` : 243 réussis.

**Non vérifié :** vrai pod ou vraie passerelle ; l'app relancée ; Ctrl+C sous Windows (code séparé, jamais compilé ici).

**Limite :** trois noms lents d'affilée arrêtent `glossary translate`, et le relancer peut s'arrêter au même endroit. Il faut alors
les écrire avec `glossary add`.

## Prochaine session

- Relecture et fusion de la PR #46 par l'utilisateur, puis CL-10.

---
*Journal partagé Codex / Claude — Hoshi2Star*
