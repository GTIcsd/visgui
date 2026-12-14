"""Плоский монохромный пример: чёрный, тёмно-серый и белые иконки.

Никаких градиентов, свечений и стекла: только стандартные виджеты visGUI
плюс собственный CSS, подключённый через app.html("<style>...</style>").
Иконки — белые inline-SVG, поэтому они остаются чёткими на любом масштабе.

Запуск:

    python examples/monochrome_demo.py
    python examples/monochrome_demo.py --preview   # сохранить HTML без окна
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

import visgui as vg  # noqa: E402


# ------------------------------------------------------------------- CSS

MONO_CSS = r"""
:root {
  --accent: #ffffff;
  --accent-2: #ffffff;
  --accent-soft: rgba(255, 255, 255, 0.12);
  --accent-ring: rgba(255, 255, 255, 0.18);
  --accent-glow: transparent;

  --bg: #0a0a0b;
  --bg-2: #0a0a0b;
  --surface: #141416;
  --surface-2: #1a1a1d;
  --surface-hover: #222226;
  --border: #26262b;
  --border-strong: #34343a;

  --text: #ffffff;
  --text-muted: #a1a1aa;
  --text-faint: #71717a;

  --input-bg: #0f0f11;
  --card-base: #141416;
  --card-top: #141416;
  --card-bottom: #141416;
  --card-inner: transparent;
  --shadow: none;
  --radius: 14px;
}

/* Полностью убираем градиенты, тени и размытие у всех элементов. */
body {
  background: #0a0a0b !important;
  background-image: none !important;
}
body * {
  background-image: none !important;
  box-shadow: none !important;
  text-shadow: none !important;
  backdrop-filter: none !important;
}
.vg-root, .vg-root > * { animation: none !important; }

/* Типографика */
.vg-h1, .vg-h2, .vg-h3 {
  color: #ffffff !important;
  -webkit-text-fill-color: #ffffff !important;
  background: none !important;
}
.vg-h1 { font-size: 38px !important; letter-spacing: -0.03em !important; }
.vg-h2 { font-size: 24px !important; letter-spacing: 0.02em !important; }
.vg-text { color: #e4e4e7; }
.vg-text.vg-muted { color: #a1a1aa; }
.vg-divider { height: 1px !important; background: #26262b !important; }

/* Карточки */
.vg-card {
  border-radius: 14px !important;
  border: 1px solid #26262b !important;
  background-color: #141416 !important;
  padding: 22px !important;
  transition: border-color 0.15s ease !important;
}
.vg-card:hover { border-color: #3a3a42 !important; }

/* Кнопки */
.vg-btn {
  border-radius: 9px !important;
  padding: 11px 18px !important;
  transform: none !important;
  transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease !important;
}
.vg-btn:active { transform: translateY(1px) !important; }
.vg-btn:focus-visible { box-shadow: 0 0 0 2px #0a0a0b, 0 0 0 4px #ffffff !important; }
.vg-btn-primary {
  background-color: #ffffff !important;
  border-color: #ffffff !important;
  color: #0a0a0b !important;
}
.vg-btn-primary:hover {
  background-color: #d4d4d8 !important;
  border-color: #d4d4d8 !important;
}
.vg-btn-secondary {
  background-color: #1a1a1d !important;
  border: 1px solid #303036 !important;
  color: #f4f4f5 !important;
}
.vg-btn-secondary:hover {
  background-color: #242428 !important;
  border-color: #3f3f46 !important;
}
.vg-btn-ghost { color: #a1a1aa !important; }
.vg-btn-ghost:hover { color: #ffffff !important; background-color: #1a1a1d !important; }

/* Поля ввода */
.vg-input {
  border-radius: 9px !important;
  background-color: #0f0f11 !important;
  border-color: #2a2a30 !important;
  color: #ffffff !important;
}
.vg-input:focus {
  border-color: #ffffff !important;
  box-shadow: 0 0 0 3px rgba(255, 255, 255, 0.14) !important;
  background-color: #121214 !important;
}

/* Переключатели: прямоугольные, белые в положении «вкл» */
.vg-switch-ui {
  border-radius: 7px !important;
  background-color: #1c1c20 !important;
  border-color: #303036 !important;
}
.vg-switch-ui::after { border-radius: 4px !important; background: #d4d4d8 !important; }
.vg-switch input:checked + .vg-switch-ui {
  background-color: #ffffff !important;
  border-color: #ffffff !important;
}
.vg-switch input:checked + .vg-switch-ui::after { background: #0a0a0b !important; }
.vg-switch input:focus-visible + .vg-switch-ui {
  box-shadow: 0 0 0 3px rgba(255, 255, 255, 0.2) !important;
}

/* Бейджи */
.vg-badge,
.vg-badge-accent, .vg-badge-success, .vg-badge-warning, .vg-badge-danger, .vg-badge-neutral {
  border-radius: 6px !important;
  border: 1px solid #303036 !important;
  background-color: #1a1a1d !important;
  color: #f4f4f5 !important;
  font-weight: 600 !important;
  letter-spacing: 0.02em !important;
}

/* Прогресс и уведомления */
.vg-progress {
  height: 6px !important;
  border-radius: 3px !important;
  background-color: #1f1f24 !important;
}
.vg-progress-bar { border-radius: 3px !important; background-color: #ffffff !important; }
.vg-progress-head { color: #a1a1aa !important; }
.vg-toast,
.vg-toast-success, .vg-toast-error, .vg-toast-danger {
  border-radius: 10px !important;
  border: 1px solid #3a3a42 !important;
  background-color: #141416 !important;
  color: #ffffff !important;
}

/* Собственные элементы примера */
.mono-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
  width: 34px;
  height: 34px;
  border-radius: 9px;
  border: 1px solid #2a2a30;
  background-color: #1a1a1d;
  color: #ffffff;
}
.mono-icon.mono-icon-sm { width: 30px; height: 30px; border-radius: 8px; }
.mono-icon svg { display: block; width: 18px; height: 18px; }
.mono-icon.mono-icon-sm svg { width: 16px; height: 16px; }

.mono-metric-value {
  font-size: 32px;
  font-weight: 720;
  line-height: 1.1;
  letter-spacing: -0.03em;
  color: #ffffff;
}

.mono-chart {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  height: 136px;
  padding: 4px 2px 0;
}
.mono-bar {
  flex: 1 1 0;
  min-height: 6px;
  border-radius: 3px;
  background-color: #3f3f46;
}
.mono-bar.is-peak { background-color: #ffffff; }
.mono-chart-labels {
  display: flex;
  gap: 8px;
  margin-top: 8px;
}
.mono-chart-labels span {
  flex: 1 1 0;
  text-align: center;
  font-size: 11.5px;
  color: #71717a;
}
"""


# --------------------------------------------------------------- Иконки

ICONS = {
    "layers": (
        '<path d="M12 2 2 7l10 5 10-5-10-5Z"/>'
        '<path d="m2 12 10 5 10-5"/>'
        '<path d="m2 17 10 5 10-5"/>'
    ),
    "cpu": (
        '<rect x="5" y="5" width="14" height="14" rx="2"/>'
        '<rect x="9" y="9" width="6" height="6"/>'
        '<path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3"/>'
    ),
    "database": (
        '<ellipse cx="12" cy="5" rx="8" ry="3"/>'
        '<path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5"/>'
        '<path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>'
    ),
    "drive": (
        '<rect x="3" y="4" width="18" height="7" rx="2"/>'
        '<rect x="3" y="13" width="18" height="7" rx="2"/>'
        '<path d="M7 7.5h.01M7 16.5h.01"/>'
    ),
    "activity": '<path d="M22 12h-4l-3 8-6-16-3 8H2"/>',
    "zap": '<path d="M13 2 3 14h8l-1 8 10-12h-8l1-8Z"/>',
    "shield": (
        '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z"/>'
        '<path d="m9 12 2 2 4-4"/>'
    ),
}


def icon(name: str, small: bool = False) -> str:
    classes = "mono-icon mono-icon-sm" if small else "mono-icon"
    return (
        f'<span class="{classes}">'
        '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" '
        'stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" '
        f'aria-hidden="true">{ICONS[name]}</svg></span>'
    )


def metric(text: str) -> str:
    return f'<div class="mono-metric-value">{text}</div>'


def chart_html(values: list[int]) -> str:
    days = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"]
    peak = max(values)
    bars = "".join(
        f'<div class="mono-bar{" is-peak" if value == peak else ""}" '
        f'style="height:{value}%"></div>'
        for value in values
    )
    labels = "".join(f"<span>{day}</span>" for day in days)
    return f'<div class="mono-chart">{bars}</div><div class="mono-chart-labels">{labels}</div>'


# ---------------------------------------------------------------- Окно

def build_monochrome() -> vg.App:
    app = vg.App(
        title="MONO · visGUI",
        width=1080,
        height=760,
        theme="dark",
        accent="#ffffff",
        accent2="#ffffff",
        padding=32,
        max_width=1120,
    )
    app.html(f"<style>{MONO_CSS}</style>")  # style идёт после темы и перекрывает её

    state = {
        "cpu": 34,
        "mem": 62,
        "disk": 48,
        "auto": True,
        "chart": [42, 58, 36, 74, 52, 88, 64],
    }
    ids = {}

    def on_refresh(event):
        state["cpu"] = (state["cpu"] * 7 + 11) % 55 + 20
        state["mem"] = (state["mem"] * 5 + 7) % 45 + 40
        state["disk"] = (state["disk"] * 3 + 9) % 35 + 35
        state["chart"] = [((v * 7 + 13) % 66) + 22 for v in state["chart"]]
        for key in ("cpu", "mem", "disk"):
            event.app.set_html(ids[key], metric(f"{state[key]}%"))
            event.app.set_progress(ids[f"{key}_bar"], float(state[key]))
        event.app.set_html(ids["chart"], chart_html(state["chart"]))
        event.app.toast("Показатели обновлены")

    def on_auto(event):
        state["auto"] = event.checked
        event.app.toast(f"Автообновление: {'вкл' if event.checked else 'выкл'}")

    def on_backup(event):
        event.app.toast("Бэкап запущен")

    def on_logs(event):
        event.app.toast("Логи открыты")

    def card_header(icon_name: str, title: str):
        with app.row(gap=10):
            app.html(icon(icon_name, small=True))
            app.text(title)

    with app.column(gap=20):
        # Шапка
        with app.row(gap=10):
            app.html(icon("layers"))
            app.heading("MONO", level=2)
            app.badge("flat", tone="neutral")
            app.badge("mono", tone="neutral")

        # Заголовок
        with app.column(gap=6):
            app.heading("Всё под контролем", level=1)
            app.text(
                "Плоский монохромный интерфейс: чёрный, тёмно-серый и белые иконки. "
                "Стиль переопределён обычным CSS поверх виджетов visGUI.",
                muted=True,
            )

        # Метрики
        with app.row(gap=18):
            with app.card(gap=14, grow=True):
                with app.row(gap=10):
                    app.html(icon("cpu"))
                    app.text("Процессор", muted=True)
                ids["cpu"] = app.html(metric(f"{state['cpu']}%"))
                ids["cpu_bar"] = app.progress(float(state["cpu"]))

            with app.card(gap=14, grow=True):
                with app.row(gap=10):
                    app.html(icon("database"))
                    app.text("Память", muted=True)
                ids["mem"] = app.html(metric(f"{state['mem']}%"))
                ids["mem_bar"] = app.progress(float(state["mem"]))

            with app.card(gap=14, grow=True):
                with app.row(gap=10):
                    app.html(icon("drive"))
                    app.text("Диск", muted=True)
                ids["disk"] = app.html(metric(f"{state['disk']}%"))
                ids["disk_bar"] = app.progress(float(state["disk"]))

        # График и действия
        with app.row(gap=18):
            with app.card(gap=14, grow=True):
                card_header("activity", "Загрузка за неделю")
                ids["chart"] = app.html(chart_html(state["chart"]))

            with app.card(gap=14, grow=True):
                card_header("zap", "Быстрые действия")
                app.switch("Автообновление", checked=True, on_change=on_auto)
                app.text("Метрики и график пересчитываются по кнопке «Обновить».", muted=True)
                app.divider()
                with app.row(gap=10):
                    app.button("Обновить", on_click=on_refresh)
                    app.button("Бэкап", variant="secondary", on_click=on_backup)
                    app.button("Логи", variant="secondary", on_click=on_logs)

        # Подвал
        with app.row(gap=8):
            app.html(icon("shield", small=True))
            app.text("visGUI + собственный CSS · без градиентов, теней и свечений", muted=True)

    return app


def main(argv: list[str]) -> None:
    app = build_monochrome()
    if "--preview" in argv:
        target = ROOT / "examples" / "preview" / "monochrome.html"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(app.to_html(), encoding="utf-8")
        print(f"Saved {target}")
        return
    app.run()
    print("Окно закрыто.")


if __name__ == "__main__":
    main(sys.argv[1:])
