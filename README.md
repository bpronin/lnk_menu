# LnkMenu

Windows system-tray app that turns a folder of `.lnk` shortcuts into a nested right-click menu.

## Features

- **Tray menu from shortcuts** — right-click the tray icon to open a menu built from `.lnk` files
- **Folders as submenus** — subfolders under the shortcuts root become nested menu items
- **Open folder quickly** — left-click the tray icon to open the shortcuts folder in Explorer
- **Shortcut icons** — optional icons next to menu items (configurable)
- **Theme-aware tray icon** — hamburger icon adapts to light/dark Windows taskbar
- **Fluent UI** — uses Windows 11 Fluent theme accents and light/dark styles

## Usage

1. Start LnkMenu — a hamburger icon appears in the system tray.
2. Put `.lnk` shortcuts in the shortcuts root folder (default: `menu_data` next to the app).
3. Use subfolders for groups (e.g. `menu_data/Audio/...`).
4. Right-click the tray icon to launch items; left-click to open the folder; choose **Выйти** to quit.

## Configuration

Settings are stored in `settings.toml` beside the executable:

```toml
shortcuts_root_path = "MenuData"
show_shortcut_icons = true
```

| Setting | Description |
|---|---|
| `shortcuts_root_path` | Folder scanned for `.lnk` files and subfolders |
| `show_shortcut_icons` | Show associated icons in the menu |

