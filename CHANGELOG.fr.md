# Journal des modifications

La traduction française de [`CHANGELOG.md`](CHANGELOG.md), ligne pour ligne.

## [Unreleased]

### Nouveautés

- « Revenir à la … maintenant », dans les réglages avancés après avoir quitté le canal beta ou alpha : la dernière version du canal choisi s'installe tout de suite, sur cette machine seulement, réglages gardés

### Changements

- Un réglage que Baskul ne connaît pas dans `config.toml` est ignoré et signalé dans le journal, au lieu de l'empêcher de démarrer

## [0.14.0] - 2026-12-27

### Nouveautés

- Un installateur pour Windows, `Baskul-Windows-Setup.exe` : Baskul va dans le bon dossier et dans le menu Démarrer, sans droits administrateur, et se retire depuis les applications installées, lancement au démarrage compris. Les réglages sont gardés, sauf demande contraire. Un Baskul déjà utilisé n'a rien à faire
- Une image disque pour macOS, `Baskul-macOS.dmg` : glissez Baskul sur Applications

## [0.13.1] - 2026-12-24

### Nouveautés

- « Tout mettre à jour » se lance aussi depuis une pilotée, qui montre où en est chaque machine. La principale doit déjà avoir cette version

## [0.13.0] - 2026-12-24

### Nouveautés

- Canal de mise à jour, dans les réglages avancés : stable, beta (les nouveautés en avance) ou alpha (des essais). « Tout mettre à jour » amène aussi les autres machines à la beta ou à l'alpha de la principale
