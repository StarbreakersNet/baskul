# Identité visuelle

Baskul fait passer le clavier et la souris d'un écran à l'autre : le logo montre ce passage, et l'interface le rejoue avec les vraies machines. Tout ce qui est plein a le clavier et la souris ; tout ce qui est en contour les attend.

![Logo, icônes et palette](../brand/apercu.png)

## Logo : le passage

Un seul cadre pour deux écrans. L'écran de gauche, quitté, est en contour et s'ouvre sur le bord commun ; celui de droite, actif, est plein. Le curseur franchit ce bord et s'inverse : plein à gauche, évidé à droite.

| Fichier (`brand/`) | Usage |
|---|---|
| `logo/baskul-mark.svg` | Marque seule, à partir de 48 px |
| `logo/baskul-mark-small.svg` | Marque de 16 à 32 px : traits et curseur plus épais. Copiée dans `app/src/assets/logo.svg` |
| `logo/baskul-mark-mono.svg`, `baskul-mark-small-mono.svg` | Une seule couleur (`currentColor`) |
| `logo/baskul-logo-light-bg.svg`, `baskul-logo-dark-bg.svg`, `baskul-logo-mono.svg` | Marque et nom |
| `logo/baskul-wordmark.svg` | Nom seul. Copié dans `app/src/assets/wordmark.svg` |
| `app-icon.svg`, `windows-icon.svg` et leurs variantes `-small` | Icône de l'application : marque blanche sur violet |
| `installer/` | Images de l'installateur Windows et de la fenêtre du dmg, où glisser l'app sur Applications rejoue le logo. Exportées dans `app/src-tauri/installer/` |

- Dégradé de la marque : `#b3aeff` vers `#5b36e8` (`MARK_LIGHT` et `MARK_DEEP` dans `naiveTheme.ts`). Icône : `#8674ff` vers `#5532dc`.
- Nom : "baskul" en minuscules, Space Grotesk SemiBold, converti en tracés : la police n'est pas livrée avec l'application.
- Marge autour du logo : au moins la hauteur du curseur, soit un tiers de celle de la marque.
- À ne pas faire : étirer, tourner, changer les couleurs du dégradé, inverser le côté plein (sauf l'icône d'état), poser la marque en dégradé sur un fond violet (prendre la version blanche).
- Les fichiers sont tous produits par un script. Ne plus lancer `yarn tauri icon` : il ferait les petites icônes depuis la grande marque, illisible à 16 px. Police : [Space Grotesk](https://fonts.google.com/specimen/Space+Grotesk) (licence OFL).

```bash
pip install fonttools skia-pathops cairosvg pillow
python3 brand/tools/build.py SpaceGrotesk.ttf .
```

### Icône d'état

L'icône de la barre des menus et de la zone de notification est la marque des petites tailles, dessinée par `src/icon.rs`. L'écran plein change de côté avec le clavier et la souris.

| État | En couleur | Monochrome |
|---|---|---|
| Clavier et souris sur la principale | Vert, plein à gauche | Plein à gauche |
| Clavier et souris sur une pilotée | Vert, plein à droite (le logo) | Plein à droite |
| En attente | Gris | L'écran de droite est estompé |
| Erreur | Rouge | Tout est estompé et barré |

Si `MARK_SMALL` change dans `brand/tools/marks.py`, les cotes de `src/icon.rs` changent aussi.

### Dans la fenêtre

`BrandMark.vue` dessine la même marque avec un curseur qui peut aller et venir (démarrage, À propos, bienvenue) ; `BrandName.vue` affiche le nom dans la couleur du texte.

## Couleurs

Toutes les couleurs sont dans le thème Naive UI, `app/src/utils/naiveTheme.ts`. Chaque famille (`primary`, `info`, `success`, `warning`, `error`) y est déclarée par trois teintes : couleur, survol, appui ; l'accent, une seule fois par thème (`ACCENT_LIGHT`, `ACCENT_DARK`), sert à `primary` et à `info`.

| Rôle | Clair | Sombre |
|---|---|---|
| Accent (`primary`, `info`) : violet, teinte OKLCH 285° | `#745af4` | `#968cff` |
| Succès | `#16a34a` | `#4ade80` |
| Avertissement | `#d97706` | `#fbbf24` |
| Erreur | `#dc2626` | `#f87171` |
| Fond | `#f4f6fb` | `#0d1020` |
| Cartes, barre latérale | `#ffffff` | `#151a2e` |
| Texte | `#151a2d` | `rgba(236, 239, 255, 0.94)` |
| Texte secondaire | `#5f6683` | `rgba(236, 239, 255, 0.62)` |

L'accent est choisi hors des couleurs d'état, pour qu'un élément d'accent ne se lise jamais comme un état : sa teinte (OKLCH) est à plus de 30° de l'erreur (vers 25°), de l'avertissement (60 à 85°) et du succès (vers 150°, aussi le vert de Metrx). La zone libre va d'environ 185° à 355° ; le violet à 285° est à 97° de l'état le plus proche, l'erreur. Sa luminosité donne un contraste d'au moins 4,5 : 4,65 avec le texte blanc des boutons en clair, 6,15 sur les cartes en sombre. Survol et appui : même teinte, un peu plus claire ou plus foncée.

Ce que Naive UI ne dessine pas se calcule depuis le thème (`useThemeVars()`), sans variable à part :

| Élément | Couleurs | Où |
|---|---|---|
| Scènes : écran plein, contour, halo, bord allumé, fond quadrillé | `primaryColor`, `bodyColor` et le dégradé de la marque | `useSceneColors.ts` |
| Fond et bord des alertes, opaques | Couleur d'état mélangée à `cardColor` (`mixRgb`) | `alertColors` dans `naiveTheme.ts` |
| Fond animé | `primaryColor`, et deux voisines : sa teinte tournée de +40° (magenta) et de -40° (bleu) | `AppBackground.vue`, `rotateHue` (`utils/color.ts`) |
| Teintes transparentes de l'accent (survol des menus, étiquettes en sombre) | `primaryColor` rendu translucide | `withAlpha` dans `naiveTheme.ts` |

## Scènes

L'interface dessine ce qu'elle règle, avec les pièces du logo (`components/scene/`) : `SceneStage` (fond quadrillé, sans grille quand la carte est en verre), `SceneScreen` (écran en contour, plein, hors ligne ou qui se remplit) et `SceneCursor`.

| Page | Dessin | Ce qu'il montre |
|---|---|---|
| Accueil | `DeskScene` | Les machines à leur vraie place, celle qui a le clavier et la souris, les bords ouverts. Un clic sur un écran y envoie le curseur, suivi de ses trois points |
| Menu, hors de l'accueil | `MiniDesk` | Le même bureau, en vignette |
| Cette machine | `RoleChoice`, `LinkPicture` | Les deux rôles ; la liaison, son verrou (secret assez long) et la recherche en cours |
| Écrans | `LayoutEditor` | La grille à réorganiser, les bords ouverts, les coins neutres, la place de la prochaine pilotée |
| Souris | `MousePicture` | La vitesse et le défilement, aux valeurs réglées |
| Clavier | `KeyboardPicture` | Les touches multimédia et leur machine, ou les deux touches échangées |
| Presse-papiers | `ClipboardPicture` | Ce qui passe sur l'autre écran et ce qui reste ; chaque élément se clique |
| Interface | `WindowPicture` | L'icône d'état, la bulle d'arrivée et la notification |
| Mise à jour | `MachineUpdates` | Un écran par machine, qui se remplit avec son téléchargement |

- Un dessin montre toujours l'état ou le réglage réel, jamais un exemple figé.
- Le mouvement s'arrête si le système demande moins de mouvement (`prefers-reduced-motion`).

## Fenêtre

La forme des applications d'Apple, et de Miroar : la barre latérale prend toute la hauteur, collée au bord gauche ; la barre du haut va jusqu'au bord droit. Un trait les sépare du contenu, sans coin arrondi ni ombre. Seules les cartes de la page sont détachées, au-dessus du fond animé.

Structure de `AppLayout.vue` : un `h-layout` avec la barre latérale (`SideMenu.vue`) et une colonne : la barre du haut (`.app-bar` : titre de la page, machine, profil et état), puis la zone qui défile (`h-layout-content`). La zone va jusqu'au bord droit de la fenêtre : la barre de défilement passe à côté des cartes. La barre d'enregistrement (`SaveBar.vue`) flotte en bas, seulement quand des réglages sont modifiés.

- Barre latérale : 204 px, ou 64 px avec les icônes seules quand la fenêtre fait moins de 860 px. Dans une fenêtre basse, seules ses entrées défilent : le logo, les boutons de la fenêtre et le pied restent en place.
- Contenu : 1080 px de large au plus, centré.
- Journal : la page tient dans la fenêtre et seules les lignes défilent (`meta.isFilled` de la route, `is-filled` de `h-card` et de `h-log`).

| | Valeur | Où |
|---|---|---|
| Barre latérale | Couleur des cartes (`cardColor`) | `siderColor` (`AppLayout.vue`) |
| Barre du haut | Couleur de la page (`bodyColor`), 52 px de haut | `barColor` (`AppLayout.vue`), `$bar-height` (`variables.scss`) |
| Fond animé actif | Cartes, barre latérale et barre du haut en verre dépoli : 20 % de transparence, flou de 28 px, fine arête claire en haut des cartes | `glassPanel` (`utils/panelStyle.ts`), fourni par `App.vue` sous `PANEL_KEY` |
| Rayon des cartes | 16 px | `PANEL_RADIUS` (`naiveTheme.ts`) |
| Écart | 16 px autour des cartes et aux bords de la barre du haut | `$page-padding` (`variables.scss`) |

### Boutons de la fenêtre

La fenêtre n'a pas de barre de titre : la barre du haut et le haut du menu servent à la déplacer (`data-tauri-drag-region`), un double-clic l'agrandit.

| Système | Boutons | Où |
|---|---|---|
| Windows | Réduire, agrandir, fermer, sur toute la hauteur de la barre, jusqu'au coin de la fenêtre ; "Fermer" rouge au survol | `WindowControls.vue` |
| Linux | Ronds. Le bureau décide des boutons, de leur ordre et de leur côté : à droite dans la barre du haut, à gauche en haut du menu | `gtk-decoration-layout` (GNOME, KDE…), lu par `window_button_layout` à l'ouverture et à chaque retour sur la fenêtre ; `stores/windowButtons.ts`, `WindowControls.vue` |
| macOS | Ceux du système, posés en haut du menu (84 px de large une fois réduit) | `trafficLightPosition` (`tauri.conf.json`), `.side-menu--topped` |

`show_settings` (`app/src-tauri/src/main.rs`) retire les décorations du système, sauf sur macOS.

## Fond animé

Une grille de points et une nappe de couleur derrière les panneaux de verre, que du bruit simplex fait grossir et s'allumer par vagues. La lueur part de l'écran qui a le clavier et la souris. L'utilisateur choisit le motif dans Réglages → Interface (`ui.background` de `config.toml`) :

| Motif | Valeur | Rendu |
|---|---|---|
| Courant (par défaut) | `current` | Une vague, du violet de l'accent au magenta, avance en diagonale ; les points restent fixes et grossissent à son passage |
| Vague | `wave` | Un nuage dérive entre le violet, le bleu et le magenta |
| Respiration | `breathing` | Grille grise ; seules les crêtes passent à l'accent |
| Onde | `ripple` | Toutes les trois secondes, une onde part de la pastille d'état, dans la couleur de la connexion |
| Aucun | `none` | Pas de fond, panneaux opaques |

- **La lueur suit l'état** : centrée sur l'élément marqué `data-background-focus`, l'écran actif de l'accueil, ou celui de la vignette du menu sur les autres pages ; sinon, la pastille d'état. À une bascule, elle glisse vers le nouvel écran en s'avivant (`utils/backgroundFocus.ts`). Loin d'elle, le motif reste à peine visible. En attente ou en erreur, le fond prend la couleur de l'état.
- **Jamais de texte directement sur le fond** : tout texte est dans un panneau (menu, barre du haut) ou dans une carte.
- Code : `AppBackground.vue` (deux `<canvas>` derrière `NLayout` : la nappe, en basse résolution puis floutée, et les points), motifs dans `utils/backgroundPatterns.ts`, bruit dans `utils/noise.ts`.
- Couleurs : accent et neutre du thème Naive UI, et les deux voisines de l'accent (teinte tournée de ±`NEIGHBOUR_HUE`, 40°).
- 25 images par seconde au plus ; cadence réduite si une image coûte trop (grand écran), jusqu'à 8 par seconde. Arrêté quand la fenêtre est cachée, une seule image fixe si le système demande moins de mouvement.
- Le rendu ne dépend pas de la taille de la fenêtre : grille et motif ancrés au centre de la fenêtre (arrondi au pixel), bruit et taille des points en pixels CSS, onde à vitesse fixe (400 px/s). Agrandir la fenêtre découvre plus de grille de chaque côté, sans rien étirer ; pendant qu'on la redimensionne, le motif suit le centre.
- La pastille d'état pulse au même rythme que l'onde (`PULSE_SECONDS`).
- **Pas d'opacité sur un parent des cartes** : elle couperait leur flou. La transition des pages l'applique donc aux cartes (`main.scss`).
- **Valeurs du fond et des panneaux** : vitesse 0,7, opacité des panneaux 80 %, flou sous les panneaux 28 px, pas de la grille 6 px (`DEFAULT_TUNING`, `stores/backgroundTuning.ts`). En développement seulement (`yarn tauri dev`, `yarn dev:mock`), des curseurs d'essai dans Réglages → Interface permettent de les ajuster, gardés dans la fenêtre ; ailleurs, les valeurs par défaut s'appliquent toujours.

## Formes et texte

- Police du système (`system-ui`, San Francisco, Segoe UI) ; police à chasse fixe du système pour les adresses, les secrets et le journal.
- Rayons : 16 px pour les cartes, 10 px par défaut, 8 px pour les boutons, 6 px pour les étiquettes.
- Un réglage (`SettingRow`) : le nom et son aide à gauche, le champ aligné à droite, sans icône. Les réglages d'un même sujet sont dans une carte (`SettingGroup`), sous leur dessin.
- Icônes Tabler, réservées au menu, aux boutons et aux dessins.

## Dans le code

- Une couleur vient du thème (`useThemeVars()`), ou s'en calcule (`withAlpha`, `rotateHue`, `color-mix`) ; jamais en dur, jamais de variable CSS à part.
- Le fond de `NLayout` est transparent : le fond animé apparaît entre les cartes. Sans lui, c'est le fond du thème (`bodyColor`).
