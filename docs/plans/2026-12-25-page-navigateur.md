# Plan WB — Lire et corriger dans le navigateur, servi par `hoshi2star-cli`

**Date :** 2026-12-25 — Claude (session locale)
**Statut :** direction choisie par l'utilisateur le 2026-12-25 ; lot 0 fusionné (PR #52), lot 1 fusionné (PR #53) et essayé sur le petit jeu, lot 1b (tableau) fusionné (PR #54) et essayé, lot 1c (exporter depuis la page) fusionné (PR #55), à essayer, lot 2 (Noms) fusionné (PR #56), à essayer, lots 3 (menu) et 4 (page plus claire) fusionnés le 2026-12-25 (PR #58), à essayer (`docs/journal/2026-12-25-wb-lots-3-4-menu-page.md`).
**Départ :** par le lot 0 (fusionné, PR #52), puis le lot 1. Le glossaire simple (plan GS) est fusionné (PR #51, `493316a`) et essayé. L'écran Noms reprend ses règles, déjà dans le cœur :
`core/terminology/names.rs` (ordre, contradictions) et `renamed.rs` (lignes à retraduire, lignes protégées). Les huit corrections du menu sont fusionnées (PR #50, `ffdc7e5`) et essayées : 34/34 lignes, zip valide.
**Remplace :** CL-11 et CL-12 (phase 4 du plan CL, `tasks/todo.md`), et CL-D18 : l'app n'est pas allégée, elle ne bouge plus (WB-D7).

## But

> « pourquoi ne pas utilise la partie site web comme interface directement au lieu de faire un app »

Le terminal fait travailler la machine ; la page, dans le navigateur, sert à lire et à décider (WB-D18). Une seule commande pour fabriquer le tout, un seul programme à lancer.

Parcours visé :

1. Lancer « Tout faire ». Des lignes bloquent : choisir « Corriger dans le navigateur ».
2. La page s'ouvre directement sur ces lignes, avec la raison de chacune.
3. Corriger ; c'est enregistré tout de suite.
4. Exporter depuis la page (lot 1c), ou revenir au terminal et appuyer sur Entrée : il contrôle et fait le zip. Fermer la page n'arrête rien.

La page s'ouvre aussi à tout moment depuis le menu, pour relire.

## Ce qui existe (lu dans le code à `ffdc7e5`, avant GS)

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
  React est gardé (choix confirmé le 2026-12-25) : Svelte ou Vue obligeraient à refaire et à entretenir en double les composants, le surlignage, les
  traductions et les tests, pour un gain faible sur une page locale. À revoir seulement devant un problème mesuré.
- **WB-D3. Première version : trois écrans.** Lignes et Avancement au lot 1, Noms au lot 2, plus le choix du projet. Exporter est
  ajouté au lot 1c (WB-D17). Traduire, retraduire, ouvrir un jeu, retirer un projet et changer les réglages restent dans le terminal.
- **WB-D4. Aucune règle métier dans le serveur.** Il appelle les mêmes cœurs que le terminal et l'app. L'export reste aussi strict.
- **WB-D5. Suivi par relecture toutes les 2 s**, seulement quand l'onglet est visible. La base et le verrou suffisent, même si la traduction tourne dans un
  autre terminal ou dans l'app. Les lignes affichées sont relues aussi, jamais celle en cours de saisie. Pas de WebSocket.
- **WB-D6. Une ligne changée ailleurs n'est pas écrasée.** La page envoie le texte qu'elle affichait. S'il a changé, l'écriture est refusée et les
  deux textes sont montrés. `update_segments_core` écrit aujourd'hui sans rien comparer : ajouter au cœur un texte attendu, facultatif, vérifié dans la
  requête d'écriture elle-même. Le terminal et l'app, qui ne l'envoient pas, ne changent pas.
- **WB-D7. L'app reste**, sans nouvelle fonction, tant que la page ne la remplace pas dans l'usage réel. Son retrait serait une autre décision, car
  d'autres personnes peuvent utiliser la version publiée.
- **WB-D8. Les noms suivent le plan GS.** Liste courte, noms liés regroupés, trois actions : corriger, ajouter, retirer. La page appelle les règles du cœur
  partagé et n'a pas les siennes. Demande de l'utilisateur : un glossaire simple, pas « comme dans un dictionnaire ».
- **WB-D9. Page incluse dans le programme avec `rust-embed`**, options `debug-embed` et `allow_missing`. Sans `debug-embed`, une compilation debug, celle de
  l'utilisateur, lirait la page sur le disque : elle pourrait ne plus correspondre au programme. `allow_missing` doit laisser compiler sans la page.
  Lu dans la documentation, à prouver par un test au lot 1.
- **WB-D10. Le verdict de la ligne d'abord, le contrôle complet ensuite.** `update_segments_core` renvoie déjà le résultat de la ligne : l'afficher aussitôt.
  Le contrôle du projet repart une seule fois, après quelques secondes sans correction, jamais deux en même temps. Il reste le seul à dire si l'export
  est possible, donc à afficher qu'il ne reste rien à corriger.
- **WB-D11. Annuler une correction.** Enregistrer une ligne écrit aussi dans la mémoire de traduction, commune à tous les jeux : une faute y resterait.
  « Annuler » rétablit la ligne, statut et score compris, et l'entrée de mémoire d'avant, ou retire cette entrée si elle n'existait pas. Refusé si la ligne ou la mémoire a changé
  depuis. L'ancienne traduction du modèle ne doit pas entrer en mémoire à cette occasion : elle passerait pour une correction à la main. Dernière
  correction de l'onglet seulement ; le serveur garde de quoi la défaire.
- **WB-D12. Le terminal et la page se suivent.** Demande de l'utilisateur : une bonne corrélation entre les deux, pour ouvrir la page facilement. Un choix du
  menu l'ouvre au bon endroit, là où on en a besoin. Le terminal attend la fin des corrections et reprend. Les deux emploient les mêmes mots.
- **WB-D13. « À corriger » a un seul sens**, celui de « Corriger les lignes bloquées » : erreurs critiques **et** lignes sans traduction. `preview_project` seul ne
  suffit pas, il ne relit pas les lignes vides. Partir de `cli/segments.rs::blocked`, avec des pages : il ne rend aujourd'hui qu'un nombre limité de lignes
  sans traduction. La page et le terminal affichent toujours le même nombre.
- **WB-D14. Le jeu affiché est toujours nommé.** Le terminal et la page lisent la même base ; la page n'a pas de copie. Elle reste sur son jeu quand le
  terminal passe à un autre : changer d'écran pendant une saisie serait pire. Son nom est en haut de chaque écran, avec le choix d'un autre jeu. Si le
  terminal attend des corrections sur un autre jeu, un bandeau le dit et propose d'y aller, sans perdre une saisie. Deux projets qui portent le même titre
  se distinguent par leur dossier, ici et dans le menu du terminal (vu à l'essai du 2026-12-25 : deux copies du même jeu, deux entrées identiques).
- **WB-D15. Rangement ciblé, pas de refactorisation générale.** Vérifié à `ffdc7e5` : `core/`, `llm/`, `engines/` et `db/` n'appellent ni `commands/`, ni
  `cli/`, ni Tauri ; cette séparation est bonne. Mais les actions partagées sont dans `commands/`, le dossier de l'app. On déplace seulement celles
  dont la page a besoin. Ouvrir, traduire et exporter y restent, comme `llm/pipeline.rs` et les moteurs : ils marchent. La page n'appelle ni ouvrir ni traduire ;
  pour exporter, elle passe par la fonction du terminal (WB-D17).
- **WB-D16. Les lignes sont dans un tableau.** Demande de l'utilisateur après son premier essai (2026-12-25) : sur 10 000 lignes, une suite de blocs est difficile à
  gérer ; un tableau permet de choisir combien de lignes afficher. Maquette montrée, puis acceptée. Colonnes : numéro, fichier, texte du jeu, traduction, état.
  25, 50, 100 ou 200 lignes par page, un numéro de page à taper, un fichier à la fois. Jamais toutes les lignes d'un coup : la page deviendrait lente.
  Seule la présentation change : correction, refus, annulation et contrôle restent ceux du lot 1.
- **WB-D17. Exporter depuis la page.** Demande de l'utilisateur après l'essai du tableau (2026-12-25) : « ajoute le fait de pouvoir export comme dans le cmd au web ».
  Même export que « Exporter le jeu » du menu : même fonction (`cli/quality.rs`, qui appelle `export_complete_project_core`), mêmes refus, mêmes avertissements, même
  fichier. Rien ne permet de passer outre un refus. La page ne choisit ni le dossier, ni le nom du fichier, ni une option. Traduire reste dans le terminal.
- **WB-D18. À chacun son rôle.** Demande de l'utilisateur (2026-12-25) : « voyons notre logique par rapport à la vraie utilité du Web et du cmd enfin que chacun est un vrai
  devoir ». Répartition proposée, puis acceptée. Constat : corriger, voir les lignes signalées, contrôler, suivre l'avancement et exporter existent des deux côtés.

  | Terminal : préparer et lancer | Page : lire et décider |
  |---|---|
  | Installer le modèle, régler | Lire les lignes |
  | Ouvrir un jeu, le retirer | Corriger |
  | Traduire, pendant des heures s'il le faut | Régler les noms (lot 2) |
  | Tout enchaîner, jusqu'au zip | Voir ce qui bloque et ce qui est signalé |
  | Obéir à une IA ou à un script | Voir où en est le jeu |

  - **Règle pour la suite :** une étape longue ou automatique va dans le terminal ; ce qui demande de lire, de choisir ou d'écrire va dans la page. Une nouvelle fonction n'est ajoutée que d'un côté.
  - **Exporter est la seule exception voulue :** « Tout faire » finit par le zip, et les corrections finissent dans la page. C'est la même fonction (WB-D17).
  - **Le terminal garde un secours :** sans navigateur (SSH, serveur), corriger et relire les noms y restent possibles, mais plus au premier niveau. Le secours ne reçoit plus de
    nouvelle fonction. Les commandes (`segments`, `set`, `qa`, `glossary`…) ne changent pas : une IA et les scripts s'en servent.
  - **Rejeté : lancer une traduction depuis la page.** Il faudrait aussi y mettre le modèle, les réglages et le choix du dossier : ce serait refaire l'app.

## Sécurité

Une page locale n'est pas privée par nature : tout site ouvert dans le navigateur peut envoyer des requêtes vers `127.0.0.1`.

1. Écoute sur `127.0.0.1` seulement, port libre choisi par le système. Aucune option pour l'ouvrir au réseau.
2. **Ticket d'ouverture** aléatoire, placé après `#` dans l'adresse : il n'est pas envoyé avec la requête de la page. Il sert une fois, puis la page
   reçoit une clé de session et l'efface de l'adresse. Resté dans l'historique ou la liste des processus, il ne vaut plus rien. Il expire après une minute
   quand le programme ouvre le navigateur. Une adresse affichée à copier (`--no-open`, ou navigateur qui ne s'ouvre pas : nouveau ticket) reste valable jusqu'à sa première
   utilisation ou l'arrêt du serveur.
3. La clé de session est gardée par l'onglet (`sessionStorage`) et envoyée dans l'en-tête `Authorization`. Pas de cookie. Recharger la page marche ; sans clé ou
   avec un ticket expiré, la page dit de la rouvrir depuis le terminal.
4. Chaque requête est refusée si `Host` n'est pas exactement `127.0.0.1:<port>`, ou si `Origin` est présent et différent. Aucun en-tête CORS.
5. Politique de contenu : scripts, styles, polices et connexions du programme seulement ; affichage dans un cadre interdit. Certains
   composants repris (`sonner`, zones de défilement) peuvent ajouter leurs styles à la volée : les vérifier ou s'en passer, sans assouplir la règle.
6. Les textes du jeu et du modèle sont affichés comme du texte, jamais comme du HTML.
7. La clé API n'est ni lue, ni affichée, ni modifiable. La page n'envoie jamais de chemin de fichier et ne change pas l'adresse du serveur.
   Après un export, elle affiche où est le zip ; « Ouvrir le dossier du zip » ne reçoit que le projet, et le programme retrouve le dossier lui-même (WB-D17).
8. Taille des requêtes et nombre de lignes par réponse limités.

## Routes

Toutes en JSON, sous `/api/`, avec la clé de session, sauf la première.

| Route | Rôle | Cœur appelé |
|---|---|---|
| `POST /api/session` | Échanger le ticket contre la clé | nouveau |
| `GET /api/projects` | Projets et avancement | `list_projects_core`, `fetch_project_stats` |
| `GET /api/projects/{id}/status` | Avancement, occupé ou non, jeu sur lequel le terminal attend | `fetch_project_stats`, `ProjectLock::is_busy`, état du menu |
| `GET /api/projects/{id}/segments` | Lignes : page, état, recherche | `list_project_segments` |
| `GET /api/projects/{id}/check` | Lignes à corriger et signalées, avec la raison en mots simples | `cli/segments.rs::blocked` (WB-D13), `cli/reasons.rs` |
| `GET /api/projects/{id}/segments/{segment}/context` | Lignes avant et après, personnage | contexte déjà calculé pour le modèle |
| `PUT /api/projects/{id}/segments/{segment}` | Corriger une ligne ; renvoie son verdict | `update_segments_core`, avec le texte attendu |
| `POST /api/projects/{id}/segments/{segment}/undo` | Annuler la dernière correction | nouveau, dans le cœur |
| `PUT /api/projects/{id}/position` | Retenir la dernière ligne lue ; rendue par `status` | nouveau, petit fichier du dossier de données |
| `POST /api/projects/{id}/export` | Exporter le jeu ; rend l'emplacement du zip et les avertissements (lot 1c) | `cli/quality.rs`, `export_complete_project_core` |
| `POST /api/projects/{id}/export/folder` | Ouvrir le dossier du zip sur ce PC (lot 1c) | `cli/opening.rs` |
| `GET /api/projects/{id}/terms` | Noms : liste courte, groupes, contradictions, recherche | règles de GS |
| `POST /api/projects/{id}/terms` | Ajouter un nom | règles de GS |
| `PUT /api/projects/{id}/terms/{term}` | Corriger un nom | règles de GS |
| `DELETE /api/projects/{id}/terms/{term}` | Retirer un nom, après confirmation | règles de GS |

Erreurs : `{ "error": { "code", "message" } }`, avec les mêmes codes que `--json` (`project_busy`…). 401 sans clé, 403 pour un mauvais `Host` ou `Origin`,
409 si la ligne a changé ou attend une traduction.

`check` relit tout le projet : il est appelé à l'ouverture du filtre et selon WB-D10 après des corrections, jamais toutes les 2 s.
Depuis le 2026-12-25 (essai du petit jeu) : aussi une fois à l'ouverture des lignes, si aucun résultat n'est connu et si rien ne tourne sur le jeu.

## Écrans

- **Partout :** nom du jeu en haut, choix d'un autre jeu, bandeaux « Traduction en cours » et « Le terminal attend sur… » (WB-D14).
- **Lignes** (accueil) : texte du jeu à gauche, traduction à droite, modifiable sur place. Filtres « Toutes », « À corriger » (avec leur nombre), « Signalées »,
  « Non traduites », et une recherche. La raison est écrite sous la ligne. `Entrée` enregistre et passe à la suivante, `Maj+Entrée` ajoute un
  retour à la ligne, `Échap` abandonne la saisie. `Entrée` est ignorée pendant une saisie japonaise (composition du clavier), ici comme dans les recherches et
  les noms. Après un enregistrement, « Annuler » reste proposé (WB-D11).
  - **Contexte :** personnage et fichier sur chaque ligne ; les lignes d'avant et d'après se déplient. Rien n'est inventé si le moteur du jeu ne donne pas
    le personnage ou l'ordre.
  - **Reprise :** la page rouvre sur la dernière ligne lue du projet. Le port change à chaque lancement et le navigateur sépare ses données par port :
    cette position est donc gardée par le programme, dans un petit fichier du dossier de données. Pas dans la base : une migration toucherait l'app.
- **Noms** : la liste courte de GS, une ligne par nom (`リン → Rin · 12 lignes`), les plus utilisés d'abord, noms liés regroupés. Les noms qui se
  contredisent (Lynn / Rin) sont en haut. Corriger sur place, ajouter, retirer. Une recherche retrouve les mots laissés de côté. Après une correction :
  « N lignes déjà traduites n'ont pas ce nom », avec un lien vers ces lignes. Les retraduire se fait dans le terminal, qui le propose au retour. Rien
  n'est réécrit automatiquement.
- **Avancement** : barre, nombre de lignes, « Traduction en cours » ou « Rien en cours », et ce qu'il reste à faire dans le terminal. Pendant une traduction, les
  autres écrans affichent un bandeau qui y mène. « Exporter le jeu » et son résultat y sont aussi (lot 1c).
- Page fermée côté terminal : « Le programme est arrêté. Relance-le depuis le terminal. » Une saisie non enregistrée reste à l'écran.
- Français et anglais, selon le réglage existant. Clair et sombre. Utilisable au clavier.

## Dans le terminal

Cette section décrit les lots 1 et 2. Le lot 3 change ensuite le menu du jeu (WB-D18, WB-14 à WB-16).

**Ouvrir la page, au bon endroit**

| Où | Entrée du menu | La page s'ouvre sur |
|---|---|---|
| Liste des projets | « Ouvrir dans le navigateur » | Choix du projet |
| Menu d'un jeu, premier niveau | « Ouvrir dans le navigateur » | Lignes, à la dernière position ; Avancement si une traduction est en cours ailleurs |
| « Tout faire » arrêté par des lignes bloquées | « Corriger dans le navigateur » | Lignes, filtre « À corriger » |
| « Voir les lignes signalées » | « Voir dans le navigateur » | Lignes, filtre « Signalées » |
| « Relire les noms », et noms à relire avant la traduction (lot 2) | « Relire dans le navigateur » | Noms |

- Pour suivre une traduction lancée dans ce terminal, ouvrir la page avant : le menu n'est pas disponible pendant qu'elle tourne. Le bandeau apparaît tout seul.
- Le projet et l'écran voulus sont gardés par le serveur avec le ticket. L'adresse ne contient que le ticket.
- Corriger dans le terminal reste possible partout : le navigateur est un choix de plus.

**Aller et retour**

- Après « Corriger dans le navigateur » pendant « Tout faire », le terminal affiche « Corrige dans la page, puis appuie sur Entrée pour continuer ». À
  Entrée, il refait le contrôle : s'il ne reste rien, il va jusqu'au zip ; sinon, il dit combien de lignes restent et repose la question. Échap arrête
  là, sans rien perdre.
- Même attente après « Relire dans le navigateur » (lot 2). Au retour, le terminal propose de retraduire les lignes qui n'ont pas un nom corrigé dans la page,
  avec la règle de GS : jamais celles corrigées à la main.
- La page dit quand il ne reste plus rien à corriger : « Reviens au terminal et appuie sur Entrée. »
- Le menu oublie son nombre de lignes bloquées dès que la page écrit : il n'affiche jamais un ancien compte. Le serveur tourne sur un
  autre fil : ce compte, aujourd'hui une simple `Cell`, doit devenir partageable, comme le jeu sur lequel le terminal attend.
- Quand la page nomme une action du terminal, elle prend le nom dans `cli/entries.rs`. Les raisons viennent de `cli/reasons.rs`. Pas de seconde liste.

**Un seul serveur par terminal**

- Le premier « Ouvrir » démarre le serveur, sur son propre fil ; il s'arrête avec le menu. Les suivants le réutilisent et ouvrent un onglet, avec un
  nouveau ticket : un onglet fermé par erreur se rouvre ainsi. Un programme ne peut pas remettre un ancien onglet au premier plan.
- Tant que le serveur tourne, le menu le rappelle en une ligne, avec le nom de l'entrée qui rouvre la page.
- Commande `hoshi2star-cli web [projet]` : même page, sans menu, jusqu'à Ctrl+C. Sans projet : choix du projet. `--no-open` affiche l'adresse sans ouvrir
  le navigateur.
- Si le navigateur ne s'ouvre pas, l'adresse est affichée.
- « Quitter » pendant que la page est ouverte : le menu prévient qu'elle ne pourra plus enregistrer.
- Ctrl+C garde son sens actuel : pendant une traduction, il arrête la traduction, pas la page. Ailleurs, il quitte le programme, donc la page aussi.

## Lots

**Lot 0 — Ranger avant de construire (une PR, aucun changement visible)**
- [x] **WB-0a. Actions partagées.** Déplacer de `commands/` vers `core/` les projets (`list_projects_core`, `fetch_project_stats`, `delete_project_core`) et les
  lignes (`list_project_segments`, `SegmentFilter`, `update_segment_core`, `update_segments_core`, `refuse_pending_segment`, `SegmentEdit`, `EditRefusal`), avec
  ce dont elles dépendent : `check_segment_live` (`commands/qa.rs`) et `RESUMABLE_SEGMENT` (`commands/translate.rs`). `commands/` garde les commandes Tauri, qui
  les appellent. Déplacement pur : ni comportement, ni requête, ni message changé ; les tests suivent leur fonction. Revoir la liste après GS. Aucun
  import de `commands/` dans `core/`.
- [x] **WB-0b. Suivi.** `tasks/handoff.md` (643 lignes) : garder le point de reprise, le travail en cours et ce qui reste à essayer. `tasks/todo.md` (4 220 lignes) :
  garder les plans actifs et non démarrés. Le reste va dans `tasks/archive/`, texte inchangé, avec un index. Des sections « En cours » datent
  d'octobre : vérifier leur état avant de les déplacer, et garder en tête de fichier ce qui n'est vraiment pas fini.
- [x] **WB-0c. Documents.** Les audits à la racine de `docs/` vont dans `docs/audit/`. Corriger tous les liens, y compris dans le code et les anciens journaux si c'est
  le seul changement ; aucun lien cassé.
- [x] **WB-0d. Carte du code** (`docs/architecture.md`) à jour, et règle ajoutée : une action utilisée par deux interfaces vit dans `core/`.

Un commit par point. Le code et les documents se relisent à part.

Fait et fusionné le 2026-12-25 (PR #52) : `docs/journal/2026-12-25-wb-lot-0-rangement.md` (écarts : `save_term_core` ajouté à WB-0a ; un test reste dans `commands/`).

**Lot 1 — Lire et corriger les lignes (une PR)**
- [x] **WB-1.** ADR-012 : pourquoi une page servie par le terminal, ce qui est rejeté (serveur Node, conversion complète de l'app). Dans
  `tasks/todo.md`, CL-11, CL-12 et CL-D18 renvoient à ce plan.
- [x] **WB-2.** Fabrication de la page : `vite.web.config.ts` avec sa propre racine, sortie `dist-web/` (à ajouter à `.gitignore`), incluse par WB-D9. Sans cette
  page, `cargo build` et `cargo test` réussissent, et le programme dit comment la fabriquer. Un seul script pour l'utilisateur, `pnpm cli:build` : la page,
  puis le CLI, avec les limites de charge de sa commande actuelle. Vérifier que modifier la page suffit à recompiler le CLI. `pnpm build` et l'app ne changent
  pas. Adapter `.github/workflows/cli.yml` si besoin.
- [x] **WB-3.** `src-tauri/src/cli/web/`, à côté des mots et des raisons qu'il partage avec le menu : serveur, ticket, session, contrôles, routes de lecture.
- [x] **WB-4.** Commande `web`, entrées du menu qui ouvrent le bon écran, attente et reprise de « Tout faire » (WB-D12). Dans la liste des projets, le
  dossier est ajouté quand deux titres sont identiques (WB-D14).
- [x] **WB-5.** Écrans Lignes et Avancement : filtres, recherche, contexte, reprise de la position.
- [x] **WB-6.** Correction d'une ligne : texte attendu (WB-D6), verdict puis contrôle (WB-D10), annulation avec la mémoire (WB-D11), saisie japonaise.
- [x] **WB-7.** Police : celle du système pour le japonais, Noto Sans JP (5,3 Mo) seulement si le japonais s'affiche mal sans elle. Noter la taille ajoutée au
  programme.
  Fait : police du système, japonais correct ; 2 Mo de plus dans le programme (71,6 à 73,7 Mo en `--release`), dont 0,38 Mo pour la page.
- [x] **WB-8.** Documentation : `docs/cli.md`, `docs/cli-ia.md`, `docs/architecture.md`, `CHANGELOG.md`, journal.

Commits séparés dans cet ordre, pour relire la sécurité et l'écriture à part des écrans.

**Lot 1b — Un tableau pour les lignes (une PR)**
- [x] **WB-11.** Tableau à la place des blocs, sur l'écran Lignes (WB-D16).
  - **Rangées serrées**, titres de colonnes toujours visibles, vrai `<table>`. Numéro : la place de la ligne dans le jeu, la même quel que soit le filtre.
    Le personnage reste visible. Traduction modifiable dans la case ; Entrée enregistre et va à la case du dessous. Dernière rangée : la page suivante, une
    fois la ligne enregistrée. Raison d'une erreur, conflit, refus et « Lignes autour » s'ouvrent sous la rangée. Fenêtre étroite : utilisable sans défilement de côté.
  - **Lignes par page :** 25, 50 (au départ), 100, 200. Choix gardé par le programme dans le dossier de données, comme la position, car le port change à
    chaque lancement. Changer ce nombre garde la même ligne à l'écran. Le serveur garde une limite, portée à 200.
  - **Pages :** « Page N sur M », numéro à taper, précédente, suivante. Un numéro trop grand mène à la dernière page.
  - **Un fichier à la fois :** liste des fichiers du jeu avec leur nombre de lignes, combinable avec les quatre filtres et la recherche. Le nombre
    de « À corriger » reste celui de tout le jeu (WB-D13), et la page dit quand la liste n'en montre qu'une partie.
  - **Saisies non enregistrées** gardées quand on change de page, de fichier ou de nombre de lignes.
  - Fait le 2026-12-25 : `docs/journal/2026-12-25-wb-lot-1b-tableau.md` (choix, écarts, mesures). Relu, fusionné (PR #54), essayé par l'utilisateur.
  - Mesurer sur environ 20 000 lignes avec 200 lignes affichées : ouverture d'une page, saisie, relecture toutes les 2 s.

**Lot 1c — Exporter depuis la page (une petite PR)**
- [x] **WB-12.** Bouton « Exporter le jeu » (WB-D17), nommé par `cli/entries.rs`.
  - **Où :** sur l'écran Avancement, et en bas de l'écran Lignes quand il ne reste rien à corriger, à côté de « l'export est possible ».
  - **Avant :** s'il y a des saisies non enregistrées sur ce jeu, la page dit combien et qu'elles ne seront pas dans le zip ; l'utilisateur choisit d'exporter ou de revenir.
  - **Pendant :** « Export en cours ». Un seul export à la fois, même avec deux clics ou deux onglets. Une correction refusée à ce moment garde sa saisie. Les autres écrans ne disent
    pas « Traduction en cours » : aujourd'hui, la page le dit dès que le projet est occupé.
  - **Réussi :** mêmes informations que la fin du menu : nombre de lignes, emplacement du zip, contenu identique au zip précédent, avertissements, comment jouer, et
    « Ouvrir le dossier du zip ». Si le dossier ne s'ouvre pas, son emplacement est affiché.
  - **Refusé :** la raison et le nombre de lignes, avec un bouton vers « À corriger ». Projet occupé : le dire, sans attendre sans fin.
  - **Une fois lancé, l'export va au bout**, même si l'onglet est fermé ou rechargé. Quitter le menu pendant un export : le terminal attend sa fin, ou prévient.
  - **Le zip est remplacé d'un seul coup.** Aujourd'hui, `commands/export.rs::write_zip` écrit directement par-dessus l'ancien : une coupure laisserait un zip abîmé.
    Écrire à côté puis renommer, comme `utils/atomic.rs`. Sert aussi à l'app et au terminal ; contenu du zip inchangé.
  - **« Tout faire » qui attend :** après un export depuis la page, Entrée dans le terminal reprend normalement et dit que le contenu est identique.
  - Les phrases qui envoient au terminal pour le zip (Avancement, bas de l'écran Lignes) proposent aussi la page. ADR-012, `docs/cli.md`, `docs/architecture.md` à jour.
- [x] **WB-13.** Numéro de page quand une recherche ne trouve rien : Entrée demande une position négative, refusée par le programme (`src/web/LinesScreen.tsx`, `go` du `Pager`).
  Trouvé à la lecture, reproduit par un test, corrigé (`src/web/rows.ts`).
  - Fait le 2026-12-25 : `docs/journal/2026-12-25-wb-lot-1c-export.md` (écarts, essais). Une différence : aucune correction n'est enregistrée depuis la page pendant son export.

**Lot 2 — Noms (une PR)**
- [x] **WB-9.** Écran Noms : corriger, ajouter, retirer, contradictions en haut. Entrée « Relire dans le navigateur », attente et proposition de
  retraduire au retour. Documentation complétée. Journal : `docs/journal/2026-12-25-wb-lot-2-noms.md`.
  - **Précisé en codant.** Corriger un nom ne change que ce jeu, l'ajout d'un nom retiré et le retrait valent pour tous : l'écran le dit. Écrire un nom prend le verrou du projet
    (refus `project_busy`) ; les commandes `glossary` et l'app ne changent pas. Une traduction changée ou retirée ailleurs n'est pas écrasée (`term_changed`, `term_removed`), un
    nom déjà traduit n'est pas écrasé par un ajout (`term_known`). `GET segments` accepte `term` : les lignes traduites sans ce nom.
  - **Au retour :** le menu garde les noms corrigés dans la page jusqu'à ce qu'il ait posé sa question, une seule pour tous. Oubliés en quittant le programme.
  - **Pas fait :** annuler une correction de nom (pas demandé au plan ; retaper l'ancienne suffit).

**Lot 3 — À chacun son rôle (une PR, après le lot 2)**

Après les noms, pas avant : « Relire et corriger » ouvrirait sinon une page où ils manquent.
- [x] **WB-14. Menu du jeu plus court.** Premier niveau : « Tout faire », « Relire et corriger dans le navigateur », « Exporter le jeu », « Plus d'options… », « Changer de projet », « Quitter ».
  - « Relire et corriger dans le navigateur » remplace « Relire et corriger… » et « Ouvrir dans le navigateur ». La page s'ouvre sur « À corriger » si des lignes bloquent, avec leur nombre dans
    l'entrée ; sinon, sur la dernière ligne lue. Plus d'entrée séparée « Corriger les lignes bloquées » au premier niveau.
  - « Voir l'avancement » disparaît du menu : une ligne au-dessus de la liste dit combien de lignes sont traduites et combien restent à corriger, quand ce nombre est connu. Le contrôle
    complet n'est pas relancé à chaque affichage du menu. La commande `status` reste.
  - « Plus d'options… », puis « Corriger sans navigateur… » : les quatre entrées actuelles de « Relire et corriger… », telles quelles.
  - La liste des projets garde « Ouvrir dans le navigateur ». Un seul projet ou plusieurs : rien d'autre n'y change.
- [x] **WB-15. Le navigateur en premier quand il faut décider.** Lignes qui bloquent pendant « Tout faire », et noms qui se contredisent avant la traduction : « dans le navigateur » est le
  premier choix, celui d'Entrée. Corriger ici reste proposé en dessous. Si le navigateur ne peut pas s'ouvrir, le terminal donne l'adresse et propose de corriger sur place.
- [x] **WB-16. Relire pendant la traduction.** Le menu n'est pas disponible pendant qu'elle tourne. Dans la question « combien de lignes ? », ajouter un choix « Tout traduire, et relire dans le
  navigateur » : la page s'ouvre, puis la traduction commence. Pas de question en plus, et les deux choix actuels ne changent pas. Une ligne qui attend sa traduction reste refusée (CL-D9).
- [x] **WB-17.** Textes de la page et du terminal qui nomment une entrée disparue : les corriger par `cli/entries.rs`. `docs/cli.md` présenté selon les deux rôles, `docs/cli-ia.md`, `docs/architecture.md`,
  ADR-012, `CHANGELOG.md`, journal.

**Lot 4 — Une page plus claire (même lancement que le lot 3, commits séparés)**

Demandé par l'utilisateur le 2026-12-25 : « améliorer du design en simple ». Seule la présentation change : correction, refus, annulation, contrôle, export et raccourcis restent les mêmes.
- [x] **WB-18. Accueil.** Barre d'avancement et pourcentage sur chaque jeu, en plus du nombre de lignes.
- [x] **WB-19. Menu du haut.** Nombre à côté des écrans quand il est connu (« Lignes · 12 à corriger »). Il ne lance pas de contrôle : le nombre vient du dernier contrôle complet (WB-D10), sinon rien.
- [x] **WB-20. Un seul code d'état** sur les écrans Lignes et Noms : couleur, icône et mot. Vert : bon ; orange : signalé ; rouge : à corriger ; gris : non traduit. Jamais la couleur seule.
- [x] **WB-21. Tableau plus calme.** Traduction bien visible, numéro et fichier plus discrets, trait de couleur à gauche de la ligne en cours. Autant de lignes à l'écran qu'avant, à peu près.
- [x] **WB-22. Avancement.** Trois chiffres (traduites, restantes, à corriger si connu), puis une seule action principale selon la situation.
- [x] **WB-23. Fin de l'export.** Encadré vert « Ton jeu est prêt », avec le bouton du dossier. Les avertissements restent visibles.
- Couleurs du thème existant (`src/theme.css`), composants de `src/components/ui/`. Pas d'animation, de police, de graphique, de dépendance ni de réglage en plus. L'app ne change pas.
- Contraste AA en clair et en sombre, clavier et fenêtre étroite vérifiés dans un vrai navigateur. Captures avant et après, en clair et en sombre, avec un jeu fabriqué, pour que l'utilisateur
  juge avant la fusion : `docs/journal/captures/wb-lot-4/`.

**Essai par l'utilisateur**
- [ ] **WB-10.** Après chaque lot, sur le petit jeu, puis sur un vrai jeu : corriger dans la page jusqu'au zip. Noter chaque retour à l'app et sa raison. C'est ce qui décidera de la
  suite pour l'app (WB-D7).

## Vérifications

- **Sécurité :** sans clé, mauvaise clé, ticket utilisé deux fois, ticket expiré, mauvais `Host`, mauvais `Origin`, requête trop grande ; la clé API n'apparaît
  dans aucune réponse ; un texte contenant du HTML s'affiche tel quel ; aucune erreur de politique de contenu dans le
  navigateur.
- **Données :** correction pendant une traduction, ligne en attente refusée, ligne changée ailleurs refusée, même pour deux écritures simultanées, ligne d'un
  autre projet refusée. Annulation : ligne et mémoire rétablies, entrée retirée si elle était nouvelle, refus si l'une a changé.
- **Accord :** même nombre « à corriger » dans la page, le menu et le refus de l'export, avec des lignes critiques, vides et les deux à la fois.
- **Terminal :** chaque entrée ouvre le bon écran ; « Tout faire » reprend jusqu'au zip après une correction dans la page, et redemande s'il en reste ; second
  « Ouvrir » sur le même serveur ; nombre de lignes bloquées à jour ; la page et « Tout faire » en même temps ; Ctrl+C pendant une traduction ; fermeture de l'onglet ; port libéré à la sortie.
- **Page :** tests Vitest des écrans, dont `Entrée` pendant une saisie japonaise ; un test qui échoue si `src/web/` importe `@tauri-apps` ; aperçu réel dans un navigateur, clair et sombre.
- **Taille :** lecture, recherche, suivi et contrôle complet mesurés sur un projet d'essai d'environ 20 000 lignes. Si le contrôle est long, la page le dit et
  reste utilisable.
- **Lot 0 :** même nombre de tests avant et après ; diff lu avec `git diff --color-moved` : seulement des déplacements, imports et visibilités ; textes archivés
  identiques aux anciens ; liens des documents vérifiés.
- **Jeu en cours :** changer de jeu dans le terminal, dans la page, et terminal en attente sur un autre jeu pendant une saisie.
- **Export (lot 1c) :** même zip que celui du terminal, octet pour octet ou à contenu égal ; refus avec lignes vides, critiques, et les deux ; projet occupé ; deux demandes en même temps ;
  onglet fermé pendant l'export ; écriture qui échoue : l'ancien zip est intact ; sans clé ou depuis un autre site : refusé ; aucun chemin envoyé par la page.
- **Rôles (lot 3) :** chaque ancienne action du menu a encore un chemin ; aucun texte ne nomme une entrée absente ; navigateur impossible à ouvrir : tout se corrige encore dans le terminal,
  jusqu'au zip ; page ouverte avant une traduction, correction pendant, puis zip ; commandes et `--json` inchangés.
- **Contrôles habituels :** fmt, Clippy et tests Rust avec et sans `--features cli`, typecheck, lint, Vitest. Dans le cloud, jamais sur le PC de l'utilisateur.

## Risques

- **Lot 0 :** un déplacement peut entrer en conflit avec un travail en cours. Rien d'autre ne tourne dans le cloud pendant ce lot.
- **Lot 1 plus gros** qu'une page en lecture seule, choix de l'utilisateur : il doit pouvoir s'en servir dès le premier lot.
- **Navigateur sous Windows :** ouverture jamais essayée.
- **Compilation plus longue pour l'utilisateur** (page, puis Rust). À mesurer au lot 1.
- **Deux interfaces à entretenir** tant que l'app reste. Limité par WB-D7 : l'app ne reçoit plus que des corrections.
- **Traduction et serveur dans le même programme :** si le terminal se ferme, les deux s'arrêtent. Ce qui est traduit est gardé.
- **Plusieurs appelants des mêmes cœurs :** chaque changement se vérifie avec et sans `--features cli`.

## Hors de ce plan

Lancer une traduction depuis la page (rejeté, WB-D18), télécharger le zip par le navigateur, accès depuis un téléphone ou un autre PC, compte ou mot de passe, retrait de l'app.
