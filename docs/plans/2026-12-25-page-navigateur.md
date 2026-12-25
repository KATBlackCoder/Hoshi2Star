# Plan WB — Lire et corriger dans le navigateur, servi par `hoshi2star-cli`

**Date :** 2026-12-25 — Claude (session locale)
**Statut :** direction choisie par l'utilisateur le 2026-12-25 ; rien n'est codé.
**Départ :** les huit corrections du menu sont fusionnées (PR #50, `ffdc7e5`). Commencer après leur essai par l'utilisateur.
**Remplace :** CL-11 et CL-12 (phase 4 du plan CL, `tasks/todo.md`), et la question restée ouverte dans CL-D18.

## But

> « pourquoi ne pas utilise la partie site web comme interface directement au lieu de faire un app »

Le terminal traduit. Une page dans le navigateur sert à lire, corriger et suivre. Un seul programme à compiler et à lancer.

Parcours visé :

1. Dans le menu d'un jeu, choisir « Ouvrir dans le navigateur ».
2. La page s'ouvre sur ce jeu.
3. Corriger une ligne ou un nom ; c'est enregistré tout de suite.
4. Revenir au terminal et faire le zip. Fermer la page n'arrête rien.

## Ce qui existe (lu dans le code à `37d8a9c`)

- `localhost:1420` est le serveur de développement de Vite. Il n'envoie que les écrans : les données passent par `invoke()`, qui n'existe que dans
  la fenêtre Tauri. Node ne peut donc pas remplacer l'app. **C'est le programme Rust qui doit servir la page.**
- L'app déclare 58 commandes. Une vingtaine de fichiers de `src/` importent `@tauri-apps`.
- `SegmentGrid.tsx` (541 lignes) et `TerminologyWorkspace.tsx` (614 lignes) dépendent des stores et des événements de l'app. Les reprendre tels quels
  ferait entrer presque toute l'app dans la page.
- Déjà utilisables sans fenêtre : `list_projects_core`, `fetch_project_stats`, `list_project_segments`, `preview_project`,
  `update_segments_core`, et `repository::list` / `upsert_translation` pour les noms.
- Le verrou de projet accepte déjà la correction d'une ligne traduite pendant une traduction, et refuse celle d'une ligne en attente (CL-D9).
- `hyper` 1, `tower` et `tower-http` sont déjà dans `Cargo.lock`, amenés par d'autres dépendances. `axum` n'y est pas.

## Décisions

- **WB-D1. Serveur dans `hoshi2star-cli`**, avec `axum`, derrière la fonctionnalité `cli`. L'app et son installateur ne changent pas. Node sert à
  fabriquer la page, jamais à la faire tourner.
- **WB-D2. Une petite page à part**, dans `src/web/`, avec sa propre entrée Vite. Elle reprend les composants de `src/components/ui/`, les couleurs, les
  types et les fonctions sans dépendance à l'app (surlignage des codes, niveaux de score). Elle n'importe jamais `@tauri-apps` ni les stores.
- **WB-D3. Première version : trois écrans.** Lignes, Noms, Avancement, plus le choix du projet. Traduire, exporter, ouvrir un jeu, retirer un projet et
  changer les réglages restent dans le terminal.
- **WB-D4. Aucune règle métier dans le serveur.** Il appelle les mêmes cœurs que le terminal et l'app. L'export reste aussi strict.
- **WB-D5. Suivi par relecture toutes les 2 s**, seulement quand l'onglet est visible. La base et le verrou suffisent, même si la traduction tourne dans un
  autre terminal ou dans l'app. Pas de WebSocket.
- **WB-D6. Une ligne changée ailleurs n'est pas écrasée.** La page envoie le texte qu'elle affichait. S'il a changé, l'écriture est refusée et les
  deux textes sont montrés.
- **WB-D7. L'app reste**, sans nouvelle fonction, tant que la page ne la remplace pas dans l'usage réel. Son retrait serait une autre décision, car
  d'autres personnes peuvent utiliser la version publiée.

## Sécurité

Une page locale n'est pas privée par nature : tout site ouvert dans le navigateur peut envoyer des requêtes vers `127.0.0.1`.

1. Écoute sur `127.0.0.1` seulement, port libre choisi par le système. Aucune option pour l'ouvrir au réseau.
2. **Ticket d'ouverture** aléatoire, placé après `#` dans l'adresse : il n'est pas envoyé avec la requête de la page. Il sert une fois, dans la minute, puis la page
   reçoit une clé de session. Un ticket resté dans l'historique ou la liste des processus ne vaut plus rien.
3. La clé de session est gardée par l'onglet (`sessionStorage`) et envoyée dans l'en-tête `Authorization`. Pas de cookie.
4. Chaque requête est refusée si `Host` n'est pas exactement `127.0.0.1:<port>`, ou si `Origin` est présent et différent. Aucun en-tête CORS.
5. Politique de contenu : scripts, styles, polices et connexions du programme seulement ; affichage dans un cadre interdit.
6. Les textes du jeu et du modèle sont affichés comme du texte, jamais comme du HTML.
7. La clé API n'est ni lue, ni affichée, ni modifiable. La page ne reçoit aucun chemin de fichier à ouvrir et ne change pas l'adresse du serveur.
8. Taille des requêtes et nombre de lignes par réponse limités.

## Routes

Toutes en JSON, sous `/api/`, avec la clé de session, sauf la première.

| Route | Rôle | Cœur appelé |
|---|---|---|
| `POST /api/session` | Échanger le ticket contre la clé | nouveau |
| `GET /api/projects` | Projets et avancement | `list_projects_core`, `fetch_project_stats` |
| `GET /api/projects/{id}/status` | Avancement, occupé ou non | `fetch_project_stats`, `ProjectLock::is_busy` |
| `GET /api/projects/{id}/segments` | Lignes : page, état, recherche | `list_project_segments` |
| `GET /api/projects/{id}/check` | Lignes bloquées et signalées, avec la raison en mots simples | `preview_project`, `cli/reasons.rs` |
| `PUT /api/projects/{id}/segments/{segment}` | Corriger une ligne | `update_segments_core` |
| `GET /api/projects/{id}/terms` | Noms : page, recherche | `repository::list` |
| `PUT /api/projects/{id}/terms/{term}` | Corriger un nom | cœur utilisé par « Relire les noms » |

Erreurs : `{ "error": { "code", "message" } }`, avec les mêmes codes que `--json` (`project_busy`…). 401 sans clé, 403 pour un mauvais `Host` ou `Origin`,
409 si la ligne a changé ou attend une traduction.

`check` relit tout le projet : il est appelé à l'ouverture du filtre et après une correction, jamais toutes les 2 s.

## Écrans

- **Lignes** (accueil) : texte du jeu à gauche, traduction à droite, modifiable sur place. Filtres « Toutes », « À corriger » (avec leur nombre), « Signalées »,
  « Non traduites », et une recherche. La raison est écrite sous la ligne. `Entrée` enregistre et passe à la suivante, `Maj+Entrée` ajoute un
  retour à la ligne, `Échap` annule.
- **Noms** : nom japonais, traduction, nombre de lignes concernées. Après une correction : « N lignes déjà traduites contiennent ce nom », avec un lien
  vers ces lignes. Rien n'est réécrit automatiquement.
- **Avancement** : barre, nombre de lignes, « Traduction en cours » ou « Rien en cours », et ce qu'il reste à faire dans le terminal.
- Page fermée côté terminal : « Le programme est arrêté. Relance-le depuis le terminal. » Une saisie non enregistrée reste à l'écran.
- Français et anglais, selon le réglage existant. Clair et sombre. Utilisable au clavier.

## Dans le terminal

- Menu d'un jeu : « Ouvrir dans le navigateur ». Le serveur tourne à côté du menu, sur son propre fil, et s'arrête avec lui. Le menu reste utilisable : on peut
  lancer « Tout faire » et regarder la page.
- Commande `hoshi2star-cli web [projet]` : même page, sans menu, jusqu'à Ctrl+C. `--no-open` affiche l'adresse sans ouvrir le navigateur.
- Si le navigateur ne s'ouvre pas, l'adresse est affichée.
- « Quitter » pendant que la page est ouverte : le menu prévient qu'elle ne pourra plus enregistrer.
- Ctrl+C garde son sens actuel : pendant une traduction, il arrête la traduction, pas la page.

## Lots

**Lot 1 — Serveur et lecture seule (une PR)**
- [ ] **WB-1.** ADR-012 : pourquoi une page servie par le terminal, ce qui est rejeté (serveur Node, conversion complète de l'app).
- [ ] **WB-2.** Fabrication de la page : entrée Vite séparée, sortie `dist-web/` (hors Git), fichiers inclus dans le programme. Sans cette page, `cargo build` et
  `cargo test` doivent quand même réussir, et le programme dit comment la fabriquer. Une seule commande pour l'utilisateur, par exemple `pnpm cli:build`,
  avec les mêmes limites de charge que sa commande actuelle. Vérifier comment l'outil choisi se comporte en mode debug : c'est celui qu'il compile.
- [ ] **WB-3.** `src-tauri/src/web/` : serveur, ticket, session, contrôles, routes de lecture.
- [ ] **WB-4.** Commande `web` et entrée du menu.
- [ ] **WB-5.** Écrans Lignes et Avancement, en lecture seule.

**Lot 2 — Corrections (une PR)**
- [ ] **WB-6.** Correction d'une ligne, refus si elle a changé ou attend une traduction, liste « À corriger ».
- [ ] **WB-7.** Écran Noms et correction d'un nom.
- [ ] **WB-8.** Documentation : `docs/cli.md`, `docs/cli-ia.md`, `docs/architecture.md`, `CHANGELOG.md`, journal.

**Essai par l'utilisateur**
- [ ] **WB-9.** Sur le petit jeu, puis sur un vrai jeu : corriger dans la page jusqu'au zip. Noter chaque retour à l'app et sa raison. C'est ce qui décidera de la
  suite pour l'app (WB-D7).

## Vérifications

- **Sécurité :** sans clé, mauvaise clé, ticket utilisé deux fois, ticket expiré, mauvais `Host`, mauvais `Origin`, requête trop grande ; la clé API n'apparaît
  dans aucune réponse ; un texte contenant du HTML s'affiche tel quel.
- **Données :** correction pendant une traduction, ligne en attente refusée, ligne changée ailleurs refusée, ligne d'un autre projet refusée.
- **Terminal :** la page et « Tout faire » en même temps ; Ctrl+C pendant une traduction ; fermeture de l'onglet ; port libéré à la sortie.
- **Page :** tests Vitest des trois écrans ; un test qui échoue si `src/web/` importe `@tauri-apps` ; aperçu réel dans un navigateur, clair et sombre.
- **Taille :** lecture et recherche sur un projet d'essai d'environ 20 000 lignes.
- **Contrôles habituels :** fmt, Clippy et tests Rust avec et sans `--features cli`, typecheck, lint, Vitest. Dans le cloud, jamais sur le PC de l'utilisateur.

## Risques

- **Compilation plus longue pour l'utilisateur** (page, puis Rust). À mesurer au lot 1.
- **Deux interfaces à entretenir** tant que l'app reste. Limité par WB-D7 : l'app ne reçoit plus que des corrections.
- **Traduction et serveur dans le même programme :** si le terminal se ferme, les deux s'arrêtent. Ce qui est traduit est gardé.
- **Plusieurs appelants des mêmes cœurs :** chaque changement se vérifie avec et sans `--features cli`.

## Hors de ce plan

Lancer une traduction ou un export depuis la page, accès depuis un téléphone ou un autre PC, compte ou mot de passe, retrait de l'app.
