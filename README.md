# Scenic

Универсальные документы сцен для Any Crafts. Rust, без сторонних зависимостей. SC-R5 — документационная ревизия формата, не реализация OpenUSD.

Документация: [формат](docs/FORMAT.md), [композиция](docs/COMPOSITION.md), [API](docs/API.md).

Windows: `scripts\build\check.cmd` — проверки; `scripts\build\build.cmd` — проверки, release, commit и push в iqch/scenic. Предупреждения блокируют публикацию. Подключение: `scenic = { git = "https://github.com/iqch/scenic" }`.

С SC-R3 поддерживаются нативные JSON-атрибуты (`json uiAnimation = {"defaults":{}}`), с SC-R4 обычные имена атрибутов записываются без кавычек (`float3[] extent`). Подробности и ограничения — в документации формата и API.
