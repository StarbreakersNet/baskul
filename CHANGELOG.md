# Changelog

What changes for the people who use Baskul, from the version after 0.12.2. The notes of the older versions are on the [Releases](https://github.com/StarbreakersNet/baskul/releases) page.

The format is based on [Keep a Changelog](https://keepachangelog.com/) and the versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- "Go back to … now", in the advanced settings after leaving the beta or alpha channel: the latest version of the chosen channel is installed at once, on this computer only, settings kept

### Changed

- A setting that Baskul does not know in `config.toml` is ignored and reported in the log, instead of preventing it from starting

## [0.14.0] - 2026-12-27

### Added

- An installer for Windows, `Baskul-Windows-Setup.exe`: Baskul goes to the right folder and the Start menu, without administrator rights, and is removed from the installed apps, start with Windows included. Settings are kept unless you ask otherwise. A Baskul already in use has nothing to do
- A disk image for macOS, `Baskul-macOS.dmg`: drag Baskul onto Applications

## [0.13.1] - 2026-12-24

### Added

- "Update all" can also be started from a secondary, which shows the progress of every machine. The primary must already have this version

## [0.13.0] - 2026-12-24

### Added

- Update channel, in the advanced settings: stable, beta (new features early) or alpha (experiments). "Update all" also brings the other machines to the primary's beta or alpha
