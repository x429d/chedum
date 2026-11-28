# Chedum

> Быстрый, приватный и удобный шахматный аналитический центр на вашем компьютере.

[![CI](https://github.com/x429d/chedum/actions/workflows/ci.yml/badge.svg)](https://github.com/x429d/chedum/actions/workflows/ci.yml)
[![Release](https://github.com/x429d/chedum/actions/workflows/release.yml/badge.svg)](https://github.com/x429d/chedum/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) • [Русский](README.ru.md)

**Chedum** — это нативное десктопное приложение для глубокого анализа партий. Никаких платных подписок, облачных сервисов или сбора телеметрии: библиотека партий и шахматный движок работают исключительно локально.

Стек: **Rust**, [**Rune**](https://github.com/anomalyco/rune) (`wgpu` + `winit`), **SQLite** и **Stockfish 19**.

---

## Скриншоты

![Студия анализа](docs/screenshots/analysis.png)

<details>
<summary><b>Ещё скриншоты (Библиотека и Хаб игрока)</b></summary>

### Библиотека партий
![Библиотека](docs/screenshots/library.png)

### Хаб игрока и статистика
![Хаб игрока](docs/screenshots/hub.png)

</details>

---

## Главные возможности

- **Полная приватность и офлайн** — все партии хранятся в локальной базе SQLite. Приложению не нужен аккаунт или интернет после начальной установки.
- **Синхронизация профилей и PGN** — подключайте профили Chess.com и Lichess или импортируйте PGN-файлы. Удобный поиск и фильтры по дебютам, соперникам, контролю времени и заметкам.
- **Глубокий анализ со Stockfish** — локальный разбор: график вероятности победы, оценка каждого хода, метрики точности (CAPS / ACPL) и классификация ходов от блестящих до грубых зевков.
- **Интерактивный тренер и работа над ошибками** — понятные объяснения ключевых моментов партии и тренажёр для переигрывания ошибок с проверкой движком на лету.
- **Хаб игрока и дебютный репертуар** — динамика рейтинга, репертуарная матрица на 3 800+ ECO-линий и статистика по стадиям партии (дебют, миттельшпиль, эндшпиль).
- **Нативная GPU-доска и тёмная тема** — интерфейс на базе Rune, векторные SVG-фигуры и темы доски (`Walnut`, `Midnight`, `Slate`), стрелки ходов, выделение полей и полное управление с клавиатуры.

---

## Автоматические релизы и установка

Сборка и публикация архивов происходят автоматически через **GitHub Actions** при пуше тега версии (`v*`).

Готовые сборки доступны на странице [**Releases**](https://github.com/x429d/chedum/releases):

| ОС | Архитектура | Формат |
| --- | --- | --- |
| **macOS** | Apple Silicon (`aarch64-apple-darwin`) | `.tar.gz` |
| **Windows** | x64 (`x86_64-pc-windows-msvc`) | `.tar.gz` |
| **Linux** | x64 (`x86_64-unknown-linux-gnu`) | `.tar.gz` |

В каждый архив автоматически вшиваются бинарник Stockfish 19, база дебютов ECO и ресурсы для выбранной платформы.

### Неподписанные сборки

Релизные бинарники пока не подписаны и не нотаризованы, поэтому при первом запуске ОС может показать предупреждение. Скачивайте сборки только со страницы [**Releases**](https://github.com/x429d/chedum/releases).

- **macOS** — если Gatekeeper блокирует запуск, снимите флаг карантина: `xattr -dr com.apple.quarantine ./chedum`
- **Windows** — при предупреждении SmartScreen нажмите **More info → Run anyway**.
- **Linux** — выдайте права на запуск (`chmod +x chedum`); требуются драйверы Vulkan и Wayland/X11.

---

## Стек технологий

- **Нативный UI**: [**Rune**](https://github.com/anomalyco/rune) (`wgpu`, `winit`, `rune-kit`)
- **Бэкенд и аналитика**: Rust, Tokio, `shakmaty`, `pgn-reader`
- **Движок**: [Stockfish 19](https://stockfishchess.org/) (локальный бинарник)
- **База данных**: SQLite (`rusqlite` в режиме WAL)
- **CI / CD**: GitHub Actions (clippy, unit-тесты, headless Rune E2E UI-тесты, сборка релизов)

---

## Быстрый старт (Разработка)

### Что понадобится
- **Rust** (stable toolchain, см. `rust-toolchain.toml`)
- **Node.js** 22+ (только для скрипта `scripts/fetch-stockfish.mjs`, который скачивает Stockfish 19)
- Системные пакеты сборки (см. [CONTRIBUTING.md](CONTRIBUTING.md))

### Запуск проекта

```bash
# Скачивание бинарника Stockfish 19 под вашу платформу
node scripts/fetch-stockfish.mjs

# Запуск нативного приложения на Rune
cargo run --bin chedum
```

Сборка release-бинарника для текущей ОС:

```bash
cargo build --release --bin chedum --bin chedum-cli
```

---

## Где хранятся данные

Все данные остаются на вашем компьютере. База партий и результаты анализа сохраняются в единый файл SQLite:

- **macOS**: `~/Library/Application Support/com.chedum.studio/chedum.db`
- **Linux**: `~/.local/share/com.chedum.studio/chedum.db`
- **Windows**: `%APPDATA%\com.chedum.studio\chedum.db`

Точные пути к базе данных и логам всегда можно посмотреть в приложении: **Настройки → Система и диагностика**.

---

## Документы проекта

- [Руководство для контрибьюторов](CONTRIBUTING.md)
- [Кодекс поведения](CODE_OF_CONDUCT.md)
- [Политика безопасности](SECURITY.md)
- [История изменений](CHANGELOG.md)
- [Сторонние компоненты и лицензии](docs/THIRD-PARTY.md)

---

## Лицензия и благодарности

- Исходный код Chedum распространяется под [лицензией MIT](LICENSE).
- Движок Stockfish распространяется под [лицензией GPLv3](resources/STOCKFISH-COPYING.txt).
- Наборы фигур, шрифты и база дебютов взяты из открытых источников и указаны в [`docs/THIRD-PARTY.md`](docs/THIRD-PARTY.md).
