# hoshi2star-cli : traduire un jeu depuis le terminal

Le programme fait tout le parcours : ouvrir un jeu, préparer le glossaire, traduire, contrôler, exporter. Il partage la
base et les réglages de l'app. Les deux peuvent être ouverts en même temps.

Une IA (Claude Code, Codex) suit [`docs/cli-ia.md`](cli-ia.md). Le choix du terminal est expliqué dans
[ADR-011](adr/ADR-011.md).

## Obtenir le programme

Linux seulement pour l'instant.

- **Déjà compilé** : sur GitHub, « Actions », « CLI », « Run workflow ». Télécharge l'artefact, puis extrais-le (`tar -xzf`).
- **Le compiler** (lourd ; il faut Node, pnpm et les bibliothèques de développement de Tauri). Une seule commande fabrique la
  [page du navigateur](#la-page-dans-le-navigateur), puis le programme qui la contient :

```bash
pnpm install && pnpm cli:build
```

Le programme se trouve dans `src-tauri/target/debug/`. La commande ménage la machine : deux tâches à la fois et priorité basse. Avec
`pnpm cli:build --release`, il est plus rapide mais plus long à fabriquer, et se trouve dans `src-tauri/target/release/`.
Il n'est pas dans l'installateur de l'app.
Compile l'app et le programme depuis le même commit : une version de l'app antérieure aux verrous les ignore.

## À chacun son rôle

| Le terminal prépare et lance | La page du navigateur sert à lire et à décider |
|---|---|
| Installer le modèle, régler | Lire et corriger les lignes |
| Ouvrir un jeu, le retirer | Régler les noms |
| Traduire, pendant des heures s'il le faut | Voir ce qui bloque et ce qui est signalé |
| Tout enchaîner, jusqu'au zip | Voir où en est le jeu |
| Obéir à une IA ou à un script ([commandes](#commandes)) | |

Exporter se fait des deux côtés : c'est la même fonction. Sans navigateur (SSH, serveur), tout peut encore être corrigé dans le terminal :
[Corriger sans navigateur](#corriger-sans-navigateur).

## Sans commande : le menu

Lance le programme seul, dans un terminal. Il pose les questions, tu réponds avec les flèches et Entrée. Aucune commande à
taper, aucune IA nécessaire.

```bash
./hoshi2star-cli
```

1. **La première fois**, le programme vérifie qu'un modèle est prêt. Sinon, il te guide (tu peux passer cette étape et y revenir par
   « Réglages ») :
   - Ollama pas trouvé : il montre la page de téléchargement et, sous Linux, la commande officielle. C'est toi qui l'installes, puis
     « C'est fait, réessayer ».
   - Ollama arrêté : il dit comment le démarrer, puis « Réessayer ».
   - Pas de modèle : il propose de télécharger `gemma4:e4b` (environ 6,6 Go, conseillé) ou `gemma4:e2b` (environ 4,6 Go, moins fiable).
     Il demande ton accord. Ctrl+C arrête le téléchargement, qui reprend au même endroit la fois suivante.
   - « Choisir un autre serveur » : LM Studio, OpenAI, Hugging Face, ou l'adresse d'un serveur que tu as déjà (un pod RunPod par exemple).
2. **« Ouvrir un jeu… »** : la première fois, le programme propose de créer le dossier des jeux, `Hoshi2Star/Jeux` dans ton dossier
   personnel. Mets-y une **copie** de chaque jeu, un dossier par jeu, puis « Réessayer ». Ensuite, choisis le jeu dans la liste, puis sa langue
   et celle de la traduction. « Autre dossier… » permet de coller le chemin d'un jeu rangé ailleurs.
3. **« Tout faire »** : le programme cherche les noms, les traduit, puis demande combien de lignes traduire.
   - Si deux noms se contredisent (`リン → Lynn`, mais `魔法使いリン → Rin the Wizard`), il les montre avant les lignes : « Relire dans le navigateur »,
     corrige l'un des deux ici, ou « Continuer ainsi ». Sans réponse, rien ne change.
   - « Tout traduire directement » : il traduit tout, contrôle, et écrit le zip dans le dossier du jeu, sans autre question.
   - « Choisir un nombre… » : il traduit ce nombre de lignes, te les montre (20 au plus), puis repose la question pour le reste.
   - « Tout traduire, et relire dans le navigateur » : la page s'ouvre, puis la traduction commence. Tu corriges les lignes au fur et à mesure qu'elles arrivent.
     Le menu, lui, n'est pas disponible pendant ce temps.
   - Si des lignes bloquent l'export, il montre les 10 premières et dit pourquoi, puis propose de les corriger : dans le navigateur (Entrée), ou ici. Ensuite il contrôle
     de nouveau, et écrit le zip quand plus rien ne bloque.
4. **La fin.** Entre deux traits : le jeu est traduit, le nombre de lignes, le chemin du zip et quoi en faire. Puis « Ouvrir le dossier du
   zip », « Retour au menu » ou « Quitter ». Si rien n'a changé depuis le dernier zip, c'est écrit : inutile de recommencer.

Le menu d'un jeu :

| Entrée | Contenu |
|---|---|
| « Tout faire » | Noms, traduction, contrôle, zip. |
| « Relire et corriger dans le navigateur » | La [page](#la-page-dans-le-navigateur), sur les lignes à corriger si on en connaît (leur nombre est alors dans l'entrée), sinon sur la dernière ligne lue. |
| « Exporter le jeu » | Le zip, si tout est traduit et sans erreur critique. |
| « Plus d'options… » | Corriger sans navigateur, options du jeu, une étape à la fois (noms, lignes), retirer ce projet de la liste. |
| « Changer de projet », « Quitter » | |

Juste au-dessus, une ligne dit où en est le jeu : `Lignes traduites : 1 200 sur 3 000 · 12 à corriger`. Le nombre à corriger n'est là que si un contrôle vient de le compter :
le menu n'en lance pas pour l'afficher.

Bon à savoir :

- Un jeu entier peut prendre des heures. **Ctrl+C** arrête proprement ; « Tout faire » reprend là où tu en étais.
- **« Retirer ce projet de la liste »** demande une confirmation. Perdu : les traductions du projet, ses noms traduits, ses options, la copie des
  fichiers d'origine. Gardé : le dossier du jeu, le zip, les lignes que tu as corrigées toi-même (mémoire de traduction), les noms partagés avec
  tous les projets. Refusé pendant une traduction de ce projet.
- **« dossier introuvable »** : le jeu a été déplacé, supprimé, ou son disque n'est pas branché. Rien n'est retiré tout seul : remets-le à sa
  place puis « Réessayer », ou retire le projet. Indiquer un nouvel emplacement n'est pas possible.
- Le dossier des jeux se change dans « Réglages ». Le programme n'y déplace, n'y copie et n'y efface aucun jeu. Un jeu un niveau plus bas
  (archive extraite) est trouvé ; un raccourci (lien) n'est pas suivi ; ce qui n'est pas reconnu est compté.
- Pour un jeu Wolf RPG empaqueté, il demande l'accord avant de déchiffrer, car cela change le dossier : travaille sur une copie.
- Hugging Face, OpenAI ou un serveur protégé demandent une clé API, à donner avant de lancer le programme
  ([Serveur et pauses](#serveur-et-pauses)).
- Échap revient en arrière, sauf pendant que tu écris un texte : laisse-le vide. « Quitter » termine le programme. Une touche tapée pendant une longue étape est oubliée (Linux, macOS). Les autres lignes du menu font une seule étape à la fois.

### Corriger sans navigateur

Un secours, pour une machine sans navigateur : « Plus d'options… », puis « Corriger sans navigateur… ». Il y a quatre entrées :

- **« Contrôler »** compte les erreurs et montre les lignes qui bloquent l'export.
- **« Corriger les lignes bloquées »** les propose une par une, avec celles sans traduction. La traduction actuelle est
  déjà écrite : modifie-la, puis Entrée. Vide ou inchangée, la ligne est laissée telle quelle. Garde les codes du jeu comme `\V[1]` : le programme
  dit lequel manque. Un texte sur plusieurs lignes se tape ligne par ligne.
- **« Voir les lignes signalées »** montre celles qui ne bloquent pas l'export (par exemple un nom traduit autrement que prévu). Garde-les, ou
  choisis-en une pour la corriger.
- **« Relire les noms »** : une liste courte, les plus utilisés d'abord, par exemple `リン → Rin · 12 lignes`. Un nom qui en contient un autre est
  juste en dessous (`└`). Choisis un nom pour le corriger ou le retirer, ou « Ajouter un nom… ».
  - Après une correction, le programme compte les lignes déjà traduites sans le nouveau nom et propose de les retraduire (Non par défaut).
    Une ligne ne change que si la nouvelle réponse est meilleure. Celles que tu as corrigées toi-même ne sont jamais retraduites.
  - **Retirer un nom vaut pour tous tes jeux.** Les lignes déjà traduites ne changent pas. L'ajouter de nouveau le remet en service.
  - « Relire dans le navigateur », en haut de la liste, ouvre l'écran [Noms de la page](#la-page-dans-le-navigateur).

Si le navigateur ne s'ouvre pas pendant « Tout faire », le programme donne l'adresse de la page et propose aussitôt « Corriger ici ».

## La page dans le navigateur

Pour lire et corriger les lignes plus facilement que dans le terminal. « Relire et corriger dans le navigateur », dans le menu d'un jeu, ouvre la page sur
ce jeu ; « Ouvrir dans le navigateur », dans la liste des projets, laisse choisir. Elle ne sort pas de ton PC : le programme la sert lui-même, et rien n'est installé ni envoyé ailleurs.

- **Lignes** : un tableau, avec le numéro de la ligne dans le jeu, le fichier, le texte du jeu, la traduction et l'état. Clique dans la traduction,
  corrige, Entrée : c'est enregistré et tu passes à la case du dessous, ou à la page suivante après la dernière.
  Maj+Entrée fait un retour à la ligne, Échap abandonne la saisie.
- **Filtres** : « Toutes », « À corriger » (ce qui bloque l'export, avec la raison), « Signalées », « Non traduites ». La recherche porte
  sur les deux textes, et la liste des fichiers n'en montre qu'un. Les trois vont ensemble : par exemple, les lignes à corriger d'un seul fichier.
  La page dit alors que la liste ne montre qu'une partie ; le nombre « À corriger » reste celui de tout le jeu. « Lignes autour » montre ce qui se dit avant et après, quand le jeu en donne l'ordre.
- **Pages** : 25, 50, 100 ou 200 lignes à la fois. Ton choix est gardé pour tous les jeux. Pour aller loin, tape un numéro de page puis Entrée.
  Ce que tu as tapé sans l'enregistrer reste, même si tu changes de page ou de fichier.
- **État**, sur les écrans Lignes et Noms : une couleur, une icône et un mot. Vert : bon. Orange : signalé, sans bloquer l'export. Rouge : à corriger. Gris : non traduit.
  « Traduite », sans couleur : il y a un texte, pas encore contrôlé. Le contrôle de tout le jeu part seul à l'ouverture des lignes, sauf pendant une traduction ; il part alors à la fin.
- **« Annuler »** remet la dernière correction comme avant, dans la mémoire de traduction aussi. Une seule, la dernière.
- **Noms** : la liste courte des noms du jeu, les plus utilisés d'abord, avec un exemple. Ceux qui se contredisent sont en haut.
  Écris la traduction, puis Entrée : c'est enregistré et tu passes au suivant. « Ajouter un nom… » et « Retirer » sont là aussi. La recherche trouve un nom, sa traduction, et les
  mots laissés de côté.
  - Corriger un nom ne change que ce jeu. **Le retirer vaut pour tous tes jeux** : la page demande confirmation.
  - Sous un nom corrigé, elle dit combien de lignes déjà traduites ne l'ont pas, avec un lien vers ces lignes seulement. Elle ne retraduit rien : le terminal le propose.
- **Avancement** : lignes traduites, restantes, et à corriger si un contrôle les a comptées. En dessous, quoi faire ensuite. Le nombre à corriger est aussi en haut, à côté de « Lignes » :
  c'est celui du dernier contrôle, la page n'en lance pas pour l'afficher.
- **« Exporter le jeu »** : sur l'écran Avancement, et en bas des lignes quand il ne reste rien à corriger. C'est le même export que dans le terminal, avec les mêmes refus :
  tout doit être traduit, sans erreur critique. Un encadré vert, « Ton jeu est prêt », dit ensuite où est le zip et peut ouvrir son dossier. En cas de refus, elle mène aux lignes à corriger.
  Ce que tu as tapé sans l'enregistrer n'est pas dans le zip : elle te prévient avant.
- La page se rouvre sur la dernière ligne lue. Le bouton en haut à droite passe du clair au sombre, pour cet onglet seulement.

**Avec « Tout faire ».** Quand des lignes bloquent l'export, choisis « Oui, dans le navigateur ». Le terminal attend. Corrige dans la page ; quand
elle dit « Reviens au terminal et appuie sur Entrée », fais-le : il contrôle de nouveau, puis écrit le zip. S'il en reste, il le dit et attend encore.
Tu peux aussi exporter depuis la page, puis appuyer sur Entrée : il dit que rien n'a changé depuis.

**Avec les noms.** Choisis « Relire dans le navigateur » : le terminal attend. Corrige un ou plusieurs noms, reviens et appuie sur Entrée. Il pose une seule question pour tous
ces noms : retraduire les lignes qui ne les ont pas, ou les laisser (Non par défaut). Un nom remis comme avant n'est pas compté, et tes corrections à la main ne sont jamais retraduites.
Si tu as fermé l'onglet, ou ouvert la page autrement, la question t'attend dans le terminal : « Plus d'options… », « Corriger sans navigateur… », « Relire les noms ». Quitter le programme l'oublie : les lignes restent parmi les signalées. Avec
`web`, sans menu, le programme donne à la fin la commande à lancer.

Bon à savoir :

- La page fonctionne tant que le programme tourne. S'il est arrêté, elle le dit et garde tes saisies à l'écran : copie-les avant de fermer l'onglet.
- L'adresse ne sert qu'une fois. Pour rouvrir la page, passe par le menu. Recharger l'onglet marche.
- Si la ligne a changé ailleurs pendant que tu tapais, rien n'est remplacé : la page montre les deux textes et tu choisis.
- Pendant une traduction, une ligne déjà traduite peut être corrigée ; une ligne qui attend encore est refusée.
- Pendant une traduction, une recherche de noms ou un export du même jeu, aucun nom n'est enregistré : la moitié des lignes auraient l'ancien. Ta saisie reste à l'écran.
- Un nom changé ailleurs n'est pas remplacé non plus : tu vois les deux et tu choisis.
- Le contrôle de tout le jeu repart 3 s après ta dernière correction. Il prend quelques secondes sur un gros jeu (4 s pour 20 000 lignes) ; tu peux continuer pendant ce temps.
- Un export lancé va au bout, même si tu fermes l'onglet. Pendant ce temps, aucune correction n'est enregistrée : elle reste à l'écran, enregistre-la après.
  Si tu quittes le programme avant la fin, il attend ; un second Ctrl+C abandonne l'export et l'ancien zip reste comme il est.
- La page ne lance pas de traduction : cela reste dans le terminal.
- Sans navigateur sur la machine (SSH), le programme affiche l'adresse. Elle ne marche que depuis cette machine.

## Parcours habituel, avec les commandes

```text
hoshi2star-cli config set provider ollama model gemma4:e4b
hoshi2star-cli models                            le serveur répond, le modèle est là
hoshi2star-cli open ~/jeux/MonJeu --from ja --to fr
hoshi2star-cli glossary scan 3fa94c21            trouver les noms
hoshi2star-cli glossary translate 3fa94c21       les traduire
hoshi2star-cli glossary list 3fa94c21            les relire
hoshi2star-cli translate 3fa94c21 --limit 20     juger la qualité et la durée
hoshi2star-cli translate 3fa94c21                le reste du jeu
hoshi2star-cli qa 3fa94c21
hoshi2star-cli export 3fa94c21                   écrit hoshi2star.zip dans le dossier du jeu
```

`<projet>` est l'identifiant, son début, ou le nom. Chaque commande finit par la prochaine commande utile.

## Commandes

`hoshi2star-cli <commande> --help` donne toutes les options.

| Commande | Rôle |
|---|---|
| `list` | Les projets et leur avancement ; « dossier introuvable » si le jeu n'est plus là (`folderMissing`). |
| `open <dossier> [--from ja] [--to fr] [--unpack]` | Crée le projet, ou le rouvre. `--unpack` déchiffre un jeu Wolf RPG empaqueté. |
| `status <projet>` | Avancement, activité en cours, options disponibles mais désactivées, dossier introuvable (`folderMissing`). |
| `config`, `config set <clé> <valeur>…` | Voir ou changer les réglages, ceux de l'app. |
| `models [--provider] [--url]` | Les modèles du serveur. |
| `options <projet> [--text-fit on\|off] [--enable\|--disable <catégorie>]` | Ajustement du texte et textes en plus. |
| `glossary scan\|list\|add\|edit\|archive\|translate <projet>` | Noms et termes du jeu. |
| `translate <projet> [--limit N \| --again <TERME>]` | Traduit ce qui reste. `--again` : retraduit les lignes déjà traduites sans la traduction de ce nom. |
| `segments <projet> [--status] [--critical] [--search]` | Lire les lignes. |
| `set <projet>` | Écrire des corrections, lues en JSON sur l'entrée standard. |
| `qa <projet>` | Erreurs trouvées. Le code de sortie reste 0. `linesByType` compte les lignes, `report.errorsByType` les erreurs. |
| `export <projet>` | Le zip du jeu. `unchanged` : même contenu que le zip précédent. |
| `web [projet] [--no-open]` | La [page dans le navigateur](#la-page-dans-le-navigateur), jusqu'à Ctrl+C. `--no-open` : affiche seulement l'adresse. Pas de `--json`. |

Options communes : `--json`, `--data-dir <dossier>` (une autre base que celle de l'app), `--no-color`.

**Corriger des lignes.** `segments` donne les identifiants. Tout est vérifié avant la première écriture :

```bash
echo '[{"id": "37bbe061-e319-4fa4-a338-2c4e05c21db6", "target": "Aoi"}]' | hoshi2star-cli set 3fa94c21
```

**Phrase voisine recopiée.** Si le modèle ajoute à une ligne le texte de la suivante, la réponse est refusée et la ligne redemandée seule, deux
fois au plus. Sans bonne réponse, elle reste non traduite et comptée en échec (code 3).

**Noms.** `glossary list` donne la liste courte : personnages, lieux et noms propres, ce que tu as ajouté ou modifié, puis les objets,
compétences, classes, états et mots de menu présents dans au moins deux lignes. `glossary translate`, « Tout faire » et le contrôle des noms
manquants suivent la même liste. Rien n'est supprimé : `--all` et `--search` montrent tout.

- `--json` : `lines` (nombre de lignes), `linkedTo` (nom contenu dans celui-ci) et `contradictions` (paires `name`, `inside`), aussi annoncées
  dans `warnings` (`names_contradict`).
- `glossary add` et `edit` rendent `linesToRedo` (lignes à retraduire avec `translate --again`) et `linesProtected` (laissées, car
  peut-être écrites à la main).
- Une ligne qui est exactement un nom du glossaire reprend sa traduction, sans appel au modèle ; ta propre correction de cette ligne passe avant.
- Une ligne traduite sans un nom attendu est redemandée seule, une fois. La seconde réponse n'est gardée que si le contrôle la trouve meilleure.
- `translate --again` : code 3 si des lignes ont gardé leur ancienne traduction, faute de meilleure réponse.

**Export.** Il est refusé si une ligne n'est pas traduite ou a une erreur QA critique. Aucune option ne contourne ce refus.
Une marque technique `⟦ph_…⟧` restée dans une traduction est une erreur critique (`unknown_placeholder`).
Pour un essai en jeu avant la fin, l'app a un export de debug.

## Serveur et pauses

- Serveurs : `ollama`, `lmstudio`, `openai`, `huggingface`, ou `custom` avec `url`.
- Ordre : l'option de la commande, puis les réglages, puis la valeur par défaut. `--url` demande aussi `--provider`.
- **Clé API** : seulement dans la variable `HOSHI2STAR_API_KEY`. Elle n'est jamais écrite ni affichée. Pour ne pas la
  laisser dans l'historique du terminal :

```bash
read -rs HOSHI2STAR_API_KEY && export HOSHI2STAR_API_KEY
```

- `batch_size` : lignes par requête, dans la limite du profil (`eco` 8, `balanced` 20, `fast` 100).
- `rest_every_mins`, `rest_mins` : pauses pour ménager la machine, comptées en temps et non en lignes. `--rest 0` les supprime, par exemple
  sur un pod loué. Dans le menu : « Réglages », « Les pauses » : Normal (3 min toutes les 20 min), Doux (5 min toutes les 10 min) ou Sans pause.
  Une valeur réglée ailleurs y est montrée telle quelle, et gardée tant que tu ne choisis rien d'autre.
- Pendant une pause, l'avancement montre « Pause : encore 2 min ». Ctrl+C l'interrompt tout de suite.
- Pour `glossary translate`, c'est aussi le nombre de termes par requête (50 au plus avec `fast`).
- Le proxy d'un pod RunPod coupe une requête après 100 s (erreur 524). Le lot, de lignes ou de termes, est alors coupé en
  deux et les suivants gardent la taille qui passe. Une ligne ou un terme coupé même seul est compté en échec, et la commande
  continue (code 3). Trois d'affilée l'arrêtent (code 5) ; ce qui est déjà enregistré le reste.

- `games_dir` : dossier des jeux du menu, en chemin complet. Vide : `Hoshi2Star/Jeux` dans ton dossier personnel. L'app le garde sans l'utiliser.

## Arrêter et reprendre

- **Ctrl+C** arrête toujours la commande en cours, dans le menu comme en appel direct.
- `translate` et `glossary translate` s'arrêtent proprement : la requête en cours se termine, son résultat est enregistré, puis
  arrêt. Cela peut prendre quelques minutes. Un second Ctrl+C coupe tout de suite.
- Relancer `translate` reprend ce qui manque, même après un plantage.
- Un projet en cours de traduction est verrouillé, pour l'app aussi : une seule opération à la fois. Une ligne déjà traduite
  peut être corrigée ; une ligne en attente est refusée.
- Pendant un export, lancé ici, dans la page ou dans l'app, aucune ligne n'est corrigée (`export_running`, code 6) : elle entrerait dans le zip sans
  avoir été contrôlée. Ta saisie est gardée : enregistre-la après la fin de l'export.
- Pour un run long, garde un terminal ouvert, ou écris la sortie dans un fichier :

```bash
nohup hoshi2star-cli translate 3fa94c21 --json > resultat.json 2> suivi.log &
```

## Pour un programme : `--json`

Un seul objet sur la sortie standard. L'avancement va sur la sortie d'erreur, une ligne toutes les 15 s. Aucune question.

```json
{"ok": true, "command": "export", "exitCode": 0, "data": {}, "warnings": [{"code": "…", "message": "…"}], "next": ["hoshi2star-cli …"]}
{"ok": false, "command": "export", "exitCode": 4, "error": {"code": "export_untranslated", "message": "…", "hint": "…", "details": {"untranslatedCount": 34}}}
```

Les messages suivent la langue des réglages : teste `code` et `exitCode`, pas `message`.

| Code | Sens |
|---|---|
| 0 | Réussi |
| 1 | Erreur |
| 2 | Commande ou valeur invalide |
| 3 | Traduction finie, avec des lignes à revoir ou en échec |
| 4 | Export refusé |
| 5 | Serveur du modèle injoignable |
| 6 | Projet occupé |
| 130 | Interrompu |

## Couleurs

Dans un terminal seulement. `--no-color` ou `NO_COLOR=1` les enlève, `CLICOLOR_FORCE=1` les force. Chaque couleur est
doublée d'un signe : `✓` réussi, `!` à revoir, `✗` erreur.

## Limites

- Très gros jeu (100 000 lignes, essai avec un jeu fabriqué) : le contrôle prend 30 à 45 s, donc aussi l'export et la première ouverture de
  « À corriger » dans la page.
- La langue interne d'un jeu MV/MZ (`locale`) n'est pas changée : l'export avertit. Celui de l'app peut le faire.
- Wolf RPG : `glossary scan` ne trouve que les noms des personnages qui parlent.
- Archiver un terme agit sur tous les projets. Un nouveau scan peut le remettre si des lignes ont changé.
- Un objet dont le nom composé (炎の剣) est cité dans des dialogues n'y est pas toujours reconnu : il peut manquer à la liste courte. Ajoute-le.
- Lignes importées d'un pack `.h2s` sans sa mémoire de traduction : rien ne dit qu'une personne les a écrites. `--again` peut les retraduire.
- Pas de commande pour supprimer un projet : le menu ou l'app. Pas de mise à jour d'un jeu ni de pack `.h2s` : l'app les garde.
