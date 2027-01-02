# Rust API

- parse(&str) -> Result<Document>; write(&Document) -> String.
- Document::find: абсолютный путь к объекту.
- Document::overlay, compose_layers: явное объединение слоёв.
- Prim: specifier, kind, name, metadata, properties, children.
- Property: type_name, value; Value — открытое дерево данных.
- Schemas: реестр обязательных свойств по имени типа объекта; validate проверяет наличие и объявленный тип. Неизвестные схемы разрешены.
- Blob: from_points, points, encode, decode, from_value, to_value.
- held_sample: ступенчатая выборка по числовым ключам карты.

Приложение отвечает за геометрию, интерполяцию, ресурсный resolver и содержательную валидацию. Ядро не зависит от GUI. Ошибки возвращаются через Result. Публичные структуры можно создавать вручную; перед записью приложение должно соблюдать грамматику идентификаторов и значений.

## JSON-атрибуты и имена свойств

```rust
use scenic::{Property, Value};

let property = Property {
    type_name: "json".into(),
    value: Value::String(r#"{"defaults":{}}"#.into()),
};
```

Поместите `property` в `Prim::properties` под ключом `uiAnimation`. `write` выдаст `json uiAnimation = {"defaults":{}}`. Не сериализуйте JSON повторно как строку. При чтении проверяйте `type_name` и извлекайте `Value::String`; для миграции можно принимать также тип `string`, если прикладная схема ожидает JSON. Для интерпретации payload приложение может использовать собственную JSON-библиотеку. Scenic не добавляет зависимость от serde_json.

`write` возвращает String, не Result: корректность вручную созданного JSON обеспечивает вызывающий код. `Schemas::validate` проверяет наличие и объявленный тип обязательных свойств, но не содержимое JSON. При использовании схемы, требующей `json`, старый тип `string` необходимо мигрировать до такой проверки.

Ключи `Prim::properties` задаются без синтаксических кавычек, например `extent` или `opacity.timeSamples`. Writer самостоятельно выбирает форму записи. Подробнее — [FORMAT.md](FORMAT.md).

`scenic::write_packed(&doc)` opts into packed numeric arrays. `parse` accepts both representations.
