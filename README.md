# Hypha Launcher

Это лаунчер ориентированный на разработку модов для hytale.

> https://en.wikipedia.org/wiki/Hypha

[For AI / AGENTS.md / Developers](./DEVELOP.md)

## Design

Минимальный ф-ционал:

- authentication: login/logout and save token;
- открытие директории игры;
- показ версии игры (current/previous) - может использовать multiversions?;
- [+] поведение при запуске (свернуть/закрыть/ничего не делать);
- [+] running time elapsed;
- autoupdate или проверка обновлений при запуске.

Что не будет реализованно из нативного лаунчера: multiaccounts; news; social linkds; patchline; i18 и выбор языка; launch previous; uninstall;

What i want add:

- remote_ss runtime (через systemd-run), see [Kamal](https://kamal-deploy.org);
  - scope политики;
- kill running game;
- disassemble server file;
- multiversions;
- multiaccounts;
- mod list;
- integration with mod resources (like curseforge, modrinth, etc.);
- map/world preview and editor;
- dev server functional;
- inspect mod (what included, verify built mod, etc.);
- modpack supports;
- [?] char preview/preset;
- [?] launch lock screen;
- [?] custom background;
- table of mods (cool selector, acsessible, multiselect, inspect)

```scheme
hypha-launcher/
├── bun.lock
├── Cargo.lock
├── Cargo.toml
├── crates
│   ├── backend
│   │   ├── Cargo.toml
│   │   └── src
│   └── frontend
│       ├── build.rs
│       ├── capabilities
│       ├── Cargo.toml
│       ├── icons
│       ├── src
│       └── tauri.conf.json
├── DEVELOP.md
├── index.html
├── package.json
├── public
│   ├── tauri.svg
│   └── vite.svg
├── README.md
├── src [FSD?]
│   ├── App.vue
│   ├── assets
│   │   └── vue.svg
│   ├── main.ts
│   └── vite-env.d.ts
├── tsconfig.json
├── tsconfig.node.json
└── vite.config.ts
```

## TODO

- [?] Hypha-Proxy - api gateway for hytale servers.

- [-] hytale server on rust - плохая идея, очень большие трудозатраты и околонулевой смысл, т.к. моды либо не будут совместимы, либо нужно будет писать прослойка для портирования.

## Resources

- [nspawn (for systemd-nspawn) / github.com](https://github.com/nspawn/nspawn)
- [Server Manual / support.hytale.com](https://support.hytale.com/hc/en-us/articles/45326769420827-Hytale-Server-Manual)
- [Mod Organizer 2 / github.com](https://github.com/ModOrganizer2/modorganizer)
- [Vortex Mod Manager / github.com](https://github.com/Nexus-Mods/Vortex/)
- [MCreator / mcreator.net](https://mcreator.net)
- [PrismLauncher](https://github.com/PrismLauncher/PrismLauncher)
- [Pandoralauncher / github.com](https://github.com/Moulberry/PandoraLauncher/)
- [Simple containers runtime - bonkers / github](https://github.com/owlpharoah/b0nkers/blob/main/src/main.rs)
- [Algorithm logs templating - logdraing / thekeeper.io](https://thekeeper.io/blog/logdrain-log-template-mining-in-rust/)
