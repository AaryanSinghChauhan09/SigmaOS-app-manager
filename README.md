# SigmaOS-app-manager

Application and desktop entry management for SigmaOS.

## Features

- **Applications**: Register/remove by ID with name and executable
- **Categories**: Audio, video, development, education, game, graphics, network, office, science, settings, system, utility
- **Metadata**: Generic name, description, icon, desktop file, version, source
- **Status Tracking**: Installed, available, upgradable, removed
- **Launch Tracking**: Launch count and last run time
- **Pin/Hide**: Pin to favorites, hide from menus
- **Visibility Filter**: List visible (not hidden) apps
- **Most Launched**: Top N most-used applications
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/app-manager.json`

## CLI

```
sigmaos-app-manager register <id> <name> <exec>
sigmaos-app-manager remove <id>
sigmaos-app-manager list
sigmaos-app-manager get <id>
sigmaos-app-manager category <cat>
sigmaos-app-manager pinned
sigmaos-app-manager visible
sigmaos-app-manager launch <id>
sigmaos-app-manager pin <id> [true|false]
sigmaos-app-manager hide <id> [true|false]
sigmaos-app-manager icon-theme <theme>
sigmaos-app-manager stats
sigmaos-app-manager top <n>
sigmaos-app-manager path
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-desktop](https://github.com/AaryanSinghChauhan09/SigmaOS-desktop) — Desktop session helper for SigmaOS — Hyprland session doctor, config validation, wallpaper/theme management, lock/idle, session info (compositor itself is SigmaOS-wayland-compositor)
- [SigmaOS-window-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-window-manager) — Wayland-compatible tiling and floating window management
- [SigmaOS-package-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-package-manager) — Package backend API with pacman and Debian-compatible APT adapters and a transaction engine.
