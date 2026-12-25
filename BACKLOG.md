# Hoshi2Star — BACKLOG

> Idées futures non planifiées. Rien ici ne fait partie d'une phase active.
> Évaluer au cas par cas selon la traction utilisateurs et le retour beta.

---

## Terminal pour un nouveau venu (2026-12-25)

> Reporté par l'utilisateur : d'abord un terminal utilisable pour lui, ensuite on améliore. Aujourd'hui, il faut compiler.

- [ ] `hoshi2star-cli` prêt à télécharger dans chaque version, Linux et Windows (jamais essayé sous Windows)
- [ ] README : deux parcours courts, sans IA et avec une IA ; modèle conseillé aligné sur celui du menu (`gemma4:e4b`)
- [ ] Commande `hoshi2star-cli guide` : le mode d'emploi pour une IA, sans télécharger le dépôt

---

## TM Panel — améliorations rapides

> Avant le TM Browser complet : couvre 80% du besoin en 20% de l'effort.

- [ ] Indicateur de confiance visuel par suggestion (barre ou badge `95%`, couleur selon seuil)
- [ ] Distinction visuelle `auto` (LLM) vs `manual` (validé humain) sur chaque suggestion
- [ ] Bouton "Supprimer cette entrée TM" depuis le panneau latéral (avec confirmation)
- [ ] Bouton "Corriger" — éditer la traduction d'une entrée TM sans quitter l'éditeur
- [ ] Tooltip sur chaque suggestion : projet d'origine + date + moteur

---

## TM Browser — page de gestion Translation Memory

> Interface dédiée pour consulter, corriger et gérer toutes les entrées TM.

- [ ] Command `list_tm_entries(filters, page, page_size)` — liste paginée avec filtres (moteur, langue, projet, confiance, date, statut)
- [ ] Command `update_tm_entry(id, target_text)`
- [ ] Command `delete_tm_entries(ids: Vec<String>)` — suppression unitaire ou en masse
- [ ] Command `create_tm_entry(source, target, engine, lang_pair)`
- [ ] `src/features/tm/TMBrowser.tsx` — tableau paginé (source, target, moteur, langue, confiance, projet, date)
- [ ] `src/features/tm/TMFilters.tsx` — barre de filtres
- [ ] `src/features/tm/TMEntryDialog.tsx` — dialog create/edit
- [ ] Bulk select + bulk delete avec confirmation
- [ ] Stats en en-tête : `X entrées · Y projets · Z langues`
- [ ] Accessible depuis un onglet dédié dans la navigation principale

---

## Pipeline LLM — robustesse avancée

*Inspiré de l'analyse DazedMTLTool (2026-06-14)*

- [ ] QA contenu post-traduction : détecter traduction vide, trop courte vs source, "runaway", répétition de caractères ; retry avec note de correction dans le message user
- [ ] Historique glissant (N derniers segments traduits) injecté comme contexte de cohérence
- [ ] Mode "Estimate" : calcul tokens/coût avant de lancer une traduction réelle
- [ ] Cache de traduction disque (hash payload → résultat) pour dédup cross-run avant validation humaine
- [ ] Prompt caching Claude : séparer prompt statique (glossaire global + règles, cache ephemeral 1h) du contexte dynamique
- [ ] Batch API Anthropic (50% moins cher) : pipeline 2 passes collect/consume — complexité élevée, gros projets uniquement
- [ ] Adaptive rate limiter par provider (lecture headers `x-ratelimit-*`)
- [ ] `OpenAIProvider` (clé user fournie)
- [ ] `DeepSeekProvider`
- [ ] Passe 2 LLM : review (consistency sur fenêtre de 10 segments)
- [ ] Rappel Ollama (2026-10-25) : le code n'envoie pas `num_ctx`, donc le serveur applique `OLLAMA_CONTEXT_LENGTH=4096` (`/etc/systemd/system/ollama.service.d/override.conf`, poste GTX 1660 SUPER 6 Go). Un lot long (glossaire + contexte) peut être tronqué silencieusement. Vérifier la taille réelle des prompts ; si traductions incomplètes, passer à 8192 (surveiller la VRAM) ou envoyer `num_ctx` par requête

---

## Glossaire — enrichissement

- [ ] Champs optionnels par terme/personnage : genre, rôle, registre de discours (ex: "flustered", "cold and terse") injectés dans le prompt
- [ ] Matching contextuel : n'injecter que les termes réellement présents dans le batch courant (word-boundary aware kanji/kana)

---

## Engine MV/MZ — couverture avancée

- [ ] Toggles granulaires par code d'événement (101/102/108/111/122/320/324/355/356/357/401/405/408/657) configurables par projet
- [ ] Speaker detection heuristique : scan maps + scoring de patterns (`\n<Name>`, `【Name】`, `Name「...`, code 101)
- [ ] QA largeur de ligne "visible length" ignorant les codes couleur `\c[n]`

---

## Engine Wolf RPG — suites du plan UW (2026-10-28)

> Wolf est lu depuis le `Data/` déchiffré par UberWolf (ADR-008). Ces points ont été écartés du plan UW.

- [ ] **Instantané d'origine Wolf** (UW-D5, reporté) : copier `Data/MapData/*.mps`, `Data/BasicData/*.dat` et
      `*.project` à la création du projet (comme `core/originals.rs` pour MV/MZ). Aujourd'hui, une fois l'export
      appliqué, `Data/` contient des traductions : un segment remis à vide garderait l'ancienne traduction et une
      réextraction lirait des traductions comme source. Prérequis d'une garde « jeu mis à jour » Wolf.
      Base possible depuis le plan UWF : les archives de texte d'un jeu déchiffré par l'app sont gardées intactes
      dans `<jeu>/Hoshi2Star-archives/` (ADR-010).
- [ ] **Police d'ajustement d'un jeu Wolf** (UWF-D6, hors plan UWF) : `find_game_font`
      (`engines/wolf/layout/mod.rs`) ne cherche qu'à la racine et exige une seule police, alors que とのかじ en a
      deux, chiffrées (`Data/Font00.otf.wolfx`, `Data/Font01.otf.wolfx`). Choisir la police d'après le nom lu
      dans le jeu, puis déchiffrer celle-là (WolfX, par unwolf : ADR-010).
- [ ] **Fichiers texte propres à un jeu** (UW-D8) : `Evtext/*.txt` de ポンコツ 3.714 (~9 740 lignes) lus par les
      événements du jeu ; format et chargement à étudier avant tout code (prologue non vérifié en jeu).

## Engine Wolf RPG — suites du plan WF (2026-10-29)

> Les textes Wolf non traduisibles sont skippés à l'extraction, règles dans `engines/wolf/filter.rs`
> (`docs/engines/wolf-filter.md`). Ce lot ne contient que les règles fiables à 100 % (WF-D2).

- [ ] **Règles moins fiables, avec réglage de réinclusion par projet** : mot-clé dans le nom du champ (77 textes
      affichés touchés dans とのかじ) et table de ressources d'après le nom du type (107 dans ポンコツ). Prérequis :
      un réglage par projet pour réinclure un champ sauté à tort, et l'affichage des champs sautés.
- [ ] **Noms qui servent de clés** (recettes, compétences requises, WF-D3) : aucune règle fiable trouvée, ils restent
      extraits. Pistes : détecter les références croisées entre champs, ou les protéger à la traduction.
- [ ] **À trancher avant ou après WF-7** (relecture du 2026-10-29) : les fragments de débogage de WF-D5 sont cherchés
      partout dans le nom, et sautent une carte ou un événement entier : `デバ`/`ﾃﾞﾊﾞ` attrapent `デバフ` (affaiblissement),
      `テスト` attrape `コンテスト`, `test` attrape `Contest`/`Latest`. Absent des trois jeux mesurés. Pistes : `デバッグ`
      au lieu de `デバ`, exclure `コンテスト`, `test` en début de mot. Idem, motif d'erreur : une réplique `「警告！侵入者を
      発見！」` serait sautée.
- [ ] **Traces de ce qui est skippé** : aucun log par carte, événement ou champ sauté (règle appliquée). Utile pour
      vérifier WF-7 au-delà des totaux, et pour le futur réglage de réinclusion.
- [ ] **Clés de base par position** : un segment de base désigne son champ par son nom ; deux champs homonymes se
      confondent à l'export (problème antérieur à WF ; WF saute le second quand le premier est sauté).
- [ ] Règles mesurées et écartées, à ne pas reprendre sans nouvelle mesure : noms repris d'un autre champ (371 textes
      affichés touchés dans le 3.658), faible diversité (`妊娠率` est affiché), type de débogage.

---

## Engine Wolf RPG — traduction française en jeu (vu en UWF-V, 2026-11-18)

> Priorité basse (utilisateur, 2026-11-19) : l'anglais s'affiche correctement en jeu ; le français attendra un plan
> à part. Faits : `docs/journal/2026-11-18-uwf-v.md`, section « Essai en jeu ».

- [ ] **Accents absents en jeu** : sur 離れでメイド (Wolf 3.x, UTF-8), `é` et `è` s'affichent comme un blanc
      d'environ trois caractères (« h   ros »). Vérifié : `preflight_export` le signalait (`accentedTexts: 3`) ;
      le fichier exporté contient `é` en UTF-8 (`c3 a9`) ; les deux polices du dossier du jeu ont U+00E9, U+00E8,
      U+00E0, U+00E7, U+00AB (`fc-query`). Cause non établie. Pistes à départager : police réellement utilisée par
      le jeu (définie dans la base système, pas forcément celle du dossier), rendu des polices sous Wine/Proton,
      moteur de texte Wolf. Premier essai : même export lancé sous Windows, ou un texte de test avec `\f[n]` et une
      police système connue.

---

## Features différenciantes

- [ ] Overlay playtest "click-to-segment" : plugin injecté dans le jeu (NW.js) qui, via un serveur local exposé par Tauri, sélectionne le segment dans SegmentGrid pendant le playtest
- [ ] Prompt par projet en surcouche : règles custom (ton, avertissements, terminologie) fusionnées avec le prompt de base
- [ ] Traduction d'images (OCR + inpainting + ré-encryption `.rpgmvp`) — complexité élevée
- [ ] Export format `.po/.pot` (interopérabilité avec d'autres outils CAT)
- [ ] Cloud TM partagé opt-in (anonymisé) — contribution communautaire
- [ ] Plugin VSCode pour éditer les segments directement dans l'IDE
- [ ] App mobile companion (lecture seule du projet, validation segments)
- [ ] Support RPG Maker 2000/2003 (vgperson workflow, niche)
