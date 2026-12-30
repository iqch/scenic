# Формат Scenic 1.0 (SC-R1)

Это самостоятельный текстовый формат, вдохновлённый USDA, но не совместимый с OpenUSD. Кодировка UTF-8, первая строка `#scenic 1.0`. Комментарии начинаются с `#`. Иерархия состоит из `def Type "id"`, `over "id"`, `class Type "id"`, необязательных метаданных в круглых скобках и тела в фигурных скобках. Идентификаторы уникальны среди соседей, не содержат `/`. Отображаемое имя — отдельное свойство `string displayName`. Абсолютные пути начинаются с `/`.

Свойство: `тип имя = значение`. Типы открытые, включая `point2f[]`, `color3f`, `token`, `rel`, `int2`, `float`. Ядро хранит имя типа и дерево значения, не проверяя автоматически числовые диапазоны. Строки в двойных кавычках, экранирование `\\`, `\"`, `\n`, `\r`, `\t`. Массивы `[a, b]`, кортежи `(a, b)`, карты `{key = value}`, вызовы `name(key = value)`, пути `</Document/Scene>`, ресурсы `@file.scenic@`, внешние ссылки `@file.scenic@</Document/Scene>`. В картах допустимы `=` и `:`. Неизвестные типы и свойства сохраняются семантически; комментарии, пробелы и порядок свойств не сохраняются. Тройные кавычки USDA пока не поддерживаются.

```text
#scenic 1.0
(doc = "Пример")
def Document "Document" {
    def Scene "Scene1" {
        string displayName = "Scene 1"
        int2 timing = (1, 250)
        float fps = 24.0
        int2 size = (1920, 1080)
        color3f backgroundColor = (0, 1, 0)
        def Layer "Curves" {
            token kind = "geo"
            def NURBS "Curve1" {
                bool open = false
                point2f[] points = [(0, 0), (1, 1)]
            }
        }
        def Layer "SdfGeometry" {
            token kind = "SDF"
            rel sources = [</Document/Scene1/Curves/Curve1>]
            token[] modes = ["add"]
            float[] weights = [1.0]
        }
    }
}
```

Тайминг опционален. Слои упорядочены по положению в children. Ссылки не зависят от displayName, но смена идентификатора требует обновления ссылок приложением.

## Бинарные блоки
`point2f[] points = blob(encoding = "base64", layout = "f32le", count = 1, data = "AAAAAAAAAAA=")`. Count — число элементов, для point2f каждый элемент занимает 8 байт. Blob::decode декодирует base64, Blob::points проверяет размер и разворачивает little-endian f32. Blob::from_value и Blob::to_value преобразуют дерево Value в бинарный блок и обратно. Внешние ресурсы и сжатие пока только предусмотрены форматом, автоматической загрузки нет.

## Анимация
`float opacity.timeSamples = {1: 0.0, 24: 1.0}`. held_sample выбирает последнюю выборку не позднее заданного времени. До первой выборки возвращается None. Интерполяция остаётся приложению.

Names: ASCII identifiers, unique among siblings. Invalid names are rejected. Stable internal prim paths are retained by the editor.
