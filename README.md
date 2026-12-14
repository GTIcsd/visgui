# visGUI

Красивые десктопные интерфейсы для Python — ядро на Rust, разметка на Python.

visGUI превращает небольшое декларативное дерево виджетов в аккуратный
HTML/CSS-документ и показывает его в нативном окне через системный WebView
(WebView2 на Windows, WKWebView на macOS, WebKitGTK на Linux). Вы пишете
обычный Python — получаете современный интерфейс с градиентами, мягкими
тенями, анимациями, тёмной и светлой темами.

| Тёмная тема | Светлая тема |
|---|---|
| ![Тёмная тема](docs/preview-dark.jpeg) | ![Светлая тема](docs/preview-light.jpeg) |

```python
import visgui as vg

app = vg.App(title="Привет", width=900, height=600, accent="#8b5cf6")

with app.column(gap=16):
    app.heading("Привет, мир ✨")
    app.text("Первое окно на visGUI.", muted=True)
    app.button("Нажми меня", on_click=lambda e: e.app.toast("Работает!"))

app.run()
```

## Установка

Готовые колёса для Windows, macOS и Linux — в разделе
[Releases](../../releases):

```powershell
pip install visgui
# или из скачанного файла:
pip install .\visgui-0.1.0-cp38-abi3-win_amd64.whl
```

Для сборки из исходников нужны Rust 1.75+ и [maturin](https://maturin.rs):

```powershell
pip install maturin
maturin develop --release        # установить в текущее окружение
# или
maturin build --release          # готовый wheel в dist/
# Windows + GNU-тулчейн: колесо соберётся вместе с WebView2Loader.dll
maturin build --release --auditwheel=repair
```

> В Windows-сборке с GNU-тулчейном рядом с модулем нужны runtime-DLL MinGW
> (`libgcc_s_seh-1.dll`, `libstdc++-6.dll`, `libwinpthread-1.dll`) и
> `WebView2Loader.dll`. Готовые колёса из CI собираются MSVC и этих файлов
> не требуют. `build.ps1` копирует их автоматически для локальной сборки.

## Возможности

- Декларативный Python API с контекстными менеджерами (`with app.card(): ...`).
- Готовая дизайн-система: тёмная/светлая/авто темы, настраиваемый акцент.
- Живые обновления из колбэков: текст, значения полей, переключатели,
  прогресс, HTML, тема, всплывающие уведомления.
- Колбэки выполняются на главном потоке с корректным GIL — можно безопасно
  работать с Python-состоянием.
- Один самодостаточный HTML-документ: `app.to_html()` / `app.save_html()`.
- Запасной режим: `app.open_in_browser()` открывает интерфейс в браузере,
  если нативное окно недоступно.

## Требования

| Компонент | Версия |
|---|---|
| Python | 3.8+ (abi3) |
| Rust | 1.75+ |
| Windows | 10/11 + WebView2 Runtime (есть в Edge по умолчанию) |
| macOS | 11+ |
| Linux | WebKitGTK 4.1 |

## Сборка

Быстрый способ для локальной разработки на Windows:

```powershell
# из корня проекта
.\build.ps1
```

Скрипт собирает `cdylib` и кладёт рядом `visgui.pyd` (на Linux/macOS —
`visgui.so`) вместе с runtime-DLL. После этого:

```powershell
python examples\demo.py
```

Или вручную:

```bash
cargo build --release
copy target\release\visgui.dll visgui.pyd   # Windows
```

> В этом окружении используется GNU-тулчейн Rust, поэтому рядом с `.pyd`
> нужны runtime-DLL MinGW (`libgcc_s_seh-1.dll`, `libwinpthread-1.dll`) и
> `WebView2Loader.dll`. `build.ps1` копирует их автоматически, если находит
> локальный MinGW в `%LOCALAPPDATA%\visgui-toolchain\mingw64\bin`.
>
> Если в пути к профилю пользователя есть не-ASCII символы (например,
> `C:\Users\Пользователь`), binutils не сможет открыть файлы тулчейна.
> `build.ps1` в этом случае автоматически готовит ASCII-копию тулчейна в
> `C:\Users\Public\vg`.

Проверка без окна (рендерит HTML-превью):

```powershell
python examples\showcase_demo.py   # создаст preview.html и preview_light.html
python tests\smoke_test.py         # откроет окно и закроет его через 2.5 с
python tests\interaction_test.py   # клик, ввод и переключатель через IPC
```

## Примеры

- `examples/demo.py` — основное интерактивное демо.
- `examples/windows_demo.py` — три готовых окна: вход, панель, настройки.
  Запуск всех по очереди или одного: `python examples\windows_demo.py dashboard`.
  `--preview` сохраняет HTML без открытия окон.
- `examples/monochrome_demo.py` — плоское монохромное окно: чёрный,
  тёмно-серый и белые SVG-иконки, без градиентов. Показывает, как
  переопределить тему своим CSS.
- `examples/showcase_demo.py` — статические превью тёмной и светлой темы.

## API

### Окно

```python
app = vg.App(
    title="Моё приложение",  # заголовок окна
    width=1000, height=720,  # размер в логических пикселях
    theme="dark",            # "dark" | "light" | "auto"
    accent="#8b5cf6",        # основной цвет (градиент строится сам)
    accent2=None,            # второй цвет градиента (опционально)
    resizable=True,
    padding=32,              # отступы контента
    max_width=1080,          # максимальная ширина колонки
    center=False,            # центрировать контент по вертикали
    debug=False,             # DevTools по F12
)
```

### Контейнеры

```python
with app.column(gap=12, padding=0, grow=False, align=None): ...
with app.row(gap=12, padding=0, grow=False, align="center", wrap=True): ...
with app.card("Заголовок карточки", gap=12, padding=24, grow=False): ...
```

`grow=True` — контейнер растягивается в ряду. `align` принимает
`start | center | end | stretch`.

### Виджеты

| Метод | Возвращает | Описание |
|---|---|---|
| `heading(text, level=1)` | id | Заголовок h1–h3 |
| `text(text, muted=False)` | id | Абзац |
| `button(label, on_click=None, variant="primary")` | id | Кнопка: primary, secondary, ghost, danger |
| `input(placeholder, value, on_change=None, password=False)` | id | Поле ввода |
| `switch(label, checked=False, on_change=None)` | id | Переключатель |
| `progress(value, label=None)` | id | Полоса прогресса 0–100 |
| `badge(text, tone="accent")` | id | Бейдж: accent, success, warning, danger, neutral |
| `image(src, alt="", height=None)` | — | Картинка с радиусом и рамкой |
| `link(text, href)` | — | Ссылка (открывается в браузере) |
| `divider()` | — | Разделитель |
| `spacer(size=16)` | — | Пустой отступ |
| `html(raw)` | id | Произвольный HTML (доверенный) |

### События

```python
def on_click(event):
    print(event.kind, event.id)      # "click", 3
    event.app.toast("Нажато!")

def on_input(event):
    print(event.value)               # текущий текст

def on_toggle(event):
    print(event.checked)             # True / False
```

`event.app` — тот же объект `App`, поэтому из колбэка можно менять интерфейс:

```python
counter = app.text("Нажатий: 0")

def on_click(event):
    state["n"] += 1
    event.app.set_text(counter, f"Нажатий: {state['n']}")
```

### Живые обновления

```python
app.set_text(id, "новый текст")
app.set_value(id, "новое значение")
app.set_checked(id, True)
app.set_progress(id, 62.5)
app.set_html(id, "<b>любой HTML</b>")
app.set_theme("light")
app.toast("Готово", kind="success")
app.execute_js("console.log('свой JavaScript')")  # продвинутый побег
```

### Свой CSS

Документ — обычный HTML/CSS, поэтому встроенную тему можно переопределить.
Стиль, добавленный через `app.html`, идёт после темы и выигрывает по каскаду:

```python
app.html("""
<style>
  :root { --accent: #ffffff; --bg: #0a0a0b; }
  body * { background-image: none !important; box-shadow: none !important; }
  .vg-card { background-color: #141416 !important; border-color: #26262b !important; }
</style>
""")
```

Полный пример: `examples/monochrome_demo.py`.

### Жизненный цикл

```python
app.run()                 # показать окно (блокирует до закрытия)
app.close()               # закрыть окно из любого потока
app.is_open               # True, пока окно открыто
app.to_html()             # весь документ строкой
app.save_html("out.html") # сохранить документ
app.open_in_browser()     # открыть в браузере, вернуть путь к файлу
```

## Как это устроено

```
Python (visgui.pyi / App)
        │  строит дерево Node
        ▼
src/dom.rs      — модель: контейнеры, виджеты, конфиг
src/render.rs   — HTML-рендерер + встроенный JS-мост
src/theme.rs    — дизайн-токены, CSS, вывод цвета градиента
src/window.rs   — tao (окно, event loop) + wry (WebView2), IPC
src/lib.rs      — PyO3-обёртка: классы App, Group, Event
```

1. Python вызывает методы `App` — Rust собирает дерево виджетов.
2. `App.run()` рендерит самодостаточный HTML и отпускает GIL.
3. `wry` создаёт окно и WebView, `tao` крутит event loop.
4. Клики и ввод уходят из JS через `window.ipc.postMessage` в Rust.
5. Rust вызывает Python-колбэк (снова захватив GIL) и выполняет
   накопленные JS-команды (`set_text`, `toast`, …) в event loop.

## Ограничения

- Один экран на `App`; перерисовка — точечная, через `set_*`-методы.
- `html()` вставляет разметку как есть — не передавайте туда
  недоверенные данные.
- На Linux нужен установленный WebKitGTK; при ошибке используйте
  `open_in_browser()`.

## Статус

- Windows 10/11 + WebView2: проверено вживую (Python 3.13, сборка GNU и
  установка готового wheel в чистое окружение) — окно, события, обновления.
- macOS и Linux: код кроссплатформенный, CI собирает колёса, но вживую
  на этих ОС библиотека пока не тестировалась.
- API `0.1.0` может меняться до стабилизации.

## Публикация в GitHub

Репозиторий уже инициализирован локально (ветка `main`, тег `v0.1.0`).
Чтобы выложить его под своим аккаунтом:

```powershell
# 1. Авторизуйте GitHub CLI (или используйте git с обычным логином/токеном)
gh auth login

# 2. Создайте публичный репозиторий и отправьте код с тегом
gh repo create visgui --public --source=. --remote=origin --push
git push origin v0.1.0
```

После отправки тега workflow `.github/workflows/build.yml` соберёт колёса
под Windows, macOS и Linux и опубликует GitHub Release.

Без `gh`: создайте пустой репозиторий `visgui` на github.com, затем

```powershell
git remote add origin https://github.com/<ваш-логин>/visgui.git
git push -u origin main
git push origin v0.1.0
```

## Лицензия

MIT.
