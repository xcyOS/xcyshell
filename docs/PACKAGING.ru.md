# Сборка пакетов

[English](PACKAGING.md) · Русский

Как xcyshell собирается в пакеты, где он ищет системные файлы и что меняет пакетная сборка.
Шаблоны xbps лежат в [xcyOS/pkgs](https://github.com/xcyOS/pkgs).

## xcyOS и Void

| Пакет | Шаблон | Что в нём |
|---|---|---|
| `xcyshell` | `srcpkgs/xcyshell` | `xcyshelld` (и команда `xcyshell`), `xcyshell-agents` с порталом и службой D-Bus, `xcyshell-updates`, `xcyshell-game`, пиксельные шрифты в `/usr/share/fonts/xcyshell` |
| `xcy-files`, `xcy-view`, `xcy-play`, `xcy-shot` | `srcpkgs/xcy-apps` | программы из [xcyOS/apps](https://github.com/xcyOS/apps), по подпакету на каждую; `xcy-apps` тянет все четыре |
| `xcy-login` | `srcpkgs/xcy-login` | экран входа из [xcyOS/login](https://github.com/xcyOS/login) и его `greet-session` |
| `xcyos-xcywm` | `srcpkgs/xcyos-xcywm` | весь рабочий стол: xcywm, xcyshell, программы и спутники сеанса |

Каждый шаблон закрепляет коммит своего репозитория и контрольную сумму архива GitHub. Пакет
собирается командой `./xbps-src pkg xcyshell` в дереве void-packages с этим шаблоном.

Сборка *пакетная* (функция Cargo по умолчанию): обновление, установщик и загрузка выпусков
выключены, а шаблон оставляет метку `/usr/share/xcyshell/package-managed`. Записи XDG autostart
нет: в xcyOS шелл запускает сеанс (`xcy shell launch`), поэтому он не работает рядом с другим
выбранным шеллом.

## Сборка из исходников

```sh
cargo build --release --locked --workspace --exclude xcyshell-dev --manifest-path shell/Cargo.toml
```

Сборка без функции `package-managed` сохраняет обновление из исходного проекта, которое xcyOS не
поставляет и не поддерживает.

## Runit и система

- Выключение и перезагрузка идут через `loginctl` из elogind; проверки здоровья и `xcyshell report`
  читают состояние служб runit и пользовательских служб Turnstile вместо systemd.
- Шелл находит помощник polkit и MTP-модуль gvfs без жёстких путей FHS; gvfs ищется через
  `XDG_DATA_DIRS`.
- Шрифты: сначала `~/.local/share/fonts/xcyshell`, затем `fonts/xcyshell` в `XDG_DATA_DIRS`
  (`/usr/share/fonts/xcyshell` из пакета).

## Системные файлы

Экран входа: greetd запускает `/usr/libexec/xcy-login/greet-session` от своего пользователя. Он находит
`bin/xcy-login` от своей папки (`XCY_LOGIN` называет другой), niri в `PATH`, сеансы в папках
`wayland-sessions` из `XDG_DATA_DIRS`, а xcy-login находит шрифты в `share/xcy-login/fonts` рядом
со своим бинарником (`XCY_LOGIN_FONTS`). Нужны три папки, их создаёт пакет:
`/var/lib/xcy-login/look` (то, что публикует для него шелл), `/var/lib/xcy-login/state` (0700) и
`/var/lib/xcy-login/log`, принадлежащие пользователю greetd.

## Обновления

Обновление и откат — средствами xbps. В пакетной сборке вкладка обновлений показывает, что
предлагает xbps, и открывает терминал с `sudo xbps-install -Su`; `xcyshell update` печатает
«Updates are managed by your package manager.» и выходит с кодом 1. В первом запуске страница
модулей только говорит, что установлено.
