"""visGUI demo — run with:  python examples/demo.py"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

import visgui as vg  # noqa: E402

app = vg.App(title="visGUI · Демо", width=1060, height=820, theme="dark", accent="#8b5cf6")

state = {"count": 0, "progress": 0.0}
ids = {}


# ---------------------------------------------------------------- callbacks

def on_click(event):
    state["count"] += 1
    event.app.set_text(ids["counter"], f"Нажатий: {state['count']}")
    state["progress"] = min(100.0, state["progress"] + 20.0)
    event.app.set_progress(ids["progress"], state["progress"])
    event.app.toast(f"Кнопка нажата: {state['count']}", kind="success")


def on_reset(event):
    state["count"] = 0
    state["progress"] = 0.0
    event.app.set_text(ids["counter"], "Нажатий: 0")
    event.app.set_progress(ids["progress"], 0.0)
    event.app.toast("Счётчик сброшен")


def on_name(event):
    name = event.value.strip()
    if name:
        event.app.set_text(ids["greeting"], f"Привет, {name}! 👋")
    else:
        event.app.set_text(ids["greeting"], "Введите имя — и оно появится здесь.")


def on_theme(event):
    theme = "light" if event.checked else "dark"
    event.app.set_theme(theme)
    event.app.toast("Светлая тема включена ☀️" if event.checked else "Тёмная тема включена 🌙")


def on_hello(event):
    event.app.toast("Привет от visGUI! 🦀", kind="success")


# ------------------------------------------------------------------ layout

with app.column(gap=22):
    with app.row(gap=10):
        app.badge("Rust + WebView2", tone="accent")
        app.badge("Python API", tone="success")
        app.badge("v0.1.0", tone="neutral")

    app.heading("Красивые интерфейсы без боли", level=1)
    app.text(
        "visGUI — маленькая библиотека на Rust: вы описываете интерфейс "
        "обычными Python-контекстами, а Rust рисует его в нативном окне "
        "с современным дизайном, анимациями и поддержкой тем.",
        muted=True,
    )

    with app.row(gap=18):
        with app.card(title="Счётчик", grow=True):
            ids["counter"] = app.text("Нажатий: 0", muted=True)
            ids["progress"] = app.progress(0.0, label="Прогресс")
            with app.row(gap=10):
                app.button("Нажми меня", on_click=on_click)
                app.button("Сбросить", variant="secondary", on_click=on_reset)

        with app.card(title="Профиль", grow=True):
            ids["name"] = app.input("Ваше имя", on_change=on_name)
            ids["greeting"] = app.text("Введите имя — и оно появится здесь.", muted=True)
            app.switch("Светлая тема", checked=False, on_change=on_theme)

    with app.card(title="Кнопки и ссылки"):
        with app.row(gap=10):
            app.button("Основная", on_click=on_hello)
            app.button("Вторичная", variant="secondary", on_click=on_hello)
            app.button("Призрачная", variant="ghost", on_click=on_hello)
            app.button("Опасная", variant="danger", on_click=on_hello)
        app.divider()
        with app.row(gap=14):
            app.badge("success", tone="success")
            app.badge("warning", tone="warning")
            app.badge("danger", tone="danger")
            app.badge("neutral", tone="neutral")
            app.link("Документация wry", "https://github.com/tauri-apps/wry")

    with app.row(gap=8):
        app.text("visGUI 0.1.0 · MIT · сделано на Rust 🦀", muted=True)

app.run()
print("Окно закрыто, Python продолжает работу.")
