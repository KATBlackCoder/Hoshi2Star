# Journal — 2026-12-24 — CL-10, essai complet du CLI avec Ollama

**Phase** : F5
**Statut** : 🔄 En cours (parcours complet réussi sur le petit jeu de test ; vrai jeu et pod pas essayés)
**Outil** : Claude (session locale)
**Branche et commit de départ** : `main` @ `de4ec2e`
**Objectif / plan / story** : plan CL, CL-10 ; vérifier aussi la correction MI (PR #47) avec un vrai modèle

---

## Ce qui a été fait

- CLI recompilé par l'utilisateur (39,7 s), puis parcours complet sur une copie neuve de `src-tauri/tests/fixtures/mv_mz/mz`, avec une
  base séparée : `open`, `models`, `glossary scan` / `translate` / `edit`, `translate`, `segments`, `qa`, `set`, `export`.
- Modèle : `gemma4:e4b` (Ollama, GPU local), ja → en, 20 lignes par requête, profil `balanced`.

## Résultats

| Étape | Résultat |
|---|---|
| Noms | 21 / 21, 31 s chargement compris ; 1 faux (`魔法使いリン` → « Maho-Toshi Rin »), et `リン` → « Lynn », incohérent |
| Lignes | 34 / 34 en 28 s, 0 échec signalé, aucune marque `⟦…⟧` |
| Contrôle | 1 critique (`context_leak`), 2 avertissements de terminologie |
| Export avant correction | refusé, code 4 (`export_critical_qa`) |
| 4 lignes reprises avec `set` | 34 / 34 sans erreur |
| Export | zip de 5 fichiers |

- Zip comparé au jeu d'origine, valeur par valeur : seuls les textes attendus changent, structure identique, `\V[1]` gardé.
- Restent en japonais, sans que ce soit une erreur : le nom de carte (option désactivée par défaut), des noms internes de
  l'éditeur et un argument de plugin (`表示`).

## Problèmes rencontrés

- **Phrase voisine recopiée, acceptée pendant la traduction.** `ようこそ、旅人よ！` → `Welcome, traveler! Your gold is \V[1]Gold.`, comme au
  premier essai. `translate` annonce 0 erreur et enregistre un score de 100 ; `qa` donne 40, critique, et bloque l'export.
  Cause confirmée dans le code : `llm/split.rs` ne contrôle une réponse que par `Tokenized::restore` ; `context_leak` n'est
  cherché que par `core/qa.rs::check_with_context`. La ligne n'est donc jamais redemandée au modèle.
  Pas corrigé. Piste : refuser et redemander, comme pour les marques inventées.
- La règle des marques (PR #47) tient sur cet essai (`セーブしますか？` → `Save?`). Un seul essai : ce n'est pas une mesure.

## Décision de l'utilisateur

- L'IA règle et lance ; elle ne corrige pas les traductions (trop de tokens). Les reprises faites à la main dans cet essai ne sont
  donc pas le parcours normal. `docs/cli-ia.md`, `tasks/todo.md` et `tasks/lessons.md` mis en accord.

## Vérifications et limites

- Aucun code modifié, aucun test lancé.
- Non vérifié : zip essayé dans RPG Maker, vrai jeu, pod, app ouverte pendant un run, Windows.
