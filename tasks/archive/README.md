# Archive du suivi

Sections retirées de `tasks/handoff.md` et `tasks/todo.md` le 2026-12-25 (plan WB, lot 0). Le texte n'a pas été réécrit : les statuts, les « en cours », les
branches et les « prochaines actions » sont ceux de l'époque. L'état vérifié ce jour-là est dans la colonne de droite ci-dessous. Pour agir, partir de
[handoff.md](../handoff.md) et de [todo.md](../todo.md), « Restes des plans archivés ».

Seuls les chemins des audits déplacés vers `docs/audit/` ont été corrigés dans ces textes.

## Fichiers

| Fichier | Contenu |
|---|---|
| [handoff-2026-12.md](handoff-2026-12.md) | Plans CV, CU, CM, MI, phase 1 et validation du plan CL. Tous fusionnés. |
| [handoff-2026-11.md](handoff-2026-11.md) | Déchiffrement Wolf (UWF) et audit des doublons (DD). Tout est fusionné. |
| [handoff-2026-10.md](handoff-2026-10.md) | Analyse complète, lots R1 et R2, Wolf (RW, WR, WR-E6, UW, WF), export de debug, audit du front, étude Bakin. |
| [todo-2026-12.md](todo-2026-12.md) | Plans GS, CV, CU, CM et MI. Terminés. |
| [todo-2026-11.md](todo-2026-11.md) | Plans UWD, UWF et DD. Terminés, sauf DD V2, V4 et V5. |
| [todo-2026-10.md](todo-2026-10.md) | Plans FP, FE, WF, UW, EX, DX, WR, WR-E6, et plans détaillés R1, R2, RW0 et RW. |
| [todo-2026-06-a-09.md](todo-2026-06-a-09.md) | De juin à septembre : premières fonctions, remédiation de l’audit du 2026-07-01, recherche, pack `.h2s`, installation BMAD. |

## Sections marquées « en cours », « à faire » ou sans suite : état vérifié le 2026-12-25

Vérifié sur GitHub (état des PR) et dans le code.

| Section | État réel |
|---|---|
| RW0, R1, R2a, R2b | Fusionnés : PR #11, #10 et #12. Reste : étape 7 de R2 et suivis mineurs, dans `todo.md`. |
| RW, WR, WR-E6, taille de police Wolf | Fusionnés : PR #13, #16, #18 et #17. |
| DX | Fusionné : PR #15, export de debug. |
| EX | Abandonné par l'utilisateur, remplacé par DX. Ses cases vides ne sont pas à faire. |
| UW, WF | Fusionnés : PR #23 et #27. UW-R fait par UWF-7 (PR #43). Reste : WF-7 et une partie d'UW-9, dans `todo.md`. |
| UWF, dont UWF-0 | Terminé. L'essai en jeu d'UWF-0 a été fait en UWF-V. |
| DD, lots L1 à L7 | Fusionnés : PR #34 à #40, cases jamais cochées. Reste : V2, V4 et V5, dans `todo.md`. |
| FE | Fusionné : PR #29 à #32, essai fait le 2026-10-30. D2 et D4 écartés. |
| Analyse complète, « une seule notification » | Faite par R1. Reste : session 2 bis (Wolf), dans `todo.md`. |
| Bakin sous Linux | Étude close le 2026-10-26. L'implémentation attend la fin de Wolf : « Études REA », dans `todo.md`. |
| Stats de segments, tokenizer groupe G, prompts en TOML | Terminés : toutes leurs cases sont cochées. |
| Phase 7, tests du front | Terminée : cases du plan jamais cochées, tests présents. |
| Mise à jour automatique, « secrets non ajoutés » | Fait : releases signées depuis la v0.4.4. Reste : essai de bout en bout. |
| « Commit/push/release en attente » (Wolf, pack `.h2s`, juillet) | Publiés dans les versions v0.4.8 à v0.5.0. |

## Table des sections

**[handoff-2026-12.md](handoff-2026-12.md)**

- En-tête du fichier au 2026-12-25
- Une fin visible, et relire dans le menu (2026-12-25, Claude, session cloud) · plan CV, fusionné, à essayer
- Corrections du menu et dossier des jeux (2026-12-25, Claude, session cloud) · plan CU, fusionné, à essayer
- Menu complet de `hoshi2star-cli` (2026-12-24, Claude, session cloud) · plan CM, fusionné, à essayer
- Marques inventées par le modèle (2026-12-24, Claude, session cloud) · plan MI, fusionné
- Phase 1 fusionnée et essayée (2026-12-24, Claude) · CL-0 à CL-3
- Plan validé (2026-12-24, Claude, session locale) · CL : terminal principal, app simple et facultative

**[handoff-2026-11.md](handoff-2026-11.md)**

- Implémentation UWF (2026-11-18, Claude, session cloud) · UWF-1 à UWF-6 faits et fusionnés
- Analyse (2026-11-18, Claude, session locale) · intégrer unwolf (objectif 2)
- Audit (2026-11-17, Claude, session locale) · doublons et répétitions, front et back

**[handoff-2026-10.md](handoff-2026-10.md)**

- Audit (2026-10-29, Claude, session locale) · front-end : défilement, re-rendus, doublons
- En cours (2026-10-29, Claude) · WF : skipper les textes Wolf non traduisibles
- Analyse (2026-10-29, Claude) · textes Wolf extraits, trois jeux comparés
- Terminé (2026-10-28 → 2026-10-29, Claude) · UW : Wolf lu depuis le `Data/` déchiffré par UberWolf, PR #23 fusionnée
- Terminé (2026-10-28, Claude) · libellés de terminologie traduits, PR #20 fusionnée
- En cours (2026-10-27, Claude) · WR-E6 : retours à la ligne Wolf côté LLM
- Terminé (2026-10-27, Claude) · RW (Wolf), fusionné par la PR #13
- En cours (2026-10-27, Claude) · WR : retour à la ligne Wolf à l'export
- Abandonné (2026-10-27, Claude) · EX : export d'essai
- En cours (2026-10-26, Claude) · Bakin sous Linux (étude locale, hors produit)
- En cours (2026-10-26, Claude) · R2b
- En cours (2026-10-26, Claude) · R2a
- En cours (2026-10-25, Claude) · RW0 puis R1
- Session 3 (2026-10-25, Claude) · reprise
- Session 2 (2026-10-25, Claude) · reprise
- Dernier point atteint
- Vérifications
- Prochaine action exacte

**[todo-2026-12.md](todo-2026-12.md)**

- Plan GS · un glossaire simple (2026-12-25)
- Plan CV · une fin visible, et relire dans le menu (2026-12-25)
- Plan CU · corrections après le premier essai du menu, et dossier des jeux (2026-12-25)
- Plan · CM : menu complet de `hoshi2star-cli` (2026-12-24, Claude, session cloud) · périmètre approuvé par l'utilisateur (« Lance l'amélioration », puis « oui envoie » pou…
- Plan · MI : marques inventées par le modèle (2026-12-24, Claude, session cloud) · approuvé par l'utilisateur (« Lance la correction »)

**[todo-2026-11.md](todo-2026-11.md)**

- Plan · UWD : dialogue de déchiffrement Wolf, arrêt et erreurs (2026-11-19, Claude) · VALIDÉ par l'utilisateur le 2026-11-19 ; fait, PR #44 fusionnée le 2026-11-19 (`8135a…
- Plan · UWF : déchiffrer un jeu Wolf dans l'app avec unwolf (2026-11-18, Claude ; relu par Fable le 2026-11-18) · VALIDÉ par l'utilisateur le 2026-11-18 (UWF-D1 à UWF-D10 …
- Plan · DD : mise en commun des doublons, front et back (2026-11-17, Claude ; relu par Fable le 2026-11-17) · VALIDÉ par l'utilisateur le 2026-11-17 (DD-D1 à DD-D8 et poin…

**[todo-2026-10.md](todo-2026-10.md)**

- Plan · FP : préfixe de visage Wolf `@N⏎` ancré en tête (2026-10-30, Claude) · VALIDÉ par l'utilisateur (« corrige @1 ») ; FP-1 à FP-6 faits en session cloud, PR #33 fusio…
- Plan · FE : lots P2, P3, P5, P6 de l'audit front-end (2026-10-29) (Claude, session cloud)
- Plan · WF : skipper les textes Wolf non traduisibles, règles dans `engines/wolf/filter.rs` (2026-10-29, Claude) · PLAN VALIDÉ le 2026-10-29 (WF-D1 à WF-D6 = recommandatio…
- Plan · UW : Wolf lu depuis le `Data/` déchiffré par UberWolf (2026-10-28, Claude) · PLAN VALIDÉ le 2026-10-28 (UW-D1 à UW-D8 = recommandations) ; implémentation confiée à…
- Analyse complète de l'app (2026-10-25) · SESSIONS 1 À 3 FAITES, Wolf (2 bis) à faire
- Lots de fiabilisation R : plans détaillés
- Plan · EX : export d'essai, segments traduits seulement (2026-10-27, Claude) · ABANDONNÉ le 2026-10-27 (décision utilisateur), aucun code
- Plan · DX : export de debug pour tester en jeu (2026-10-27, Claude) · PLAN VALIDÉ le 2026-10-27 (DX-1 à DX-3 = défauts) ; implémentation en cours sur `feat/dx-debug-expor…
- Plan · WR : retour à la ligne des textes Wolf à l'export (2026-10-27, Claude) · PLAN VALIDÉ le 2026-10-27 (WR-E0 à WR-E6 = recommandations) ; repris le 2026-10-27 ; WR-1 …
- Plan · WR-E6 : ne plus imposer au LLM les retours à la ligne des messages Wolf (2026-10-27, Claude) · PLAN VALIDÉ le 2026-10-27 (E6-E1 à E6-E6 = recommandations) ; E6-1 à…
- Plan détaillé RW, retiré de la section « Backlog »

**[todo-2026-06-a-09.md](todo-2026-06-a-09.md)**

- Installation BMAD pour Codex et Claude · 2026-09-21
- ✅ Feature · Pack d'échange `.h2s` (partage/reprise de projet) (2026-07-07) · TERMINÉE (code + vérif live), commit/release en attente
- ✅ Fix · Wolf : ordre @N/taille de police (2026-07-05) · TERMINÉE
- ✅ Fix · Wolf v3.x unpacked : version guess + encoding mismatch (2026-07-05) · TERMINÉE
- ✅ Feature · Recherche globale projet (concordance search) (2026-07-04) · TERMINÉE
- ✅ Tokenizer · name box `\n<Name>` : nom traduisible, structure protégée (2026-07-04) · TERMINÉE
- ✅ Backlog trio : TM doublons · QA live glossaire · ESLint 10 (2026-07-04)
- ✅ Feature · Auto-updater (tauri-plugin-updater) · TERMINÉE (code)
- ✅ Phase 8 · Centraliser le dispatch moteur (OCP) · TERMINÉE
- ✅ Phase 6 · DRY backend + UI · TERMINÉE
- ✅ Phase 7 · Couverture de tests front + intégration · TERMINÉE
- ✅ Phase 5 · Cohérence #8 (Option 2) + alignements doc/valeurs · TERMINÉE
- ✅ Phase 4 · Correctness du moteur QA (P2, faux résultats) · TERMINÉE
- ✅ Phase 3 · Robustesse des promesses UI (P1, silencieux) · TERMINÉE
- ✅ Phase 2 · Éliminer les paniques des parsers binaires Wolf (P1, crash) · TERMINÉE
- ✅ Phase 1 · Réinjecter les Common Events Wolf à l'export (P0, perte de données) · TERMINÉE
- Complétées (session 2026-06-17/18)
- Complété · MV/MZ placeholder codes custom + GameTitle (2026-06-19)
- Complété · Debug Extraction universelle (2026-06-19)
- En cours · Stats de segments (2026-06-26)
- En cours · Tokenizer Groupe G + \# (2026-06-26)
- Complété · Export ZIP (2026-06-26)
- Complété · Font size MV/MZ (\\FS[N]) (2026-06-27)
- En cours · Externalisation des prompts LLM vers TOML
