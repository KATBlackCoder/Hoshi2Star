# Traduire les RPG japonais fin 2026 : bilan moteur par moteur pour Hoshi2Star

> **Origine :** recherche approfondie faite sur claude.ai, collée par l'utilisateur le 2026-12-30. Texte du rapport inchangé sous cet encadré.
> Sources non revérifiées une par une.
>
> **Comparaison avec le code (`6fc45be`, 2026-12-30) :**
>
> - Déjà fait : champs de plugins MV/MZ proposés seulement s'ils sont validés (`engines/mv_mz/profiles.rs`), contrôle des codes et des fichiers avant export,
>   ajustement aux fenêtres (MZ et Wolf, pas MV), interlocuteur et lignes voisines pour MV/MZ (`llm/context/mv_mz.rs`), nouvel essai sur erreur (`llm/semantic_retry.rs`), Wolf 3.5.
> - Le modèle utilisé est `gemma4:e4b`, pas `qwen3:4b`. Le rapport ne parle pas de `Hy-MT2-7B` (4,6 Go), déjà installé.
> - Bakin : le rapport ne connaît pas l'étude close le 2026-10-26 (traduction prouvée en jeu). La décision « après Wolf » reste.
> - Wolf Pro : le rapport conseille de refuser ces jeux. L'app retire la protection 3.5 et refuse Pro v1 et v2 (ADR-010). Point ouvert, à trancher par l'utilisateur.
>
> Ordre retenu : `ROADMAP.md`, « Ordre conseillé ».

Gardez votre méthode : extraire, traduire, puis réinsérer dans une copie du jeu. C'est toujours la plus fiable pour RPG Maker MV/MZ, VX Ace et Wolf RPG, et tous les outils actifs en 2026 font la même chose. Il n'y a rien à changer de fond. Il faut la compléter. Pour Unity, Godot, Unreal et Bakin, le bon choix n'est pas un nouvel extracteur : il vaut mieux produire des fichiers pour les mécanismes qui existent déjà (XUnity.AutoTranslator, les fichiers de langue du moteur, un pak de remplacement).

**Légende** : **[Fait]** = vérifié sur une page de dépôt ou de notes de version. **[Communauté]** = usage ou avis d'utilisateurs. **[Déduction]** = mon raisonnement, à confirmer.

## TL;DR

- **Garder** : l'extraction et la réinsertion pour MV/MZ et Wolf, c'est le standard de fait en 2026. SLR Translator, Translator++, DazedTL, RPGTL et RuneTranslate font tous ainsi. Votre priorité est de finir le texte des plugins MV/MZ, l'ajustement aux fenêtres et la validation structurelle en Rust. Les hooks et l'OCR viennent après.
- **Ajouter, dans l'ordre** : réactiver VX Ace, puis exporter au format de XUnity.AutoTranslator pour Unity, sans parser. Godot passerait par les fichiers de traduction du moteur, ou par GDRE Tools (MIT) en outil externe. Unreal et Bakin sont difficiles et juridiquement sensibles. Je les mettrais en dernier, ou jamais.
- **IA** : sur 6 Go, qwen3:4b est faible. Il obtient 5,34/10 sur JP-TL-Bench (juin 2026), contre 7,94 pour Qwen3-8B et 9,98 pour Gemini 3 Flash. Gardez le local pour les brouillons et le contrôle. Faites la passe finale avec une API en ligne ou un GPU loué, plutôt qu'avec un VPS sans GPU.

## 1. Réponse courte (10 lignes)

1. Votre chaîne (extraire, protéger les codes, traduire par lots, contrôler, produire un zip) reste la bonne pour MV/MZ, VX Ace et Wolf.
2. Le point faible le plus courant n'est pas la traduction. C'est le **texte des plugins et des scripts**, où un mot affiché peut aussi servir d'identifiant.
3. Il faut donc une **liste blanche** des champs à traduire, plus une validation stricte des codes et du nombre de lignes.
4. Charger la traduction au lancement, par un plugin MV/MZ, est une bonne **option secondaire** : le jeu n'est pas modifié et la traduction résiste mieux aux mises à jour.
5. Le hook en direct et l'OCR servent aux joueurs, pas à un outil de fichiers. LunaTranslator fait déjà ce travail.
6. Unity : n'écrivez pas de parser. Produisez des fichiers de traduction pour XUnity.AutoTranslator.
7. Godot : seulement les jeux qui utilisent le système de langues du moteur. Godot est difficile ailleurs.
8. Unreal et Bakin : coût élevé, chiffrement fréquent ou dépendance à l'éditeur. Ne les faites pas maintenant.
9. Les agents IA qui analysent un jeu existent : DazedTL, le mode Agent de GalTransl, Translator++ via MCP. Ils restent des aides, pas des moteurs fiables.
10. Le facteur qualité le plus fort n'est pas l'outil : c'est le **modèle**, plus le **contexte** (interlocuteur, glossaire, scène).

## 2. Tableau de synthèse

| Moteur | Meilleure méthode | Outil de référence (déc. 2026) | Difficulté pour Hoshi2Star | Linux |
|---|---|---|---|---|
| RPG Maker MV | Fichiers (JSON) + plugin optionnel | SLR Translator 3.10x (GPLv3), Translator++ 8.12 | **Facile** : déjà fait | Outil : oui. Jeu : Wine/Proton |
| RPG Maker MZ | Idem MV ; plugins plus riches (commande 357) | Idem, plus AI Localize (plugin MZ) | **Facile à moyenne** : arguments de plugins | Idem |
| RPG Maker VX Ace | Fichiers (rvdata2, Ruby Marshal) | Translator++, SLR, DazedTL | **Moyenne** : déjà codé, à réactiver | Outil : oui. Jeu : Wine |
| Wolf RPG | Fichiers (.dat/.mps/.project) | WolfTL + UberWolf (MIT) | **Moyenne** : déjà fait ; Pro et 3.5 à gérer | Outil : oui. Jeu : Wine |
| Bakin | Système de langues du moteur | Localization Toolkit officiel ; RuneTranslate ; BakinTranslate | **Difficile** : format .NET, dépend du moteur | Jeu : Wine (non testé) |
| Godot 3/4 | Fichiers de langue du moteur, sinon patch de PCK | GDRE Tools v2.7.4 (MIT) | **Difficile** (moyenne si CSV/PO) | Oui (GDRE natif Linux) |
| Unity Mono | Remplacement au lancement (plugin) | XUnity.AutoTranslator 5.6.4 + BepInEx 5 | **Moyenne** : export de fichiers seulement | Jeu : Proton + DLL forcée |
| Unity IL2CPP | Idem | XUnity (version IL2CPP) + BepInEx 6 « bleeding edge » | **Moyenne** : idem, plus fragile | Idem |
| Unreal 4/5 | Pak « _P » avec .locres traduit | UE4SS 4.0.0 (mods), UassetLocalize, Translator++ | **Difficile** : AES, Oodle, IoStore | Jeu : Proton |

## 3. Moteur par moteur

### RPG Maker MV et MZ
- **Où est le texte** [Fait] :
  - `data/*.json` : cartes, événements, base de données, `System.json`.
  - `js/plugins.js` : paramètres des plugins. Sous MZ, il y a aussi les commandes de plugin, code 357. RuneTranslate note que « beaucoup de jeux MV/MZ modernes gardent leur texte de menu » à cet endroit.
  - Les images peuvent être chiffrées (`.rpgmvp`, `.png_`), avec une clé dans `System.json`. SLR 3.085 traite aussi les variantes `.jpg_` et `.webp_` de MZ.
- **Méthodes réelles** : surtout la modification de fichiers. Il existe aussi des plugins de chargement : AI Localize garde les traductions dans `translations/<langue>.json` et les applique au lancement, sans toucher aux données. filetranslate_MVZ lit des bases CSV.
- **Ce qui casse** :
  - les codes `\C[n]`, `\V[n]` et `\N[n]` ;
  - les codes ajoutés par les plugins (`\FH[ON]`) ;
  - les paramètres de plugins qui mélangent texte affiché, noms de fichiers et identifiants. Un correctif de slime-RPG (PR #144) avertit qu'un mot traduit dans `name` « could break a plugin that uses it as an identifier » ;
  - le texte dans les commandes Script ;
  - le débordement des fenêtres. RuneTranslate coupe à 46 caractères par ligne.
- **Linux** : l'outil n'a pas de problème. Les jeux Windows (NW.js) se lancent sous Wine/Proton [Communauté].
- **Difficulté** : facile pour les données, **moyenne pour les plugins** (liste blanche par plugin connu).

### RPG Maker VX Ace
- **Où est le texte** : `Data/*.rvdata2` (Ruby Marshal) et `Scripts.rvdata2` (scripts Ruby compressés), parfois dans une archive `Game.rgss3a` [Déduction, d'après la structure connue du format].
- **Outils** : Translator++ (avec l'option du nombre maximal de lignes par boîte), SLR Translator, DazedTL. MoriTranslates et RPGTL ont un support « expérimental ».
- **Ce qui casse** : les chaînes dans les scripts Ruby (comparaisons de noms), l'encodage, la largeur des fenêtres.
- **Linux** : outil oui, jeu sous Wine.
- **Difficulté** : **moyenne**. C'est déjà codé chez vous. Le risque principal est l'écriture Marshal exacte, à tester sur plusieurs jeux.

### Wolf RPG Editor
- **Où est le texte** : `.mps` (cartes), `.dat` (bases), `.project`, souvent dans des archives `Data.wolf` (DXA).
- **Versions et protections** :
  - La version 3.5 compresse les données. UberWolf l'annonce comme « Fully implemented Wolf RPG v3.5 ».
  - Sous Pro 3.5, la clé de protection n'est plus extractible, car seul un hash est stocké.
- **Outils** :
  - WolfTL (Sinflower, MIT) sert de base à RPGTL et à Translator++ (WolfJS).
  - UberWolf (MIT) dépaquette les archives. unwolf en est un portage Rust pour Linux.
  - rewolf-trans expose des chaînes « dangereuses » (commandes de base de données).
- **Ce qui casse** :
  - les chaînes de base de données qui servent aussi de clés internes. wolf-rpg-translator les laisse volontairement non traduites ;
  - le nombre de lignes. RuneTranslate réécrit le texte d'origine quand une traduction changerait la structure de contrôle ou le nombre de lignes, « to keep the game from crashing ».
- **Position des pairs** : RPGTL, MoriTranslates et wolf-rpg-translator **refusent les jeux Pro**. Faites pareil (voir Caveats).
- **Difficulté** : **moyenne**. Votre lecteur maison est un atout. Le vrai travail est la liste des chaînes-clés à ne pas traduire.

### RPG Developer Bakin
- **Où est le texte** : `data/data.rbpack`.
- **Méthode fiable** : le système de langues du moteur. SmileBoom vend le « Localization Toolkit » (DLC sorti le 28 août 2025). RuneTranslate écrit dans les données de localisation de Bakin avec un « sidecar » qui pilote le moteur du jeu.
- **Autres approches** :
  - BakinTranslate (HNIdesu, v1.0.2, publiée le « 05 Aug » selon sa page Releases, très probablement en 2025 d'après un correctif du 4 août 2025 dans l'issue #1) **remplace l'exécutable du lecteur** et lit un `dic.txt`.
  - Translator++ a un « BakinParser ».
- **Difficulté** : **difficile**. Le format est propriétaire et .NET, avec une dépendance probable aux DLL du moteur, qui ne sont pas redistribuables [Déduction]. Peu de jeux. À éviter pour l'instant.

### Godot 3 et 4
- **Où est le texte** :
  - `.pck`, parfois intégré à l'exécutable ou chiffré ;
  - scènes `.tscn`/`.scn`, scripts GDScript (parfois compilés) ;
  - traductions `.translation` (CSV ou PO importés) ;
  - fichiers des extensions de dialogue.
- **Système de langues** : Godot charge des CSV et des PO via TranslationServer. Les PO peuvent être chargés depuis le code avec `TranslationServer.add_translation()`.
- **Outils** :
  - GDRE Tools 2.0 a ajouté le « Translation patching », pour patcher une traduction communautaire « without needing to recover all the keys ».
  - La dernière version stable est v2.7.4 (11 oct. 2026). Licence MIT, confirmée par le README du dépôt (« The source code of the module is licensed under MIT license ») et par le paquet AUR 2.7.4.
  - Translator++ a un parser Godot (PCK v1, PCK intégré).
- **Ce qui casse** : le texte codé en dur dans les scripts, les polices (CJK vers latin, en général sans problème), les PCK chiffrés.
- **Difficulté** : **moyenne** si le jeu utilise déjà TranslationServer, **difficile** sinon.

### Unity (Mono et IL2CPP)
- **Où est le texte** : fichiers `.assets` et bundles, TextAsset, systèmes de localisation (Unity Localization, I2), code (`Assembly-CSharp.dll` en Mono, natif en IL2CPP).
- **Méthode de référence** : XUnity.AutoTranslator, chargé par BepInEx, MelonLoader ou IPA. Il remplace le texte au lancement et redimensionne l'UI.
  - Version 5.6.4 publiée le 1er déc. 2026, licence MIT.
  - Il accepte un point d'accès de traduction personnalisé.
- **IL2CPP** : il faut BepInEx 6 « bleeding edge ».
  - L'ancienne 6.0.0-pre.2 ne gère pas les jeux Unity 6. Un pack Nexus explique que les builds ≤ 754 échouent sur Unity 6.3 avec « Unsupported metadata version ».
  - BepInEx publie des builds Linux natifs (be.789, 18 oct. 2026).
- **Outils de fichiers** : UABEA v8 (3 nov. 2024, quasi dormant), AssetRipper 2.1.0 (27 déc. 2026, sous GPL-3.0 selon son README : « AssetRipper is licensed under the GNU General Public License v3.0 »).
- **Difficulté** : **moyenne**, en exportant au format de fichier de XUnity. Le format exact est à vérifier dans sa documentation. Il faut le texte collecté par XUnity pendant une partie.

### Unreal Engine 4 et 5
- **Où est le texte** :
  - `.locres` dans des `.pak` ou dans des conteneurs IoStore (`.utoc`/`.ucas`) ;
  - les assets `.uasset` ;
  - compression Oodle fréquente, archives souvent chiffrées en AES.
- **Méthode réelle** : un pak de remplacement dont le nom finit par « _P », monté en dernier. Il contient le `.locres` traduit. RuneTranslate, UELocKit et Translator++ procèdent ainsi.
- **Outils** :
  - UnrealLocres (1.1.1, « 24 Oct », probablement 2021) est **abandonné** et n'a pas de licence (« because it has no license », selon le README d'UnrealLocresEditor) : tous droits réservés par défaut.
  - UassetLocalize s'appuie sur UAssetAPI.
  - RE-UE4SS v4.0.0 (12 nov. 2026, MIT) sert aux mods, pas d'abord à la traduction.
- **Ce qui casse** : les arguments `{0}` et les balises de texte riche, le hash de texte source (le recalculer fait ignorer les entrées), les mises à jour du jeu qui renumérotent les paks.
- **Difficulté** : **difficile**. Ne gérez que les jeux non chiffrés (voir Caveats).

## 4. Les méthodes comparées

| Méthode | Qualité | Vitesse | Risque de casser le jeu | Facilité joueur | Pour Hoshi2Star |
|---|---|---|---|---|---|
| 1. Modifier les fichiers | Haute : tout le contexte, relecture possible | Hors ligne, en lot | Moyen : codes, clés, mises à jour | Haute : dézipper | **Cœur, à garder** |
| 2. Charger au lancement | Haute : mêmes traductions | Instantanée en jeu | Faible : fichiers d'origine intacts | Haute | **À ajouter** (MV/MZ, Unity via XUnity) |
| 3. Hook en direct | Basse à moyenne : ligne par ligne, peu de contexte | Latence à chaque ligne | Faible sur les fichiers | Moyenne : Windows seulement | Non : c'est le terrain de LunaTranslator |
| 4. OCR ou modèle visuel | Basse : erreurs d'OCR, pas de contexte | Lente, GPU chargé | Nul | Moyenne | Non |
| 5. Langues du moteur | Très haute si le moteur le prévoit | Instantanée | Très faible | Haute | Oui pour Godot, Bakin, Unreal |
| 6. Agents IA | Variable | Lente, coûteuse | Variable | n/a | Plus tard, comme aide |

**Outils d'interception (méthode 3)** [Fait] :
- LunaTranslator : v12.1.4.12 (25 déc. 2026), GPL-3.0, Windows seulement.
- Textractor : l'original est abandonné depuis la v5.2.0 (janv. 2022). Le fork de Chenx221 est actif (v261127, 27 nov. 2026).
- MTool : propriétaire, Windows, gratuit avec un quota de traduction. Il n'est distribué que via des sites tiers peu fiables.

**Agents IA (méthode 6)** :
- DazedTL 2.0 remplace DazedMTLTool et propose « Len's Method », une traduction complète pilotée par un assistant de code.
- GalTransl v8 (août 2026) a un « mode Agent », et une « skill » de dépaquetage automatique par IA.
- Translator++ expose un point MCP (8.9.2) et des traducteurs « Claude Code » et « Antigravity ».
- [Déduction] C'est utile pour explorer un moteur inconnu, mais ce n'est ni déterministe ni reproductible.

## 5. Traduction par IA

### Comparaisons mesurées (japonais vers anglais)

| Modèle | Score | Source (date) | VRAM approx. (Q4) |
|---|---|---|---|
| Gemini 3 Flash (préversion) | 9,98 / 10 | JP-TL-Bench (30 juin 2026), auto-déclaré | En ligne |
| Gemini 2.5 Pro | 9,94 | JP-TL-Bench | En ligne |
| gpt-oss-120b | 9,92 | JP-TL-Bench | GPU loué |
| gpt-oss-20b | 8,12 | JP-TL-Bench | ~24 Go conseillés [Déduction] |
| Qwen3-8B | 7,94 | JP-TL-Bench | ~5-6 Go, juste sur 6 Go |
| **Qwen3-4B** (votre qwen3:4b) | **5,34** | JP-TL-Bench | ~3 Go |
| TranslateGemma 12B / 4B | 2,842 / 2,636 (WMT21 ja→en) | Tableau SOTA2 (juin 2026) ; métrique non précisée | ~8 Go / ~3 Go |
| plamo-2-translate | 4,413 (meilleur du même tableau) | SOTA2 | non vérifiée |

- **TranslateGemma** (Google, janv. 2026) : MetricX sur WMT24++ de 5,32 (4B), 3,60 (12B) et 3,09 (27B), plus bas = mieux. Mais le tableau par langue ne couvre que l'anglais vers les autres langues. **Aucun chiffre ja→en dans le rapport.**
- **Gemma 4** (2 avril 2026, Apache 2.0) : tailles E2B, E4B, 12B, 26B-A4B (MoE, 3,8 B actifs) et 31B. Côté Ollama, E4B en q4_K_M fait 6,6 Go, 26B-A4B en QAT 16 Go, 31B en q4 environ 20 Go. **Je n'ai pas trouvé de score ja→en mesuré pour Gemma 4.**
- **Vers le français** : je n'ai trouvé **aucune comparaison mesurée japonais vers français**. C'est une lacune réelle.
- **GalTransl et Sakura** : GalTransl-7B-v3.5 tient sur 6 Go, mais ces modèles visent **le chinois**. Ils sont peu utiles pour l'anglais ou le français [Déduction, d'après leur description].
- **VNTL Leaderboard** : relancé en édition 2026, évaluée le 7 sept. 2026. Les précisions vont de 0,48 à 0,75. Ses deux bouts de tableau visibles ne permettent pas de citer le meilleur modèle actuel.

### Ce que votre GTX 1660 Super (6 Go) permet [Déduction]

| Modèle (Q4) | Tient en VRAM ? | Attendu |
|---|---|---|
| 4B (Qwen3-4B, TranslateGemma 4B) | Oui, avec contexte | Rapide ; qualité limitée |
| Gemma 4 E4B (6,6 Go) | Non : léger déchargement sur le CPU | Correct ; plus lent |
| 7-9B (Qwen3-8B) | Tout juste ; déchargement partiel avec un long contexte | Meilleur compromis local |
| 12B et plus | Non : forte part sur le processeur (i5-9400F) | Lent ; réservé aux petits lots |
| 26B-A4B | Non : 16 à 18 Go, plus que VRAM et RAM libres réunies | À éviter |

- **VPS à beaucoup de RAM sans GPU** : lent pour les modèles denses. Ne vaut que pour un MoE comme 26B-A4B [Déduction].
- **GPU loué** (type RunPod) ou **API** (Gemini Flash) : meilleur rapport qualité/effort pour la passe finale.
- **Avec 24 Go** : Gemma 4 26B-A4B en QAT (16 Go) ou 31B en Q4 (~20 Go) tiennent entièrement. Une traduction locale de bon niveau devient réaliste, et la relecture locale aussi.

### Techniques qui améliorent la qualité
- **Interlocuteur et fiches de personnages** :
  - GalTransl a un « dictionnaire GPT » avec fiches de personnages, pour les noms et les pronoms.
  - MoriTranslates gère le genre des acteurs et la correspondance `\N[n]`.
  - Translator++ indique « qui parle ».
- **Contexte multi-tours** : GalTransl 8.2.0 annonce une traduction « plus cohérente et qui économise des jetons ».
- **Pipeline à étapes** (fork de GalTransl) : analyse globale, puis glossaire, métadonnées par fichier, feuille de route de l'histoire, et enfin les lots.
- **Glossaire et mémoire de traduction** : vous les avez déjà.
- **Seconde passe** : Translator++ a un « Batch Proofread » avec glossaire des acteurs. RuneTranslate propose un « second-pass refiner ».
- **Limite** : ces gains sont **annoncés par les outils, pas mesurés** de façon indépendante sur des jeux. La recherche note que la traduction au niveau du document reste difficile, car les modèles sont surtout entraînés phrase par phrase (NiuTrans.LMT).

### Détecter une mauvaise traduction
- **Contrôles structurels** : AI Localize vérifie les lignes non traduites, les codes perdus ou ajoutés (`\V[1]`, `%1`), les mots trop longs pour la fenêtre, les choix trop larges et les descriptions de plus de 2 lignes. Le fork de GalTransl détecte les retours à la ligne perdus.
- **Détection en extensions** : GalTransl 8.2.0 a fait de la détection de problèmes une architecture d'extensions.
- **Estimation de qualité** : TranslateGemma a été entraîné avec MetricX-QE et AutoMQM comme récompenses. Ce sont des évaluateurs **sans référence**, utilisables pour signaler les lignes douteuses [Déduction sur l'usage].

## 6. Recommandation pour Hoshi2Star

| Ordre | Action | Pourquoi |
|---|---|---|
| 1 | **Garder** l'extraction et la réinsertion (MV/MZ, Wolf) | Standard de tous les outils actifs |
| 2 | **Finir** le texte des plugins MV/MZ par **liste blanche** + validation structurelle Rust **avant** toute relecture LLM | Première cause de jeux cassés ; une validation déterministe coûte peu |
| 3 | Ajustement aux fenêtres : coupure mesurée à l'export, et option « plugin de retour à la ligne » | KN_MultiLangText et McKathlin existent ; vérifier leur licence avant de les inclure |
| 4 | Relecture LLM **seulement sur les lignes signalées** | Divise le coût ; c'est plus sûr que de tout relire |
| 5 | Réactiver VX Ace | Déjà codé, coût faible |
| 6 | Wolf : refuser les jeux Pro, gérer la 3.5 | Même position que RPGTL, MoriTranslates et wolf-rpg-translator |
| 7 | Unity : exporter pour XUnity.AutoTranslator (MIT) | Aucun parser ; marche en Mono et en IL2CPP |
| 8 | Option MV/MZ « plugin de chargement » | Résiste aux mises à jour du jeu |
| 9 | Godot (CSV/PO seulement), GDRE en outil externe | Coût moyen, peu de jeux de fans |
| — | Bakin, Unreal, hook, OCR : **ne pas faire** pour l'instant | Trop coûteux seul ; d'autres outils couvrent déjà ce terrain |

**Modèles** : abandonnez qwen3:4b pour la traduction finale. Testez en local Qwen3-8B, Gemma 4 E4B et TranslateGemma 4B. Gardez une API ou un GPU loué pour la passe finale. Décidez le serveur distant **après** avoir mesuré combien de lignes à l'heure vous tirez en local.

**Licences** :
- Appeler WolfTL, UberWolf, GDRE ou XUnity (MIT) comme outils externes ne pose pas de problème.
- Ne copiez pas de code de SLR, GalTransl ou LunaTranslator (GPL-3.0) si Hoshi2Star n'est pas sous GPL.
- Translator++, MTool et RuneTranslate sont propriétaires.

**Ce qui me ferait changer d'avis** :
- Des retours de joueurs montrant que les mises à jour des jeux MV/MZ cassent souvent vos zips. Je passerais alors au plugin de chargement en priorité.
- Un benchmark ja→en ou ja→fr montrant qu'un modèle de 4 à 8B atteint le niveau des API.
- Une forte demande de jeux Unity, qui avancerait l'export XUnity.

## 7. À tester vous-même

1. qwen3:4b, Qwen3-8B, Gemma 4 E4B et TranslateGemma 4B, sur 200 lignes de vos jeux, vers EN **et** FR, en lignes par heure sur la 1660 Super.
2. Le japonais vers le français en direct, comparé au passage par l'anglais (aucune donnée publique trouvée).
3. Les sauvegardes MV/MZ créées avant le patch : noms d'acteurs et variables de texte restent-ils en japonais ?
4. L'application d'un zip après une mise à jour du jeu (fichiers écrasés, plugins ajoutés).
5. XUnity + BepInEx sous Proton (DLL `winhttp` forcée, pratique de la communauté non vérifiée ici).
6. L'écriture Marshal de VX Ace sur 3 à 5 jeux réels.
7. Wolf 3.5 et les chaînes-clés : la liste des champs de base de données à ne pas traduire.
8. Les licences à respecter : AssetRipper est sous GPL-3.0, UnrealLocres n'a pas de licence, et TranslateGemma relève des Gemma Terms of Use (« license: gemma » sur Hugging Face), qui imposent de transmettre leurs restrictions d'usage (section 3.2), contrairement à Gemma 4 sous Apache 2.0.

## Caveats

- **Dates** : GitHub n'affiche pas l'année. Elle a été déduite des horodatages ou de miroirs (GDRE v2.7.4 confirmé par SourceForge). Non datés : DazedTL 2.56.0, UberWolf 0.6.4 (« 8 août »), RPGTL 0.4.0 (« 30 oct. ») ; BakinTranslate 1.0.2 est daté du « 05 Aug », très probablement 2025.
- **Sources** :
  - Les pages RuneTranslate sont du marketing d'éditeur.
  - Les scores de JP-TL-Bench sont « self-reported ».
  - La métrique du tableau SOTA2 n'est pas précisée.
  - Les infos MTool viennent de sites de téléchargement tiers.
  - Certaines notes de SLR 3.098 à 3.101 portent la mention « DRAFT (not released) ».
- **Protections** : le chiffrement Wolf Pro, les archives AES d'Unreal et les PCK Godot chiffrés sont des protections voulues par l'auteur. Je recommande de **refuser** ces jeux plutôt que de les contourner, et de ne pas extraire de clés.
- **Droits** :
  - Une traduction de fan reste une œuvre dérivée non autorisée, sauf accord.
  - Distribuer des fichiers du jeu modifiés (votre zip) expose davantage que distribuer un fichier de traduction seul (format XUnity, plugin de chargement, CSV) [Déduction].
  - Préférez des patchs qui ne contiennent pas les fichiers originaux, comme le recommande UELocKit.
