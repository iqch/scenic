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
