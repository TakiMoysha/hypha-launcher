# WIP

Сейчас исключительно как раннер для hytale server, далее можно добавить:

- bare окружение для запуска java приложения;
- песочница для работы агентов, что бы вместо `/tmp` использовали agent-runner-helper `unshare` и `chroot`.

# Architecture review: hypha-runner

### Context.

Domain language from the code: universe (a Hytale game server), untime (bare / container / nixbox), work dir (state root), game install dir (where the server jar/assets live), server jar.

Candidate 1 — Deepen the runtime interface: collapse JarArguments + the dispatch bag (Strong)

- Files: runtimes/mod.rs:39-58, runtimes/prelude.rs:5-36, runtimes/bare.rs:14-70, runtimes/nixbox.rs:232-244
- Problem: the interface is shallow — JarArguments is a 5-field data bag whose only purpose is to carry values the caller already held, and clean(&self) on the trait discards its parameters (Runtimes::clean(universe, config) calls inner().clean() which takes nothing). Every runtime ignores most of the bag: container uses none of it, nixbox only reads server_jar.
- Solution: one interface — run_universe(universe, config) — that absorbs arg construction and jar discovery (currently Runtimes::run builds the bag above the seam, so the interface doesn't express the actual flow: discover jar → build argv → spawn → stream → wait). clean becomes clean(universe) and stops discarding its inputs.
- Wins: interface shrinks from 7 pieces to 1 method · locality: "what it takes to launch a universe" concentrates in one method · delete the data bag · dead parameters die.

- Deletion test: deleting JarArguments doesn't move complexity anywhere — the runtimes never unpack it — it dissolves it.
  Candidate 2 — Process-spawn adapter behind a seam in bare (Worth exploring)
- Files: runtimes/bare.rs:18-54, runtimes/prelude.rs
- Problem: the interesting logic (assembling java -jar <jar> --universe <name> + jvm opts + cwd) is inseparable from the IO (spawning a real java, piping stdout/stderr). The only test surface is JarRuntime::run, which runs a real process to completion — no seam, and "one adapter = hypothetical seam, two = real": there are zero adapters, so the command-assembly can't be tested.
- Solution: the runtime produces a launch plan (argv, cwd, stdio policy) as pure data; a single process-spawning adapter consumes it — tokio::process::Command in prod, an in-memory recording adapter in tests.
- Wins: leverage: one pure interface, two adapters · tests assert exact argv/cwd without a JVM · log-streaming logic (two near-identical tokio::spawn blocks, bare.rs:36-54) folds into one.
  Candidate 3 — Deepen RunnerConfig: one GameInstall layout module, fix the leaky parser (Worth exploring)

- Files: config.rs:33-70 (five *_path methods), config.rs:152-171 (from_str)
- Problem: the "game install layout" concept (a version → jar, assets, base dir) is real depth, but it's smeared across five micro-methods each matching on "latest" and hardcoding the same /install/release/package/game/latest/... tree. Worse: from_str silently turns unknown keys into JVM flags (config.rs:162) — a typo in hypha-runner.toml becomes a launch argument, and the [default] section header isn't parsed at all.
- Solution: one GameInstall module — layout(version) -> jar, assets, base_dir in a single call — absorbing the five methods; unknown config keys error loudly instead of leaking into default_jvm_opts.
- Wins: locality: install-layout knowledge in one module · parser stops leaking · this is the only tested module (2 tests) and both are weak ("doesn't panic"); a deepened module earns a real test surface.
  Candidate 4 — Nixbox: bring the sandbox depth behind the interface (Speculative)

- Files: runtimes/nixbox.rs:61-185, 187-230, 232-244
- Problem: the deepest code in the crate (mount_proc, mount_dev/mknod, setup_fs, setup_cgroups, Drop teardown) lives off the interface — JarRuntime::run for nixbox is todo!(), the unshare/pivot_root steps are commented out, and teardown happens implicitly in Drop while the interface's clean() is unimplemented. Cleanup is split across two places, one unobservable.
- Solution: when the sandbox is built, sequence fs → cgroups → namespace → exec behind one deep run(); explicit clean() over Drop for locality.
- Wins: locality: teardown not split between destructor and trait · the depth becomes reachable and testable.
- Note: preemptive — run() isn't implemented yet, so this shapes the module before the todo!() fills in.
  Top recommendation

Candidate 1 first. It's the strongest and the cheapest: deleting the data bag and dead parameters shrinks the interface immediately, and it's the precondition for 2 and 4 — every runtime inherits the deeper run_universe/clean(universe) seam, after which the spawn adapter (2) and the sandbox sequencing (4) slot in without re-cutting the interface.
Execution step: once you approve, I'll write the self-contained HTML report (Tailwind + Mermaid via CDN, before/after diagrams per candidate) to $TMPDIR/architecture-review-<timestamp>.html, open it with xdg-open, and then ask:
Which of these would you like to explore?

# Some Thoughts

> Переход на новый API, со старого.
> nix не поддерживает новый api, есть https://github.com/mahkoh/uapi, https://docs.rs/rustix/latest/rustix/mount/

Управление монтированием (файловые системы, ремонтирование, bind-монтирование и изменение свойств) — это фундаментальный аспект системной безопасности и изоляции (включая контейнеризацию). Исторически ядро Linux предоставляло лишь базовые («barebones») и монолитные хуки для настройки этих политик, что усложняло реализацию безопасных политик и изоляции.

Архитектура нового API монтирования:

Новый API заменяет старый системный вызов `mount()` на набор специализированных операций на базе файловых дескрипторов:

- `fsopen()` и `fsmount()`: создают контекст файловой системы и отсоединенные монтирования (detached mounts), существующие независимо от дерева монтирования конкретного пространства имен.
- `open_tree()`: позволяет клонировать существующие деревья монтирования или создавать bind-монтирования в виде дескрипторов.
- `move_mount()`: переносит и привязывает отсоединенное монтирование в нужную точку файловой иерархии.
- `mount_setattr()`: гибко управляет атрибутами и флагами монтирования.

Новый API предоставляет fine-grained механизм делегирования привилегий. Легко и безопасно инъецировать монтирования в непривелегированные пространства (mount и user namespaces) без необходимости использовать громоздкие обходные пути вроде сложных туннелей распространения монтирований (mount propagation tunnels), что активно используется в современных средах (например, LXD и systemd). И эффективный мониторинг через `statmount` и `listmount`.

**varlinks** - механизм общения между systemd процессами (аналоги d-bus).

- [Managing the new mount api / youtube.com](https://www.youtube.com/watch?v=hMOQhHHnp1A)
- [An API for systemd PC / media.ccc.de](https://media.ccc.de/v/all-systems-go-2026-433-an-api-for-systemd-machines#t=50)

## Implementation Approach

1. Transient unit + параметры: `systemd-run -p MemoryMax=2G -p TasksMax=1024 -p DynamicUser=yes ...` все что реализуется в nixbox есть в systemd.
2. Unit с `RootDirectory=`/`RootImage=` (chroot-уровень): `systemd-run -p RootImage=/srv/hyrun/base.erofs -p WorkingDirectory=/data java -jar server.jar`. `RootImage=` монтирует образ (erofs/squashfs) через loop + mount namespace. Rootfs-изоляция, read-only base + workdir одним параметром.
3. systemd-nspawn (machinectl) - обвязка для всего этого, не нужно самому городить.

- machinectl start/stop/shell — тот же CLI-паттерн, что и systemctl;
- логи внутреннего systemd в общем journal (journalctl -M myunit);
- можно запускать сервис внутри как машину: systemd-nspawn -D rootfs -- java -jar ... без полного systemd внутри.
- nixbox наиболее близок к nspwan

4. LXC / LXD (incus) - круто, но не, лучше podman.
