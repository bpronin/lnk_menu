# LnkMenu

Windows system-tray app that turns folders of `.lnk` shortcuts into a nested right-click menu.

## Features

- **Tray menu from shortcuts** — right-click the tray icon to open a menu built from `.lnk` files
- **Multiple roots** — collect shortcuts from several folders into one menu
- **Folders as submenus** — subfolders under each shortcuts root become nested menu items
- **Open folder quickly** — left-click the tray icon to open the shortcuts folder in Explorer (or pick a root when several are configured)
- **Shortcut icons** — optional icons next to menu items (configurable)
- **Theme-aware tray icon** — hamburger icon adapts to light/dark Windows taskbar
- **Fluent UI** — uses Windows 11 Fluent theme accents and light/dark styles

## Usage

1. Start LnkMenu — a hamburger icon appears in the system tray.
2. Put `.lnk` shortcuts in a shortcuts root folder (default: `menu_data` next to the app).
3. Use subfolders for groups (e.g. `menu_data/Audio/...`).
4. Right-click the tray icon to launch items; left-click to open a root folder; choose **Exit** to quit.

## Configuration

Settings are stored in `settings.toml` beside the executable:

```toml
shortcuts_root_paths = ["MenuData", "D:\\ExtraShortcuts"]
show_shortcut_icons = true
```

| Setting | Description |
|---|---|
| `shortcuts_root_paths` | Folders scanned for `.lnk` files and subfolders; contents are merged into one menu |
| `show_shortcut_icons` | Show associated icons in the menu |

The legacy single-path key `shortcuts_root_path` is still accepted when loading settings.

