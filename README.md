# Scenic

Универсальные документы сцен для Any Crafts. Rust, без сторонних зависимостей. SC-R1 — начальная реализация формата, не реализация OpenUSD.

Документация: [формат](docs/FORMAT.md), [композиция](docs/COMPOSITION.md), [API](docs/API.md).

Windows: `scripts\build\check.cmd` — проверки; `scripts\build\build.cmd` — проверки, release, commit и push в iqch/scenic. Предупреждения блокируют публикацию. Подключение: `scenic = { git = "https://github.com/iqch/scenic" }`.
