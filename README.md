# quac

Quick Access: Shortcut-Manager für Python-Skripte. Statt jedes Mal den vollen Pfad zu tippen, vergibt man einmal einen Namen und ruft das Skript danach damit auf.

## Installation

Rust wird benötigt ([rustup.rs](https://rustup.rs)).

```bash
git clone <repo-url>
cd quac
cargo install --path .
```

## Verwendung

### Shortcut anlegen

```bash
quac add shortcut_name /path/to/the/python/script.py
```

Relative Pfade sind erlaubt und werden beim Anlegen in absolute umgewandelt. Existiert die Datei nicht, bricht der Befehl mit einer Fehlermeldung ab. Ein bestehender Shortcut mit gleichem Namen wird überschrieben.

### Skript ausführen

```bash
quac shortcut_name
```

Ein- und Ausgabe laufen direkt durchs Terminal, `print()` und `input()` funktionieren wie beim direkten Aufruf. Der Exit-Code des Skripts wird weitergereicht, Verkettungen wie `quac caesar && echo fertig` verhalten sich also wie erwartet.

### Shortcuts anzeigen

```bash
quac list
```

### Shortcut löschen

```bash
quac remove shortcut_name
```

Löscht nur den Eintrag, nicht die Python-Datei.

## Speicherort

Die Shortcuts liegen als JSON in `~/.config/quac/shortcuts.json` (Linux). Die Datei lässt sich von Hand bearbeiten:

## Voraussetzungen

`python3` muss im PATH liegen. Skripte, die ein venv brauchen, funktionieren nur, wenn dieses vor dem Aufruf aktiviert ist.

## Hinweis zu WSL

Pfade müssen in der Linux-Schreibweise angegeben werden (`/home/marius/...`), nicht als Windows-UNC-Pfad (`\\wsl.localhost\Ubuntu\...`).