# hoshi2star-cli : traduire un jeu depuis le terminal

Le programme fait tout le parcours : ouvrir un jeu, préparer le glossaire, traduire, contrôler, exporter. Il partage la
base et les réglages de l'app. Les deux peuvent être ouverts en même temps.

Une IA (Claude Code, Codex) suit [`docs/cli-ia.md`](cli-ia.md). Le choix du terminal est expliqué dans
[ADR-011](adr/ADR-011.md).

## Obtenir le programme

Linux seulement pour l'instant.

- **Déjà compilé** : sur GitHub, « Actions », « CLI », « Run workflow ». Télécharge l'artefact, puis extrais-le (`tar -xzf`).
- **Le compiler** (lourd ; il faut les bibliothèques de développement de Tauri, mais pas `pnpm build`) :

```bash
cargo build --release --locked --features cli --bin hoshi2star-cli --manifest-path src-tauri/Cargo.toml
```

Le programme se trouve dans `src-tauri/target/release/`. Il n'est pas dans l'installateur de l'app.
Compile l'app et le programme depuis le même commit : une version de l'app antérieure aux verrous les ignore.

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
   - « Tout traduire directement » : il traduit tout, contrôle, et écrit le zip dans le dossier du jeu, sans autre question.
   - « Choisir un nombre… » : il traduit ce nombre de lignes, te les montre (20 au plus), puis repose la question pour le reste.

Bon à savoir :

- Un jeu entier peut prendre des heures. **Ctrl+C** arrête proprement ; « Tout faire » reprend là où tu en étais.
- Si des lignes ont une erreur critique, le programme montre les 10 premières, dit pourquoi, et propose de les corriger tout de suite. Il
  contrôle de nouveau, puis écrit le zip quand plus rien ne bloque.
- **« Corriger les lignes bloquées »** fait la même chose à tout moment, aussi pour les lignes sans traduction. La traduction actuelle est
  déjà écrite : modifie-la, puis Entrée. Vide ou inchangée, la ligne est laissée telle quelle. Garde les codes du jeu comme `\V[1]` : le programme
  dit lequel manque. Un texte sur plusieurs lignes se tape ligne par ligne. Un nom, ou une ligne qui ne bloque pas, se corrige dans l'app.
- Le dossier des jeux se change dans « Réglages ». Le programme n'y déplace, n'y copie et n'y efface aucun jeu. Un jeu un niveau plus bas
  (archive extraite) est trouvé ; un raccourci (lien) n'est pas suivi ; ce qui n'est pas reconnu est compté.
- Pour un jeu Wolf RPG empaqueté, il demande l'accord avant de déchiffrer, car cela change le dossier : travaille sur une copie.
- Hugging Face, OpenAI ou un serveur protégé demandent une clé API, à donner avant de lancer le programme
  ([Serveur et pauses](#serveur-et-pauses)).
- Échap revient en arrière, sauf pendant que tu écris un texte : laisse-le vide. « Quitter » termine le programme. Une touche tapée pendant une longue étape est oubliée (Linux, macOS). Les autres lignes du menu font une seule étape à la fois.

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
| `list` | Les projets et leur avancement. |
| `open <dossier> [--from ja] [--to fr] [--unpack]` | Crée le projet, ou le rouvre. `--unpack` déchiffre un jeu Wolf RPG empaqueté. |
| `status <projet>` | Avancement, activité en cours, options disponibles mais désactivées. |
| `config`, `config set <clé> <valeur>…` | Voir ou changer les réglages, ceux de l'app. |
| `models [--provider] [--url]` | Les modèles du serveur. |
| `options <projet> [--text-fit on\|off] [--enable\|--disable <catégorie>]` | Ajustement du texte et textes en plus. |
| `glossary scan\|list\|add\|edit\|archive\|translate <projet>` | Noms et termes du jeu. |
| `translate <projet> [--limit N]` | Traduit ce qui reste. |
| `segments <projet> [--status] [--critical] [--search]` | Lire les lignes. |
| `set <projet>` | Écrire des corrections, lues en JSON sur l'entrée standard. |
| `qa <projet>` | Erreurs trouvées. Le code de sortie reste 0. |
| `export <projet>` | Le zip du jeu. |

Options communes : `--json`, `--data-dir <dossier>` (une autre base que celle de l'app), `--no-color`.

**Corriger des lignes.** `segments` donne les identifiants. Tout est vérifié avant la première écriture :

```bash
echo '[{"id": "37bbe061-e319-4fa4-a338-2c4e05c21db6", "target": "Aoi"}]' | hoshi2star-cli set 3fa94c21
```

**Phrase voisine recopiée.** Si le modèle ajoute à une ligne le texte de la suivante, la réponse est refusée et la ligne redemandée seule, deux
fois au plus. Sans bonne réponse, elle reste non traduite et comptée en échec (code 3).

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
- `rest_every_mins`, `rest_mins` : pauses pour ménager la machine. `--rest 0` les supprime, par exemple sur un pod loué.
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

- La langue interne d'un jeu MV/MZ (`locale`) n'est pas changée : l'export avertit. Celui de l'app peut le faire.
- Wolf RPG : `glossary scan` ne trouve que les noms des personnages qui parlent.
- Archiver un terme agit sur tous les projets. Un nouveau scan peut le remettre si des lignes ont changé.
- `glossary list` et `translate` se limitent aux noms ; `--all` ajoute les mots ordinaires.
- Pas de suppression de projet, de mise à jour d'un jeu ni de pack `.h2s` : l'app les garde.
