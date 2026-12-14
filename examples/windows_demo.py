"""Три небольших примера окон visGUI.

Запуск всех по очереди (закрывайте окно, чтобы открылось следующее):

    python examples/windows_demo.py

Только одно окно:

    python examples/windows_demo.py login
    python examples/windows_demo.py dashboard
    python examples/windows_demo.py settings

Сохранить HTML-превью без открытия окон:

    python examples/windows_demo.py --preview
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

import visgui as vg  # noqa: E402


# --------------------------------------------------------------- 1. Вход

def build_login() -> vg.App:
    app = vg.App(
        title="visGUI · Вход",
        width=520,
        height=640,
        theme="dark",
        accent="#8b5cf6",
        center=True,
    )
    ids = {}

    def on_name(event):
        name = event.value.strip()
        if name:
            event.app.set_text(ids["hint"], f"Привет, {name}! Осталось ввести пароль.")

    def on_login(event):
        event.app.toast("Добро пожаловать! 🎉", kind="success")
        event.app.set_text(ids["hint"], "Вход выполнен. Это демо — данные никуда не уходят.")

    def on_forgot(event):
        event.app.toast("Ссылка для сброса отправлена (почти)")

    with app.column(gap=18):
        with app.row(gap=8):
            app.badge("Пример 1", tone="accent")
            app.badge("Форма входа", tone="neutral")

        app.heading("С возвращением")
        app.text("Введите имя и пароль — интерфейс отреагирует сразу.", muted=True)

        with app.card(gap=14):
            app.input("Имя или email", on_change=on_name)
            app.input("Пароль", password=True)
            app.switch("Запомнить меня", checked=True)
            app.button("Войти", on_click=on_login)
            ids["hint"] = app.text("Поля живые: попробуйте что-нибудь ввести.", muted=True)

        app.button("Забыли пароль?", variant="ghost", on_click=on_forgot)

    return app


# ------------------------------------------------------------ 2. Панель

def build_dashboard() -> vg.App:
    app = vg.App(
        title="visGUI · Панель",
        width=1060,
        height=780,
        theme="auto",
        accent="#0ea5e9",
    )
    state = {"users": 1284}
    ids = {}

    def refresh(event):
        state["users"] += 37
        event.app.set_text(ids["users"], f"{state['users']:,}".replace(",", " "))
        event.app.toast("Метрики обновлены", kind="success")

    with app.column(gap=22):
        with app.row(gap=8):
            app.badge("Пример 2", tone="accent")
            app.badge("Панель", tone="success")

        app.heading("Обзор проекта")
        app.text("Карточки, прогресс и быстрые действия в одном окне.", muted=True)

        with app.row(gap=18):
            with app.card(title="Пользователи", grow=True):
                ids["users"] = app.text(f"{state['users']:,}".replace(",", " "))
                app.text("+12% за неделю", muted=True)
            with app.card(title="Доход", grow=True):
                app.text("₽ 842 000")
                app.text("+8,4% за месяц", muted=True)
            with app.card(title="Задачи", grow=True):
                app.text("17 из 24")
                app.progress(70.8)

        with app.card(title="Активность", gap=16):
            app.progress(72.0, label="Готовность релиза")
            app.progress(38.0, label="Покрытие тестами")
            with app.row(gap=10):
                app.button("Обновить", on_click=refresh)
                app.button(
                    "Отчёт",
                    variant="secondary",
                    on_click=lambda e: e.app.toast("Отчёт готов 📄", kind="success"),
                )

        with app.row(gap=8):
            app.badge("online", tone="success")
            app.badge("beta", tone="warning")
            app.badge("API v1", tone="neutral")

    return app


# --------------------------------------------------------- 3. Настройки

def build_settings() -> vg.App:
    app = vg.App(
        title="visGUI · Настройки",
        width=760,
        height=720,
        theme="dark",
        accent="#f59e0b",
    )

    def toggle(label):
        return lambda e: e.app.toast(f"{label}: {'вкл' if e.checked else 'выкл'}")

    def save(event):
        event.app.toast("Настройки сохранены", kind="success")

    def reset(event):
        event.app.toast("Изменения сброшены")

    def delete(event):
        event.app.toast("Это демо: аккаунт остался на месте", kind="danger")

    with app.column(gap=18):
        with app.row(gap=8):
            app.badge("Пример 3", tone="accent")
            app.badge("Настройки", tone="warning")

        app.heading("Настройки профиля")
        app.text("Переключатели и поля сразу показывают реакцию.", muted=True)

        with app.card(title="Уведомления", gap=14):
            app.switch("Email-уведомления", checked=True, on_change=toggle("Email"))
            app.switch("Push в браузере", checked=False, on_change=toggle("Push"))

        with app.card(title="Безопасность", gap=14):
            app.input("API-ключ", value="sk-demo-visgui", password=True)
            app.switch(
                "Двухфакторная аутентификация",
                checked=True,
                on_change=toggle("2FA"),
            )
            app.progress(73.0, label="Заполненность профиля")

        with app.row(gap=10):
            app.button("Сохранить", on_click=save)
            app.button("Сбросить", variant="secondary", on_click=reset)
            app.button("Удалить аккаунт", variant="danger", on_click=delete)

    return app


EXAMPLES = {
    "login": build_login,
    "dashboard": build_dashboard,
    "settings": build_settings,
}


def save_previews() -> None:
    target = ROOT / "examples" / "preview"
    target.mkdir(parents=True, exist_ok=True)
    for name, build in EXAMPLES.items():
        path = target / f"{name}.html"
        path.write_text(build().to_html(), encoding="utf-8")
        print(f"Saved {path}")


def main(argv: list[str]) -> None:
    if "--preview" in argv:
        save_previews()
        return

    names = [arg for arg in argv if arg in EXAMPLES] or list(EXAMPLES)
    for index, name in enumerate(names):
        print(f"[{index + 1}/{len(names)}] {name}: закройте окно, чтобы продолжить")
        EXAMPLES[name]().run()
    print("Все окна закрыты, Python продолжает работу.")


if __name__ == "__main__":
    main(sys.argv[1:])
