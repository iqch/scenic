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

## SC-R7. Анимация числовых атрибутов

Правила чтения, записи и вычисления определены в `scenic::animation`.
После разбора и композиции документа вызовите `doc.attribute_animation(owner, "b")?`.
Владельцем служит `&Prim`, имя передаётся без суффикса. Метод разрешает ссылки
в итоговом документе и возвращает независимый снимок `Attribute`.
Для воспроизведения вызывайте `attribute.sample(time)?` с временем в кадрах
типа `f64`. Снимок нужно пересоздать после редактирования. Однократное чтение
выполняет `doc.sample_attribute(owner, "b", time)?`.
Обычный `parse` читает синтаксис без проверки существования внешних целей
до композиции. Ошибки разрешения возвращает API атрибутов.

```text
def Prim "DATA"
{
    float a = 4
    float a.timesamples = { 1: 10, 3: 20 }
    float2 b = (0, 1)
    float2 b.timesamples = </b_animation>
}
def AnimationCurve2f "b_animation"
{
    double[] time = [1, 2.5, 4]
    json float1_common = {"split":false,"interpolation":"Linear","incoming":[-1,0],"outgoing":[1,0]}
    json[] float1 = [{"value":10},null,{"value":40}]
    json[] float2 = [{"value":8,"interpolation":"Hold"},{"value":5},null]
    token[] infinities = ["Hold","Hold"]
}
```

- Базовое значение хранится только у владельца. Компоненты результата идут
  в порядке числовых листьев кортежа или массива. Без отсчётов возвращается база.
- Встроенная таблица использует числовую сортировку времени, линейную
  интерполяцию и удержание концов. Время может быть дробным и отрицательным.
- У ссылки тип совпадает с атрибутом. Размерность AnimationCurveNf равна
  количеству компонент. Массив времени строго возрастает. Для каждой
  записанной компоненты длина массива ключей равна длине time. null пропускает
  ключ этой компоненты. Отсутствующий floatN сохраняет базовое значение.
- Свойства ключа имеют приоритет над floatN_common. Значение value обязательно
  для каждого ключа. По умолчанию используются Linear, split=false и смещения
  ручек (-1,0), (1,0). Интерполяцию сегмента задаёт левый ключ. Bezier
  использует исходящую ручку слева и входящую справа. split влияет на редактор.
- infinities задаёт поведение до и после кривой. Hold удерживает значение,
  Slope продолжает краевой наклон. floatN_infinities переопределяет пару.
  bool floatN_discrete = true задаёт ступенчатую кривую с удержанием краёв.
- Для записи создайте примитив через `animation::curve_prim(name, &tracks)?`,
  добавьте его в документ и вызовите `animation::bind_curve(owner, attr, absolute_path)?`.
  Ключи каждой дорожки упорядочены по времени. Полностью пустая кривая недопустима.
  При удалении последней дорожки запишите вычисленное значение в атрибут,
  удалите свойство с суффиксом .timesamples и проверьте другие ссылки перед
  удалением целевого примитива.

`curve_prim_with_base` preserves constant components. `write_packed(&doc)` opts into packed numeric arrays; `parse` accepts both representations.
