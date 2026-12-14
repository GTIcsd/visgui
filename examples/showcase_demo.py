"""Generate static HTML previews without opening a window.

Useful for checking the design in any browser: python examples/showcase_demo.py
Creates preview.html (dark) and preview_light.html (light).
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

import visgui as vg  # noqa: E402


def build(theme: str, accent: str, target: pathlib.Path) -> None:
    app = vg.App(title="visGUI · Static preview", width=1060, height=820, theme=theme, accent=accent)

    with app.column(gap=22):
        with app.row(gap=10):
            app.badge("Rust + WebView2", tone="accent")
            app.badge("Python API", tone="success")
            app.badge("v0.1.0", tone="neutral")
        app.heading("Красивые интерфейсы без боли", level=1)
        app.text("Так выглядит интерфейс, отрендеренный в обычный HTML.", muted=True)
        with app.row(gap=18):
            with app.card(title="Счётчик", grow=True):
                app.text("Нажатий: 0", muted=True)
                app.progress(40.0, label="Прогресс")
                with app.row(gap=10):
                    app.button("Нажми меня")
                    app.button("Сбросить", variant="secondary")
            with app.card(title="Профиль", grow=True):
                app.input("Ваше имя")
                app.switch("Светлая тема", checked=(theme == "light"))
                with app.row(gap=8):
                    app.badge("success", tone="success")
                    app.badge("warning", tone="warning")
                    app.badge("danger", tone="danger")
        with app.card(title="Кнопки"):
            with app.row(gap=10):
                app.button("Основная")
                app.button("Вторичная", variant="secondary")
                app.button("Призрачная", variant="ghost")
                app.button("Опасная", variant="danger")
            app.link("Документация wry", "https://github.com/tauri-apps/wry")

    app.save_html(str(target))
    print(f"Saved {target}")


build("dark", "#8b5cf6", ROOT / "preview.html")
build("light", "#0ea5e9", ROOT / "preview_light.html")
