# Baskul

Baskul partage **le clavier, la souris et le presse-papiers** d'une **machine principale** (celle où sont branchés le clavier et la souris) avec une ou plusieurs **machines pilotées**. Pour passer sur une pilotée, il suffit d'amener le curseur au bord de l'écran, ou d'appuyer sur un raccourci clavier (**Maj + F12** par défaut).

Windows et macOS peuvent jouer l'un ou l'autre rôle. Linux est [expérimental](#linux-expérimental) : il se connecte et partage le presse-papiers, mais pas encore le clavier ni la souris.

- **Plusieurs pilotées**, placées sur une **grille** comme vos écrans sur le bureau. On passe d'une machine à sa voisine par leur bord commun, ou directement par un raccourci (dernière pilotée, machine suivante, un raccourci par pilotée), par le menu « Aller sur… » ou par une [commande](#commandes-pour-dautres-applications).
- **Découverte automatique** (Bonjour) : les pilotées trouvent la principale toutes seules sur le réseau local. Le **choix de la carte réseau** permet d'imposer l'Ethernet plutôt que le Wi-Fi, par exemple.
- Le **clavier est transparent** : Baskul transmet la *position physique* de chaque touche, jamais un caractère. C'est la disposition clavier de la pilotée qui produit les caractères, comme si le clavier y était branché. Aucune combinaison n'est convertie, et **pas de bug des touches mortes**, contrairement à Deskflow / Synergy (voir [plus bas](#pourquoi-pas-de-bug-des-touches-mortes)) : `^` puis `e` donne `ê`.
- Les **2 boutons latéraux de la souris (4/5)** sont transmis. Sur une pilotée macOS, ils peuvent aussi devenir un geste « précédent / suivant » (Safari, Finder, Xcode…), et la molette peut défiler **de façon fluide**, comme avec Mac Mouse Fix.
- Le **presse-papiers** est partagé entre toutes les machines : texte, texte mis en forme (HTML), **images dans leur format d'origine** (un PNG reste un PNG, sans conversion), **fichiers et dossiers** (copiés sur la machine où vous les collez). Les mots de passe copiés depuis un gestionnaire de mots de passe sont ignorés.
- Une **bulle d'arrivée** affiche un instant le nom de la machine près du curseur quand le clavier et la souris arrivent dessus.
- L'**activité est partagée** : les machines restent éveillées (et « actives » dans Teams, Discord…) tant que vous travaillez sur l'une d'elles.
- **Mises à jour intégrées** : Baskul télécharge les nouvelles versions en arrière-plan ; « Redémarrer pour mettre à jour » les installe.
- La liaison est **chiffrée** (protocole Noise) et protégée par un secret partagé. Baskul se reconnecte automatiquement.
- Tous les réglages se changent **sans recompiler**, dans la fenêtre de Baskul (ou directement dans le fichier texte).

> Baskul s'appelait **Bascule** jusqu'à la version 0.6. Au premier lancement, ses réglages sont repris automatiquement.

---

## 1. Obtenir les programmes

Les versions publiées sont dans la page [**Releases**](https://github.com/StarbreakersNet/baskul/releases) :

| Système | Première installation |
|---|---|
| Windows | `Baskul-Windows-Setup.exe` : l'installateur |
| macOS | `Baskul-macOS.dmg` : `Baskul.app`, universelle (Apple Silicon et Intel) |
| Linux | `Baskul-Linux.tar.gz` : la [version Linux](#linux-expérimental) |

Une fois installé, Baskul se met à jour tout seul (voir [Mises à jour](#5-mises-à-jour)), avec les autres fichiers de la page : `Baskul-Windows.zip`, `Baskul-macOS.zip` et `SHA256SUMS`, les empreintes. Un Baskul déjà en place n'a besoin ni de l'installateur ni de l'image disque.

### Publier une version (GitHub Actions)

Personne n'écrit de numéro de version. Onglet **Actions** → **release** → **Run workflow**, puis choisissez la branche, le canal (**Channel**) et le type des changements (**Version bump**) :

| Canal | Branche | Numéro | Ce qui se passe |
|---|---|---|---|
| **beta** | `main` | `0.13.0-beta.1` | Vérifiée et compilée, puis publiée dès l'accord de l'équipe `release-approvers` |
| **alpha** | la branche à essayer | `0.13.0-alpha.1` | Pareil |
| **stable** | `main`, ou une branche `fix/…` partie de la dernière stable pour un correctif urgent | `0.13.0` | Vérifiée et compilée, puis une PR de version s'ouvre : l'équipe l'approuve, **la merger publie la version, la fermer ne publie rien** |

- **Le numéro** se compte depuis la dernière stable, avec le type choisi : `patch`, `minor` ou `major`. Le plus grand type l'emporte jusqu'à la stable suivante.
- **Les notes** sont les lignes que chaque PR ajoute sous `## [Unreleased]`, dans [`CHANGELOG.md`](CHANGELOG.md) et [`CHANGELOG.fr.md`](CHANGELOG.fr.md). Sans aucune ligne, ni beta ni stable. Elles peuvent être retouchées dans la PR de version, sans rien recompiler.
- **L'accord de l'équipe** : pour une beta ou une alpha, un membre ouvre l'exécution, puis **Review deployments** → **Approve and deploy**. Sans réponse, la version attend, et la `release` suivante aussi. L'équipe et les réglages sont décrits dans le [guide](https://github.com/StarbreakersNet/release-workflows#9-optional-a-group-approves-every-version).
- **Entre le lancement de `release` et la publication**, ne mergez aucune PR qui modifie `.github/workflows` : GitHub refuserait de créer la branche ou le tag de la version.
- **Pour voir sans publier** : cochez **Dry run**, qui montre le numéro, les notes et ce qui a été mergé.

La **Release** contient les trois archives, les deux fichiers de [première installation](#installateur-windows-et-image-disque-macos) et `SHA256SUMS`. La mise à jour intégrée suit le [canal choisi](#5-mises-à-jour) sur chaque machine. Pousser un tag ne publie rien.

Le calcul du numéro, les notes, la PR de version et la publication viennent de [`release-workflows`](https://github.com/StarbreakersNet/release-workflows), partagé entre les projets : son guide dit aussi [quoi faire en cas d'échec](https://github.com/StarbreakersNet/release-workflows#when-something-goes-wrong). Baskul garde ses vérifications (`checks.yml`), sa compilation et sa signature (`build.yml`), et la liste des fichiers publiés (`.github/release.json`).

Pour compiler sans publier (**build de test**) : onglet **Actions** → **build** → **Run workflow**. Les programmes sont alors dans les *artifacts*, en bas de la page de l'exécution. Par défaut, c'est un build rapide :

| Option | Par défaut | Effet |
|---|---|---|
| Systems | `all` | Un seul système va plus vite : `windows`, `macos` ou `linux` |
| Universal macOS app | non | Apple Silicon seulement ; universel (Intel en plus) prend deux fois plus de temps |
| Full optimizations | non | Sans LTO, le programme se compile plusieurs fois plus vite, pour à peine moins de performances |

Les vérifications (workflow **checks** : format, lint, changelogs, tests, types) tournent à chaque PR, après chaque merge et avant la compilation d'une version, mais pas avec un build de test. Le workflow **release** réutilise **build** avec les réglages d'une version publiée (trois systèmes, macOS universel, optimisations complètes, tests sur chaque système). Les compilations gardent un cache (Rust, Yarn, paquets Linux) d'une exécution à l'autre.

#### Installateur Windows et image disque macOS

`build` les fait avec `tauri bundle`, depuis le programme qu'il vient de compiler : ils contiennent le même que les zips. Les versions installées se mettent à jour depuis les zips, dont les noms ne doivent pas changer.

- **Windows** : l'installateur NSIS de Tauri, pour l'utilisateur courant, dans `%LOCALAPPDATA%\Programs\Baskul`. Ce que Tauri ne sait pas de Baskul est dans `app/src-tauri/installer/hooks.nsh` : fermer un Baskul lancé d'un autre dossier, garder le lancement au démarrage d'une installation à l'autre, retirer les fichiers temporaires et la source des notifications. `scripts/test-installer.ps1` l'installe, le lance, le désinstalle et le réinstalle, dans les builds lancés à la main.
- **macOS** : une image dont la fenêtre montre l'app et le dossier Applications. L'app y est signée comme celle du zip, l'image ne l'est pas. `scripts/test-dmg.sh` compare les deux apps à chaque build.
- **Images** : `brand/installer/`, voir [`docs/identite.md`](docs/identite.md).

#### Certificat de signature

Pour que macOS garde les autorisations de Baskul (Accessibilité, Surveillance de l'entrée) d'une version à l'autre, toutes les versions doivent être signées avec **le même certificat**. Il suffit d'un certificat auto-signé, gratuit, créé une seule fois sur un Mac :

1. Ouvrez *Trousseaux d'accès → Assistant de certification → Créer un certificat*. Nom : `Baskul` ; type d'identité : *Racine auto-signée* ; type de certificat : *Signature de code*.
2. Dans *Mes certificats*, faites un clic droit sur **Baskul** → *Exporter* au format `.p12`, avec un mot de passe.
3. Copiez le fichier en base64 :
   ```bash
   base64 -i Baskul.p12 | pbcopy
   ```
4. Dans *Settings → Secrets and variables → Actions* du dépôt, créez `MACOS_CERTIFICATE` (le texte copié) et `MACOS_CERTIFICATE_PASSWORD` (le mot de passe).

Gardez ce certificat précieusement, et nulle part ailleurs que dans votre trousseau et ces secrets : il permet de signer une app qui hériterait des autorisations de Baskul. S'il est perdu ou changé, macOS redemandera les autorisations une fois. Sans ces secrets, le CI signe « ad hoc » (avertissement dans l'exécution), et macOS redemande les autorisations à chaque mise à jour.

Le même certificat signe `baskul.exe` et l'installateur de Windows : toutes les versions ont le même éditeur. Les avertissements de SmartScreen restent, Windows ne fait confiance qu'aux certificats d'une autorité reconnue. Une fois le certificat expiré (un an après sa création), les fichiers de Windows ne sont plus signés, avec un avertissement dans l'exécution.

### Compiler soi-même

Il faut [Rust](https://rustup.rs) et [Node.js](https://nodejs.org) 22 (pour la fenêtre de réglages). rustup installe de lui-même la version de Rust fixée dans [`rust-toolchain.toml`](rust-toolchain.toml), la même que la CI ; Dependabot ouvre une PR à chaque nouvelle version. Yarn 4 est fourni par `corepack`, inclus dans Node.js. Les scripts construisent l'app avec la CLI de [Tauri](https://tauri.app).

**macOS**

```bash
xcode-select --install                                           # outils de compilation Apple
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh  # Rust (choix par défaut)
source ~/.cargo/env
./scripts/build-macos.sh      # produit dist/Baskul.app ; avec INSTALLER=1, aussi l'image disque
```

**Windows** : rustup propose d'installer les *Visual Studio Build Tools* ; acceptez. Ensuite :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-windows.ps1   # produit dist\Baskul\ ; avec -Installer, aussi l'installateur
```

**Linux** : voir [Linux](#linux-expérimental).

---

## 2. Mise en route (environ 5 minutes)

Quittez tout autre logiciel de partage de souris (CursorHop, Deskflow…) avant de lancer Baskul : deux logiciels qui interceptent la souris en même temps se gênent.

### Installer Baskul sur chaque machine

**macOS**

1. Ouvrez `Baskul-macOS.dmg` et glissez **Baskul** sur le dossier **Applications**. Éjectez le disque **Baskul**, puis ouvrez Baskul depuis Applications : lancé depuis la fenêtre du disque ou le dossier Téléchargements, il ne pourrait pas se mettre à jour.
2. Au premier lancement, macOS bloque l'app car elle n'est pas signée par un développeur identifié.
   - Faites un clic droit sur l'app, puis **Ouvrir**.
   - Sur macOS 15 et suivants, allez dans *Réglages Système → Confidentialité et sécurité*, puis cliquez sur **Ouvrir quand même** en bas de la page.
   - Autre solution, dans le Terminal : `xattr -dr com.apple.quarantine /Applications/Baskul.app`
3. macOS demande l'autorisation **Accessibilité** (et, sur une machine principale, **Surveillance de l'entrée**). Ouvrez *Réglages Système → Confidentialité et sécurité* et activez **Baskul**. Acceptez aussi l'accès au **réseau local** et, sur une machine principale, les **connexions entrantes**.

**Windows**

1. Ouvrez `Baskul-Windows-Setup.exe` et suivez les étapes. Baskul s'installe pour vous seul, sans droits administrateur, dans `%LOCALAPPDATA%\Programs\Baskul`, avec un raccourci dans le menu Démarrer.
   - Si SmartScreen s'affiche, cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.
   - **Smart App Control** (Contrôle intelligent des applications), s'il est actif, peut bloquer Baskul sans proposer de continuer : Baskul n'est pas signé par un éditeur que Windows reconnaît, et Windows ne prévoit pas d'exception pour une seule app.
2. Sur la dernière page, laissez **Lancer Baskul** coché. Sur une machine principale, le pare-feu de Windows demande d'autoriser Baskul : acceptez pour les **réseaux privés**.

Au premier lancement, Baskul crée sa configuration et ouvre ses **réglages**.

### Relier les machines

1. **Rôle.** Sur la machine qui a le clavier et la souris, choisissez **Principale** ; sur les autres, **Pilotée**. Donnez à chacune un **nom affiché** parlant (« Bureau », « Atelier »…) : c'est lui qui apparaît dans les menus et la bulle d'arrivée.
2. **Secret partagé.** Le plus simple : sur la principale, Accueil › « Afficher un code » ; sur la pilotée, Accueil › saisissez les six chiffres puis « Rejoindre ». Elle reçoit le secret et redémarre. Le code vaut deux minutes et trois essais. Sinon, copiez le secret de la principale (bouton « Copier ») et collez-le dans les réglages de chaque pilotée : il doit être **identique** partout.
3. **Connexion.** Rien à saisir : chaque pilotée trouve la principale sur le réseau local (« Machines principales trouvées », page Cette machine). Si elle ne la trouve pas (réseau qui bloque Bonjour, sous-réseaux différents…), indiquez l'**adresse de la principale** dans « Se connecter à » : elle est affichée dans la page Cette machine de la principale.
4. Cliquez sur **Enregistrer et redémarrer** sur chaque machine.
5. **Disposition.** Une pilotée qui se connecte pour la première fois est placée à côté de la principale (à droite par défaut). Dans les réglages de la principale, page **Écrans**, faites glisser les pilotées sur la grille pour reproduire la place réelle des écrans.

L'icône de Baskul (barre des menus ou zone de notification) devient **verte** une fois connectée. Appuyez sur **Maj + F12**, ou amenez la souris au bord de l'écran du côté d'une pilotée : le curseur y passe. 🎉

Facultatif : dans le menu de l'icône, cochez **Lancer au démarrage de Windows** ou **Ouvrir à l'ouverture de session** (macOS).

### Désinstaller Baskul

- **Windows** : *Paramètres → Applications → Applications installées → Baskul → Désinstaller*. Le lancement au démarrage, les raccourcis et les fichiers temporaires partent aussi. Vos réglages restent pour une prochaine installation, sauf si vous cochez **Supprimer les données de l'application**. L'autorisation donnée au pare-feu reste dans sa liste, sans effet.
- **Windows, sans l'installateur** (`baskul.exe` sorti du zip) : décochez **Lancer au démarrage de Windows** dans le menu de l'icône, quittez Baskul, puis supprimez son dossier et, pour effacer aussi les réglages, `%APPDATA%\Baskul`.
- **macOS** : décochez **Ouvrir à l'ouverture de session** dans le menu de l'icône, quittez Baskul, puis mettez **Baskul.app** à la corbeille. Les réglages sont dans `~/Library/Application Support/Baskul`.

Pour passer d'un `baskul.exe` sorti du zip à la version installée, lancez l'installateur : il ferme Baskul, garde les réglages et le lancement au démarrage. Sur une pilotée, faites-le avec sa propre souris : le clavier et la souris de la principale la quittent dès que Baskul se ferme. Vous pouvez ensuite supprimer l'ancien `baskul.exe` ; le pare-feu peut reposer sa question.

### Depuis la version 0.6

Jusqu'à la 0.6, une seule machine pilotée était possible, et c'était souvent la principale qui se connectait à la pilotée. Désormais, **ce sont les pilotées qui se connectent à la principale**. Après la mise à jour :

- sur la pilotée, laissez « Se connecter à » vide (découverte automatique) ou indiquez-y l'adresse de la principale ;
- sur la principale, autorisez les connexions entrantes (pare-feu de Windows, ou de macOS) ;
- sur macOS, l'app a changé d'identité (nouveau nom) : réactivez Baskul dans *Accessibilité* (et *Surveillance de l'entrée* sur une principale).

---

## 3. Utilisation

| Action | Comment |
|---|---|
| Passer sur une pilotée | Pousser le curseur contre le bord commun avec elle (sauf dans les 10 px des coins) ; **Maj + F12** pour la dernière pilotée utilisée (le curseur reprend là où il était) ; son propre raccourci, s'il y en a un ; menu de l'icône « Aller sur « … » » ; bouton « Aller sur » de l'accueil |
| Passer d'une pilotée à une autre | Par leur bord commun dans la grille, ou par raccourci |
| Revenir sur la principale | **Maj + F11**, ou ramener le curseur par le bord commun ; menu « Ramener le curseur sur cette machine » |
| Faire le tour des machines | Raccourci « Machine suivante » (à définir) : la principale, puis les pilotées dans l'ordre de la grille |
| Copier / coller entre machines | Copier normalement sur une machine, coller sur une autre : texte, images, fichiers |
| Rester sur une machine | Raccourci « Verrouiller le curseur » (par exemple Arrêt défil.) |

Les raccourcis se changent dans les réglages de la principale. Le même raccourci pour l'aller et le retour permet de passer d'une machine à l'autre avec une seule combinaison. Baskul ne les intercepte que lorsqu'une pilotée est connectée. Attention, **Maj + F12** sert aussi dans VS Code (« Rechercher toutes les références ») : choisissez-en un autre si vous en avez besoin.

Pour ne passer d'une machine à l'autre **qu'au clavier**, désactivez « Bascule par les bords de l'écran ». Une pilotée qui ne touche aucune autre machine sur la grille n'est accessible que par un raccourci : l'éditeur de la grille le signale.

Si la connexion avec la pilotée en cours tombe, Baskul attend quelques secondes qu'elle revienne (redémarrage de Baskul sur la pilotée…), puis le curseur revient tout seul sur la principale. Tout ce qui était enfoncé est relâché.

**Profils de réglages.** Le bouton en haut de la fenêtre (« Réglages personnalisés » ou le nom du profil actif) enregistre les réglages actuels sous un nom (« Jeu », « Bureau »…) et passe d'un profil à l'autre ; le menu de l'icône les propose aussi. Un profil retient la souris, le défilement, les boutons, le clavier, le presse-papiers, les bords de l'écran et l'activité partagée ; le rôle, le nom, la connexion, la grille et les raccourcis ne changent pas. Les profils sont dans `profiles.json`, à côté de `config.toml`. Appliquer un profil redémarre Baskul (une ou deux secondes).

**Exporter et importer.** Page Avancé : « Exporter… » écrit les réglages et les profils dans un fichier JSON ; « Importer… » les reprend sur une autre machine (ou après une réinstallation). La machine garde son rôle, son nom, ses adresses, sa carte réseau, sa grille et sa [commande d'arrivée](#choisir-où-le-curseur-arrive) ; le secret partagé vient du fichier. Baskul redémarre ensuite.

**Programmes qui suspendent les bords.** Un jeu qui capture la souris (FPS, MMO…) peut faire passer le curseur sur une autre machine par erreur. Ajoutez-le à « Programmes qui suspendent les bords » (page Écrans, ou Souris sur une pilotée) : tant qu'il est au premier plan sur cette machine, la bascule par les bords est suspendue ; les raccourcis clavier marchent toujours. Baskul le signale dans l'info-bulle de l'icône, sur l'accueil et, si les notifications sont activées (page Interface), par une notification. La fenêtre propose d'ajouter le dernier programme utilisé. Windows et macOS.

**Bulle d'arrivée.** Quand le clavier et la souris arrivent sur une machine, son nom s'affiche un instant près du curseur, avec le logo de son système, puis s'efface. Elle ne prend pas le focus et laisse passer les clics. Réglage « Bulle d'arrivée », page Interface, sur chaque machine.

**Curseur masqué.** Le curseur n'est visible que sur la machine où agissent le clavier et la souris. Sur une pilotée, il revient dès que l'on bouge sa propre souris ou son trackpad, ou si la connexion est coupée.

**Presse-papiers.** Les images partent dans leur format d'origine (PNG, JPEG, GIF, WebP, HEIC…) ; seul le TIFF interne de macOS devient un PNG. Pour les formats que le système d'arrivée lit mal (HEIC, WebP…), un PNG est ajouté. Les **fichiers et dossiers** copiés dans le Finder ou l'Explorateur sont transférés en arrière-plan, puis collés depuis un dossier temporaire de Baskul ; une nouvelle copie annule un transfert en cours. Copier une seule image en tant que fichier permet aussi de la coller comme image. La principale relaie le presse-papiers entre les pilotées. Les limites de taille se règlent dans la page Presse-papiers.

**Activité partagée.** Tant que vous êtes actif sur une machine, les autres restent actives elles aussi : pas de veille de l'écran ni d'économiseur, et le statut « actif » de Teams, Discord, Slack… est conservé. Une manette utilisée sur la principale compte aussi (Windows : manettes XInput et Steam Controller ; macOS : manettes HID). Quand vous vous absentez, les signaux cessent et chaque machine compte son inactivité comme d'habitude ; à votre retour, les machines en économiseur d'écran se réveillent. Chaque machine décide pour elle-même (réglage « Activité partagée », page Cette machine, activé par défaut).

**Programmes qui comptent comme une activité.** Une console regardée par un boîtier de capture se joue avec sa propre manette : Baskul ne voit aucune activité, et les autres machines finissent par se mettre en veille. Ajoutez le programme qui affiche l'image à « Programmes qui comptent comme une activité » (page Cette machine de la principale) : tant qu'il est au premier plan, la principale est considérée comme active et l'activité partagée garde toutes les machines éveillées. Fermé ou en arrière-plan, l'inactivité reprend normalement. Windows et macOS.

### Commandes pour d'autres applications

D'autres applications (Keyboard Maestro, Raccourcis, AutoHotkey, scripts…) peuvent dire à Baskul où envoyer le clavier et la souris, depuis n'importe quelle machine :

| Commande | Effet |
|---|---|
| `baskul switch Atelier` | Clavier et souris sur la machine « Atelier » (son nom affiché), principale ou pilotée |
| `baskul switch here` | … sur la machine où la commande est lancée |
| `baskul status` | État de Baskul, une information par ligne (`role`, `connected`, `peers`, `active`, `locked`) |

Les majuscules du nom ne comptent pas, sauf pour départager deux machines dont les noms ne diffèrent que par elles. Pour la machine suivante ou l'aller-retour, utilisez les raccourcis clavier.

| Option de `switch` | Effet |
|---|---|
| `--at X,Y` | Place le curseur à cet endroit de l'écran : deux nombres de 0 à 1, depuis le coin haut gauche (`0.5,0.5` : au centre). Sans elle, le curseur reprend là où il était, ou va [où une commande le décide](#choisir-où-le-curseur-arrive) |
| `--display ÉCRAN` | Écran visé par `--at` (par défaut, ou s'il est introuvable : l'écran principal de la machine) |
| `--no-bubble` | Sans bulle d'arrivée, pour cette fois |

`--at` marche aussi quand le clavier et la souris sont déjà sur la machine : seul le curseur bouge. Une position vide (`--at ","` ou `--at ""`) ou un écran vide compte comme non donné : une application peut donc toujours passer ces options, même sans position à transmettre. Sous Windows, un curseur caché par une application (jeu en vue souris) reste en place au retour sur la principale.

L'écran est désigné par un identifiant de la machine **d'arrivée** :

| Système | Identifiant |
|---|---|
| Windows | Chemin du moniteur (`\\?\DISPLAY#…`, le `monitorDevicePath` de DisplayConfig), le même après un rebranchement ; ou nom GDI (`\\.\DISPLAY1`) |
| macOS | UUID de l'écran (`CGDisplayCreateUUIDFromDisplayID`), le même après un rebranchement ; ou son numéro (`CGDirectDisplayID`) |

Baskul doit être lancé sur la machine où la commande s'exécute ; lancée sur une pilotée, la commande est transmise à la principale. En cas d'erreur (Baskul pas lancé, nom inconnu, machines pas connectées…), un message s'affiche sur la sortie d'erreur et le code de sortie vaut 1. Le chemin complet de la commande, prêt à copier, est dans les réglages (page Avancé). Sur macOS : `/Applications/Baskul.app/Contents/MacOS/baskul switch here`, par exemple dans une action « Execute Shell Script » de Keyboard Maestro. Sous Windows, `baskul.exe` est une application sans console : dans un script, lancez-la avec `start /wait` pour attendre son code de sortie.

### Choisir où le curseur arrive

Quand le clavier et la souris arrivent sur une machine par un raccourci, le menu ou `baskul switch` sans `--at`, le curseur reprend sa dernière position. Un programme de votre choix peut décider d'un autre endroit : par exemple une application qui affiche l'écran d'une autre machine, pour que le curseur arrive là où on le voyait.

La commande se règle sur la machine **d'arrivée** : « Point d'arrivée du curseur », page Avancé, avec un bouton pour l'essayer. Vide (par défaut), rien ne change. Elle n'est jamais lancée quand on arrive par un bord ou avec `--at`, ni quand le curseur revient sur la principale parce que la connexion est coupée.

Elle reçoit quatre variables d'environnement, vides quand la valeur est inconnue :

| Variable | Contenu |
|---|---|
| `BASKUL_FROM` | Nom affiché de la machine quittée |
| `BASKUL_FROM_X`, `BASKUL_FROM_Y` | Position du curseur sur l'écran quitté : deux nombres de 0 à 1, depuis le coin haut gauche, avec un point décimal (`0.250000`) |
| `BASKUL_FROM_DISPLAY` | Identifiant de cet écran (mêmes identifiants que `--display`) |

Elle écrit **une seule ligne** sur sa sortie standard et se termine avec le code 0 :

| Réponse | Effet |
|---|---|
| `X,Y` | Curseur à cet endroit de l'écran principal, de 0 à 1 |
| `X,Y ÉCRAN` | … sur cet écran de la machine d'arrivée |

Dans tous les autres cas (autre code de sortie, rien d'écrit, réponse illisible ou hors de 0 à 1, écran introuvable, plus de 300 ms), le curseur reprend sa dernière position et la raison est dans le journal, au niveau `debug`. Une nouvelle bascule, un clic ou un cran de molette met fin à l'attente. Le clavier et la souris ne sont jamais retenus.

```sh
#!/bin/sh
# Toujours la même hauteur, au bord gauche ; seulement en venant d'« Atelier »
[ "$BASKUL_FROM" = "Atelier" ] && [ -n "$BASKUL_FROM_Y" ] || exit 1
echo "0.01,$BASKUL_FROM_Y"
```

- **macOS, Linux** : la commande est lancée par `/bin/sh -c`, sans lire votre profil de shell : donnez le chemin complet des programmes qui ne sont pas dans le `PATH` du système. Gardez les guillemets autour des variables (`"$BASKUL_FROM"`).
- **Windows** : elle est lancée par `cmd /C`, sans fenêtre. Comme `cmd` interprète le contenu des variables, un nom de machine qui contient `"`, `%`, `&`, `|`, `<`, `>` ou `^` est transmis vide. L'identifiant d'un écran peut contenir `&` : gardez les guillemets (`"%BASKUL_FROM_DISPLAY%"`).
- **Machine quittée en 0.10.0 ou avant** : le curseur arrive à sa dernière position, sans la commande, si la principale a cette version ; si c'est la pilotée quittée, sa position est vide.
- **Sur la principale**, le curseur réapparaît aussitôt à sa dernière position, puis saute au point répondu. **Sur une pilotée**, il n'apparaît qu'une fois placé. Sous Windows, un curseur caché par une application (jeu en vue souris) reste en place au retour sur la principale.

**Sans bulle.** Quand la commande a placé le curseur, vous savez déjà où il est : « Sans bulle quand la commande place le curseur », sous la commande, supprime alors la bulle d'arrivée (désactivé par défaut). Elle s'affiche encore quand le curseur reprend sa dernière position, et quand on arrive par un bord ou avec `--at`. Si « Bulle d'arrivée » est désactivée, il n'y a jamais de bulle.

La commande a les mêmes droits que vous. Ces deux réglages ne se changent que sur cette machine : ni une autre machine, ni `baskul switch`, ni un fichier de réglages importé ne peuvent les modifier.

### Correspondance des touches (position physique)

Les touches gardent leur place, quel que soit le sens :

| Clavier de PC | Clavier Apple |
|---|---|
| Ctrl | Control ⌃ |
| Windows ⊞ | Commande ⌘ |
| Alt | Option ⌥ |
| AltGr | Option ⌥ (droite) |
| Impr. écran / Arrêt défil. / Pause | F13 / F14 / F15 |

Avec un clavier de PC sur une pilotée macOS, **copier** se fait donc avec **⊞ + C**, puisque la touche Windows est à la place de ⌘. Les caractères suivent la disposition de la pilotée : avec un Mac en AZERTY, `@` est sur la touche à gauche du `1`, et `Option ⌥` donne les caractères spéciaux du Mac.

Pour avoir ⌘ à côté de la barre d'espace, comme sur un clavier Apple, ajoutez dans la configuration **de la pilotée macOS** :

```toml
[keyboard.remap]
AltLeft = "MetaLeft"     # Alt du PC     → ⌘
MetaLeft = "AltLeft"     # Windows du PC → ⌥
```

---

## 4. Réglages (sans recompiler)

Dans le menu de Baskul, choisissez **Réglages…** : la fenêtre de Baskul s'ouvre. Relancer Baskul alors qu'il tourne déjà (double-clic sur l'app) l'ouvre aussi. Le menu de gauche mène à :

- **Accueil** : l'état de Baskul en direct (machines connectées, celle que pilotent le clavier et la souris, raccourcis), avec des boutons « Aller sur » / « Revenir ici », l'activité récente (démarrages, connexions, bascules, verrouillage du curseur), gardée par Baskul dans `activity.json` à côté de `config.toml`, même fenêtre fermée et après un redémarrage ; et, pour ajouter une machine, l'adresse et le secret à copier ; enfin le temps d'aller-retour avec chaque machine (carte Réseau, sur les trois dernières minutes) ;
- **Réglages** : modifiez, puis cliquez sur **Enregistrer et redémarrer** (ou `Ctrl+S`, `⌘S` sur Mac), dans la barre du bas ; Baskul redémarre et la fenêtre affiche aussitôt le nouvel état ;
- **Journal** : les dernières lignes du journal de Baskul, en direct et en couleurs, à filtrer par niveau ou par texte, et à copier ;
- **À propos** : versions, mises à jour, fichier de configuration, licence, liens vers GitHub et les notes de version.

`Ctrl+1` à `Ctrl+4` (`⌘1` à `⌘4` sur Mac) ouvrent ces pages. Le bouton en forme d'insecte, en bas, ouvre une issue GitHub avec la version et le système déjà remplis.

Dans les réglages :

- Les réglages sont rangés par pages, dans le menu de gauche. Ceux qui ne concernent pas le rôle de cette machine sont masqués ; ceux qui ne servent que sur un système (par exemple « macOS uniquement ») sont grisés ailleurs.
- Pour un raccourci, cliquez sur « Modifier » puis tapez la combinaison. Sur la machine principale, c'est Baskul lui-même qui la relève : elle ne déclenche alors aucun raccourci, et toutes les touches fonctionnent (F11, F12…).
- Le bouton « Ouvrir le fichier » donne accès au fichier texte, par exemple pour le remappage de touches. Quand les réglages sont enregistrés, les commentaires du fichier sont conservés.
- Si le fichier de configuration contient une erreur, Baskul ouvre ses réglages pour la corriger.
- `baskul --settings` ouvre les réglages.

Le fichier complet et commenté est dans [`docs/config.exemple.toml`](docs/config.exemple.toml). Après une modification à la main, faites **Redémarrer Baskul** dans le menu.

| Section | Réglage | Effet |
|---|---|---|
| `[network]` | `secret` | Secret partagé, identique sur toutes les machines |
| | `connect` (pilotée) | Adresse de la principale ; vide : trouvée automatiquement |
| | `listen` (principale) | Adresse et port d'écoute (`0.0.0.0:24870`) |
| | `interface` | Carte réseau à utiliser (`"en0"`, `"Ethernet"`…) ; vide : automatique |
| | `discovery` | Découverte automatique (Bonjour) : la principale s'annonce, les pilotées la cherchent |
| `[layout]` (principale) | `machines = [{ name = "Atelier", x = 1, y = 0, hotkey = "Ctrl+Alt+1" }]` | Grille des pilotées : la principale est en (0, 0), `x` vers la droite, `y` vers le bas ; `hotkey` facultatif |
| `[screen]` (principale) | `edge_switching` | Bascule par les bords de l'écran (`false` : seulement au clavier) |
| `[screen]` (chaque machine) | `pause_edges_for = ["Wow"]` | Programmes qui suspendent la bascule par les bords tant qu'ils sont au premier plan |
| | `secondary_position` | Côté où se place une nouvelle pilotée |
| | `corner_size` | Coins neutres, en pixels |
| `[hotkeys]` (principale) | `switch_to_secondary`, `return_to_primary` | Aller sur la dernière pilotée (`"Shift+F12"`), revenir sur la principale (`"Shift+F11"`) |
| | `next_machine` | Machine suivante |
| | `toggle_lock` | Verrouillage du curseur (ex. `"ScrollLock"`) |
| `[keyboard]` (principale) | `media_keys = "cursor"` / `"primary"` / `"secondary"` | Les touches volume et lecture agissent sur la machine du curseur, toujours sur la principale, ou sur la dernière pilotée utilisée |
| `[keyboard]` (pilotée) | `[keyboard.remap]` | Remappage de touches physiques |
| | `iso_swap = "auto"` (macOS) | Correction des touches `²` et `<` des claviers européens ; à forcer seulement si elles restent inversées |
| `[mouse]` (pilotée) | `speed = 1.0` | Vitesse du curseur |
| `[scroll]` (pilotée) | `mode = "lines"` / `"pixels"` / `"smooth"` | Par lignes, comme une molette Windows ; au pixel (précis et identique dans toutes les apps) ; ou fluide, à la manière de Mac Mouse Fix (macOS) |
| | `lines_per_notch`, `pixels_per_notch` | Vitesse en mode lignes ou pixels (par cran de molette) |
| | `smooth_speed`, `smoothness`, `smooth_precision`, `trackpad_simulation` | Mode fluide : mêmes réglages que Mac Mouse Fix (vitesse, douceur, précision, simulation du trackpad) |
| | `invert_vertical`, `invert_horizontal` | Inverser le sens |
| `[buttons]` (pilotée macOS) | `side_buttons = "buttons"` / `"swipe"` | Boutons 4/5 bruts (Chrome, Firefox, VS Code…) ou geste précédent/suivant (Safari, Finder, Xcode…) |
| `[clipboard]` | `enabled`, `images`, `html`, `files` | Ce qui est partagé |
| | `max_size_mb`, `max_files_mb` | Tailles maximales (texte et images ; fichiers) |
| | `skip_sensitive` | Ignorer les mots de passe |
| `[activity]` | `mirror = true` | Activité partagée |
| | `programs = ["Veyra"]` (principale) | Programmes qui comptent comme une activité tant qu'ils sont au premier plan |
| `[arrival]` | `command = ""` | Commande qui choisit où le curseur arrive sur cette machine (vide : à sa dernière position). Voir [Choisir où le curseur arrive](#choisir-où-le-curseur-arrive) |
| | `hide_bubble = false` | Sans bulle d'arrivée quand cette commande a placé le curseur |
| `[ui]` | `theme`, `language`, `tray_icon`, `notifications` | Thème et langue de la fenêtre, icône en couleurs ou monochrome, notifications du système quand une machine se connecte ou se déconnecte (désactivées par défaut) |
| | `arrival_bubble = true` | Bulle d'arrivée |
| `[updates]` | `check = true` | Recherche et téléchargement automatiques des mises à jour |
| | `channel = "stable"` / `"beta"` / `"alpha"` | Canal des nouvelles versions (sans cette ligne : celui de la version installée) |
| `[log]` | `level = "debug"` | Journal détaillé, utile pour un diagnostic |

Pour le défilement d'une pilotée macOS, commencez par `mode = "lines"`. Si la vitesse varie trop d'une app à l'autre (Safari vs Chrome), essayez `mode = "pixels"` avec `pixels_per_notch` entre 60 et 120. Pour retrouver le défilement de Mac Mouse Fix, choisissez `mode = "smooth"` avec la même vitesse et la même douceur que dans Mac Mouse Fix.

> **Mac Mouse Fix** et les logiciels du même genre ne s'activent que si une souris est branchée sur le Mac : ils n'agissent donc pas sur la souris de la principale. (D'après son code source, si une souris, même inutilisée, est branchée sur le Mac, Mac Mouse Fix traite aussi les défilements envoyés par Baskul en mode `"lines"` : réglez alors `lines_per_notch = 1.0`, un cran de Baskul valant un cran pour Mac Mouse Fix. Les modes `"pixels"` et `"smooth"` lui échappent.) Le mode `"smooth"` de Baskul reprend leur algorithme : la vitesse de rotation de la molette est mesurée (les crans rapprochés vont plus loin), plusieurs gestes rapides enchaînés accélèrent encore, et chaque cran est animé à vitesse constante puis freiné jusqu'à l'arrêt ; un changement de sens arrête net le défilement. Avec la simulation du trackpad, la phase à vitesse constante est envoyée comme un geste à deux doigts et le freinage comme l'élan qui suit. La vitesse « macOS » de Mac Mouse Fix n'existe pas dans Baskul : elle reprend l'accélération que macOS applique à une souris branchée sur le Mac, que Baskul ne reçoit pas.

---

## 5. Mises à jour

Peu après son démarrage, puis toutes les six heures, Baskul cherche une nouvelle version de son canal dans les [Releases](https://github.com/StarbreakersNet/baskul/releases). S'il en trouve une, il la télécharge en arrière-plan et vérifie son empreinte SHA-256. Il ne reste plus qu'à cliquer sur **Redémarrer pour mettre à jour** : dans le menu de l'icône, dans le bandeau de la fenêtre de Baskul, ou dans la page À propos (qui permet aussi de chercher tout de suite). Baskul remplace ses programmes et redémarre dans la nouvelle version ; lancée depuis la fenêtre de Baskul, la mise à jour la rouvre ensuite.

- **Toutes les machines en une fois** : sur n'importe laquelle, principale ou pilotée, « Tout mettre à jour » (bandeau de la fenêtre) ou « Mettre à jour toutes les machines » (menu de l'icône). Chaque machine connectée télécharge elle-même la nouvelle version ; si l'une n'y arrive pas, rien n'est installé. Les pilotées l'installent ensuite et redémarrent, puis la principale. La fenêtre montre où en est chaque machine. Une pilotée sous Linux, ou trop ancienne pour connaître cette fonction, est à mettre à jour sur place ; une pilotée éteinte ou déconnectée aussi, si la nouvelle version ne se connecte plus à l'ancienne. Une pilotée ne propose ce bouton que si la principale est plus récente que la 0.13.0.
- **Canal** (« Canal de mise à jour », page Avancé) : *stable*, *beta* (les nouveautés en avance) ou *alpha* (des essais). Une beta reçoit aussi les stables, et une alpha tout ce qui est plus récent. Une beta ou une alpha installée à la main garde son canal, tant qu'aucun autre n'est choisi. De retour sur un canal plus calme, la version installée reste en place jusqu'à ce qu'il la dépasse.
- **Revenir en arrière tout de suite** : une fois le canal plus calme enregistré, « Revenir à la … maintenant » apparaît sous le canal (page Avancé). Baskul télécharge la dernière version de ce canal, l'installe et redémarre ; les réglages sont gardés. Cela ne concerne que cette machine, sous Windows et macOS, et jamais en dessous de la 0.13.0. Pour faire revenir plusieurs machines, commencez par les pilotées et finissez par la principale.
- **Un réglage inconnu** de `config.toml` (faute de frappe, ou réglage d'une version plus récente) est ignoré et signalé dans le journal. La 0.14.0 et les versions plus anciennes refusent le fichier : après un retour à l'une d'elles, retirez la ligne que la fenêtre indique.
- **« Tout mettre à jour » suit le canal de la principale** : une pilotée en stable installe aussi la beta ou l'alpha que la principale demande. Lancé depuis une pilotée qui a une version plus récente, par exemple une beta, il amène toutes les machines à cette version, principale comprise. Une pilotée en 0.12.2 ou plus ancienne ne connaît pas les canaux : installez-y la première beta à la main.
- **Revenir à la main à la 0.12.2 ou à une version plus ancienne** : retirez d'abord la ligne `channel` de `config.toml`, que ces versions refusent.
- Mettez à jour **toutes les machines** : des versions trop différentes ne se connectent pas (le menu affiche « versions incompatibles »).
- macOS : Baskul.app est remplacée là où elle se trouve ; il faut donc pouvoir écrire dans son dossier (c'est le cas d'un compte administrateur dans Applications). Les versions publiées sont toutes signées avec le même certificat : macOS garde l'autorisation **Accessibilité** après une mise à jour. Si elle est tout de même redemandée (passage depuis la 0.7.1 ou une version antérieure, signées autrement), activez de nouveau **Baskul** dans les Réglages, et Baskul redémarre tout seul (voir [Dépannage](#6-dépannage)).
- Windows : les programmes sont remplacés dans leur dossier (les anciens, renommés en `.old`, sont effacés au démarrage suivant).
- Linux : la nouvelle version est signalée ; installez-la à la main.
- Pour ne plus chercher automatiquement : « Mises à jour automatiques », page Avancé (`[updates] check = false`).

---

## 6. Dépannage

**L'icône reste grise ou rouge, sans connexion**
- Le `secret` doit être **identique** sur toutes les machines. En cas d'erreur, le menu affiche « secret incorrect ».
- Il faut **une seule** principale ; les autres machines sont pilotées. Le menu signale l'erreur sinon.
- Toutes les machines doivent avoir la **même version** de Baskul. Sinon, le menu affiche « versions incompatibles ».
- La principale doit accepter les connexions entrantes (port TCP 24870 par défaut, et 24871 pendant un appairage par code) : pare-feu de Windows (*Autoriser une application via le pare-feu*, réseaux privés) ou de macOS (*Réglages → Réseau → Pare-feu → Options*).
- Les machines doivent être sur le même réseau. Si la découverte automatique ne trouve pas la principale (Wi-Fi invité, réseau d'entreprise, sous-réseaux différents…), indiquez son adresse dans « Se connecter à », et pensez à lui donner une IP fixe dans votre box (bail DHCP statique).
- Plusieurs cartes réseau (Ethernet et Wi-Fi, VPN…) : choisissez la bonne dans « Carte réseau », page Cette machine.
- Deux pilotées ne peuvent pas porter le même nom : la seconde est refusée et son menu l'indique. Changez son « Nom affiché ».

**Une pilotée n'est pas là où je l'attends.** Dans les réglages de la principale, page Écrans, déplacez-la sur la grille.

**Les touches `²` / `@` et `<` / `>` sont inversées.** Réglez `[keyboard] iso_swap = "on"` (ou `"off"`) sur la pilotée macOS, puis redémarrez Baskul.

**Le défilement va dans le mauvais sens, trop vite ou trop lentement.** Voir la section `[scroll]` ci-dessus.

**Précédent / suivant (boutons 4/5) ne fonctionne pas dans Safari ou le Finder.** Réglez `side_buttons = "swipe"`.

**Après une mise à jour, macOS ne réagit plus.** Si la nouvelle version n'est pas signée avec le même certificat que l'ancienne (passage depuis la 0.7.1 ou une version antérieure, compilation personnelle…), macOS la considère comme une autre app : l'ancienne autorisation reste cochée dans les Réglages, mais ne vaut plus rien. Au premier lancement d'une nouvelle version, Baskul la fait oublier à macOS puis la redemande : activez **Baskul** dans *Accessibilité* (et *Surveillance de l'entrée* sur une principale), et Baskul redémarre tout seul. Si rien ne se passe, choisissez **Autoriser Baskul (Accessibilité)…** dans le menu de l'icône. En dernier recours, supprimez Baskul de la liste (bouton **−**), puis ajoutez-la à nouveau (**+**).

Pour éviter cette manipulation avec vos compilations locales, signez-les toujours avec le même certificat (voir [Certificat de signature](#certificat-de-signature)) : `CODESIGN_IDENTITY="Baskul" ./scripts/build-macos.sh`.

**Win + L verrouille la principale Windows, même quand le curseur est sur une pilotée.** C'est une limite de Windows, comme Ctrl + Alt + Suppr : ces combinaisons ne peuvent pas être interceptées. Baskul relâche alors tout proprement.

**Une fenêtre lancée en administrateur sur une principale Windows (Gestionnaire des tâches…).** Windows interdit à un programme normal d'intercepter le clavier quand une telle fenêtre est active. Baskul reprend le premier plan quand vous passez sur une pilotée. Pour couvrir aussi ce cas, lancez Baskul en administrateur.

**Les réglages ne s'ouvrent pas sous Windows.** La fenêtre de réglages utilise WebView2, inclus dans Windows 11 et installé par les mises à jour de Windows 10. Sinon, installez le *WebView2 Runtime* de Microsoft. En attendant, le menu « Ouvrir le dossier de Baskul » donne accès au fichier `config.toml`.

**Journaux**
- Windows : `%APPDATA%\Baskul\baskul.log`
- macOS : `~/Library/Logs/Baskul/baskul.log`
- Linux : `~/.config/Baskul/baskul.log`

Le menu propose aussi **Ouvrir le journal**. Avec `[log] level = "debug"`, chaque touche ignorée et chaque changement d'écran sont détaillés.

**Configuration**
- Windows : `%APPDATA%\Baskul\config.toml`
- macOS : `~/Library/Application Support/Baskul/config.toml`
- Linux : `~/.config/Baskul/config.toml`

---

## Linux (expérimental)

Sous Linux, Baskul se connecte aux autres machines, partage le presse-papiers (texte surtout) et a les mêmes réglages. En revanche, il **ne partage ni le clavier ni la souris** : cette version sert surtout à tester les réglages et la connexion.

```bash
sudo apt install libwebkit2gtk-4.1-0 libayatana-appindicator3-1   # fenêtre de réglages et icône, s'ils manquent
tar xzf Baskul-Linux.tar.gz
./baskul/baskul
```

Au premier lancement, les réglages s'ouvrent. Il n'y a pas d'icône : pour les rouvrir, relancez `./baskul/baskul` (ou `./baskul/baskul --settings`). Pour tester la liaison, choisissez « Pilotée » sous Linux avec le secret de la principale : les deux machines affichent « Connecté », et un texte copié d'un côté se colle de l'autre.

Pour compiler (Debian, Ubuntu) :

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libxdo-dev libssl-dev
./scripts/build-linux.sh      # produit dist/baskul/ et dist/Baskul-Linux.tar.gz
```

---

## Développer l'interface (Tauri + Vue 3)

Baskul est une seule app [Tauri 2](https://tauri.app), dans `app/` : Vue 3, TypeScript, Vite, Yarn 4 et [Naive UI](https://www.naiveui.com). L'exécutable (`app/src-tauri`) héberge Baskul (`baskul-desktop`, qui démarre le cœur `baskul-core`). La fenêtre de réglages n'existe que lorsqu'elle est ouverte ; ses commandes appellent l'API de Baskul dans le même processus :

```
Vue (app/src)  →  commandes Tauri (app/src-tauri)  →  API de Baskul (src/api.rs)  →  cœur
```

L'API écoute aussi en HTTP sur 127.0.0.1, pour les commandes `baskul switch` / `baskul status` et pour un second lancement (qui ouvre la fenêtre de l'instance déjà lancée). Son port et un jeton sont dans `api.json`, à côté de `config.toml`, lisible par l'utilisateur seulement.

```bash
corepack enable          # une fois : active Yarn 4 (champ packageManager)
cd app && yarn install
yarn tauri dev           # Baskul complet, fenêtre de réglages avec rechargement à chaud
yarn dev:mock            # le front seul, dans un navigateur, avec un faux Baskul (http://localhost:5173)
yarn format              # Prettier
yarn lint                # oxlint, ESLint et noms de fichiers
yarn type-check          # vue-tsc
yarn test                # tests (utils, traductions)
```

`yarn dev:mock` remplace Baskul par un faux backend (`src/mocks/tauri.ts`, absent du build) : une machine principale, deux pilotées connectées, la configuration par défaut. L'enregistrement, le redémarrage, la bascule, la saisie d'un raccourci et le démarrage fonctionnent. L'état se choisit dans l'adresse, avant le `#` :

| Adresse | État |
|---|---|
| `http://localhost:5173/` | Principale, deux pilotées connectées |
| `?state=waiting` | En attente des pilotées (ou de la principale) |
| `?state=error` | Erreur de connexion (secret incorrect) |
| `?state=offline` | Baskul n'est pas lancé ; le bouton "Démarrer" le lance |
| `?role=secondary` | Machine pilotée |
| `?welcome` | Premier lancement, ouvre les réglages |

Les paramètres se combinent (`?role=secondary&state=waiting`). Pour juger les performances ou le rendu de la WebView de chaque système, `yarn tauri dev` reste la référence.

Le code suit les conventions de [`AGENTS.md`](AGENTS.md) et de [`docs/conventions/`](docs/conventions/README.md) (les mêmes que le site des Starbreakers) : wrappers `h-*` autour de Naive UI, stores Pinia seuls à appeler Baskul, props typées, commentaires réduits à l'indispensable. La CI vérifie le format, le lint, les types et les tests, ainsi que les messages de commit : [Conventional Commits](docs/conventions/commits.md) (`feat(front): …`, `fix(windows): …`).

- `src/types/Config.ts` reprend la configuration de `core/src/config.rs`. Pour un nouveau réglage : `config.rs` (structure, modèle commenté, validation), puis `types/Config.ts` et la section concernée dans `src/components/settings/`.
- Les stores (`src/stores/`) tiennent l'état et parlent à Baskul : `status` (état en direct, redémarrage), `activity` (activité récente, lue chez Baskul quand elle change), `profiles` (profils de réglages), `settings` (chargement, enregistrement), `arrival` (essai de la commande d'arrivée), `update`, `log`, `network`, `hotkeyCapture`.
- `src/components/LayoutEditor.vue` : la grille des machines (glisser-déposer au pointeur, ou sélection puis clic), avec les calculs dans `src/utils/layoutGrid.ts`.
- Pages (`src/views/`) et menu latéral (`src/AppLayout.vue`) : vue-router. Icônes : [Tabler Icons](https://tabler.io/icons) (`@tabler/icons-vue`).
- **Identité visuelle** (logo, couleurs, thème Naive UI) : [`docs/identite.md`](docs/identite.md).
- **Traductions** : `locales/fr.json` et `locales/en.json`, à la racine du dépôt. La section `app` est lue par [vue-i18n](https://vue-i18n.intlify.dev) (`$t("…")` dans les composants), la section `daemon` par Baskul (`core/src/i18n.rs`, menus et état de la connexion). Pour une nouvelle langue : un fichier de plus, avec les mêmes clés.
- `yarn build` vérifie les types (`vue-tsc`) puis construit le front ; `yarn tauri build` l'intègre à l'exécutable (et, sur macOS, construit `Baskul.app`).

---

## Site de présentation

`site/` est un projet à part, en français et en anglais : Vite, Vue 3, TypeScript, sans rien de commun avec l'app que les conventions.

```bash
cd site && yarn install
yarn dev                 # http://localhost:5173 (anglais) et http://localhost:5173/fr/
yarn format && yarn lint && yarn type-check && yarn test
yarn build               # site/dist, une page toute prête par langue
```

Ses textes sont dans `site/src/locales/`. Il montre des dessins plutôt que des captures, qui vieilliraient à chaque version. Tout est dessiné par une seule ligne de 640 points, qui passe d'un dessin au suivant : l'histoire suit le défilement (`site/src/utils/story/`), les démonstrations sont dans `site/src/utils/line/`. `site/public/preview.jpg` est l'image montrée par les applications où l'adresse est partagée.

L'adresse principale ouvre la page française si le navigateur préfère le français. La langue choisie dans le menu est retenue et passe avant ; `/fr/` ne redirige jamais.

Le workflow `site` le met en ligne sur GitHub Pages à chaque push sur `main` qui touche `site/`, ou à la main (réglages du dépôt : Pages > Source > GitHub Actions). L'adresse vient de ces réglages, elle n'est écrite nulle part dans le code. Les téléchargements visent `releases/latest/download/` : si un fichier de release change de nom, mettre à jour `site/src/utils/links.ts`.

---

## Pourquoi pas de bug des touches mortes ?

Deskflow et Synergy **traduisent les frappes en caractères sur la machine qui a le clavier** (fonction Windows `ToUnicode`). Ils tentent ensuite de retrouver, sur l'autre machine, quelle touche produirait ce caractère. Or `ToUnicode` *consomme* l'état des touches mortes de Windows. Résultat : `^` puis `e` donne `^e`, `ê` en double, ou rien du tout. Il faut aussi deviner des correspondances entre des dispositions qui ne sont pas les mêmes (AZERTY PC et AZERTY Mac diffèrent).

Baskul ne traduit **rien**. Sur la principale, un hook bas niveau (Windows) ou un `CGEventTap` (macOS) lit le **code physique** de chaque touche (scancode, keycode). Baskul le convertit en code **USB HID**, puis en code de la pilotée, et l'injecte. La composition `^` + `e` → `ê` est faite par le système de la pilotée, avec sa propre disposition. L'état des touches mortes de la principale n'est jamais touché.

Deux détails de Windows sont gérés :
- **AltGr** : Windows génère un faux « Ctrl gauche » en même temps qu'AltGr. Baskul le filtre, et la pilotée ne reçoit que la touche AltGr (⌥ droite sur macOS).
- **Claviers ISO** (européens) : les touches `²` et `<` sont échangées comme le fait macOS pour ses claviers ISO. Le réglage `iso_swap` le contrôle.

---

## Architecture

Trois crates, du plus général au plus particulier :

- le **cœur** (`core/`, `baskul-core`) ne dépend d'aucun système ni d'aucune interface. Il tourne dans ses propres threads et n'attend jamais l'interface ;
- la **couche système** (`src/`, `baskul-desktop`) : capture et injection du clavier et de la souris, contenu et actions de l'icône, bulle, API locale, ligne de commande, journaux, mises à jour. Sous Windows et Linux, elle tourne dans son propre thread, avec sa propre boucle de messages ; sur macOS, sur la boucle principale ;
- l'**app** (`app/src-tauri`, `baskul`) : l'exécutable, avec Tauri. Elle démarre la couche système, dessine l'icône (zone de notification, barre des menus) et ouvre la fenêtre de réglages à la demande.

```
core/src/          cœur (baskul-core)
  lib.rs           liste des modules, version
  services.rs      assemblage : réseau + presse-papiers + routage, commande `switch`
  switch.rs        machine désignée par son nom (commande `switch`)
  config.rs        configuration TOML commentée (créée au 1er lancement)
  protocol.rs      messages (postcard)
  crypto.rs        chiffrement Noise NNpsk0 (clé dérivée du secret)
  net.rs           connexions TCP (une par pilotée), reconnexion, priorité souris/clavier > presse-papiers
  discovery.rs     découverte automatique (Bonjour / mDNS)
  iface.rs         cartes réseau
  keymap.rs        table USB HID ↔ scancode Windows ↔ keycode Mac (données Chromium)
  geometry.rs      écrans, bords, conversion des positions
  primary.rs       logique de la principale (grille, bascule, routage des touches…)
  secondary.rs     logique d'une pilotée (position, sortie par le bord…)
  clipboard.rs     presse-papiers (texte, HTML, images d'origine, fichiers en flux), relais, anti-écho
  hotkey.rs        raccourcis
  capture.rs       saisie d'un raccourci pour l'app (crochet clavier)
  smooth.rs        défilement fluide (algorithme de Mac Mouse Fix, simulation du trackpad)
  status.rs        état de la connexion, partagé avec l'icône et l'app
  activity.rs      activité récente (connexions, bascules…), déduite de l'état
  arrival.rs       commande d'arrivée : attente de sa réponse, déplacements pendant ce temps
  latency.rs       temps d'aller-retour avec chaque machine (diagnostic réseau)
  pairing.rs       ajout d'une machine par code court (SPAKE2, puis Noise)
  i18n.rs          traductions des menus et de l'état (locales/*.json)
src/               couche système (baskul-desktop)
  lib.rs           démarrage (prepare, start), arguments, instance unique, reprise des réglages de Bascule
  update.rs        mises à jour (Releases GitHub, SHA-256, installation, redémarrage)
  icon.rs          image de l'icône (couleur ou monochrome)
  tray.rs          icône : image, info-bulle, menu et actions, quel que soit le système
  logging.rs       journaux
  history.rs       activité récente gardée dans activity.json
  programs.rs      programmes au premier plan qui suspendent les bords ou comptent comme une activité
  profiles.rs      profils de réglages (profiles.json)
  transfer.rs      export et import des réglages (JSON)
  arrival.rs       commande d'arrivée : lancement, variables, lecture de la réponse, essai
  pair.rs          appairage par code : code de la principale, saisie sur la pilotée
  api.rs           API : fenêtre de réglages (dans le processus) ; commandes et second lancement (127.0.0.1 + jeton)
  cli.rs           commandes `baskul switch …` et `baskul status`
  platform/
    windows.rs     hooks bas niveau, masquage du curseur, SendInput, presse-papiers, bulle, actions de l'icône
    macos.rs       CGEventTap, CGEventPost, gestes, Verr. Maj (IOKit), presse-papiers, bulle, actions de l'icône
    linux.rs       version minimale (connexion, presse-papiers, réglages, actions de l'icône)
    unix.rs        shell de la commande d'arrivée, commun à macOS et Linux
locales/           traductions (fr, en), partagées par Baskul et l'app
app/               app Baskul : Tauri 2 + Vue 3 + Naive UI
  src/             front de la fenêtre de réglages : vues, composants, wrappers h-*, stores Pinia (docs/conventions/)
  src-tauri/       exécutable : démarrage de Baskul, icône (tray.rs), fenêtre de réglages, notifications, commandes Tauri
site/              site de présentation : Vite + Vue 3
```

Tests : `cargo test -p baskul-core -p baskul-desktop` (dont des tests de bout en bout sur de vraies connexions TCP, avec plusieurs pilotées). Le code Windows et macOS se vérifie aussi depuis Linux avec `./scripts/xcheck.sh`.
