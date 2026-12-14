"""Smoke test: open a window, update widgets, then close it from another thread.

Run: python tests/smoke_test.py
"""

import pathlib
import sys
import threading
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

import visgui as vg  # noqa: E402

app = vg.App(title="visGUI smoke test", width=720, height=520, theme="light", accent="#0ea5e9")
events = []

with app.column(gap=16):
    app.heading("Smoke test")
    status = app.text("waiting…", muted=True)
    app.button("Click", on_click=lambda e: events.append(("click", e.id)))
    app.input("Type here", on_change=lambda e: events.append(("input", e.value)))
    app.switch("Toggle", on_change=lambda e: events.append(("toggle", e.checked)))
    bar = app.progress(10.0, label="Progress")

# Queued before the window exists: must be applied after page load.
app.set_text(status, "queued update")
app.set_progress(bar, 42.0)
app.set_theme("dark")
app.toast("Привет из smoke test")

html = app.to_html()
assert "<!DOCTYPE html>" in html
assert "smoke test" in html
assert 'class="vg-card"' not in html  # no cards were used
print(f"html ok, {len(html)} bytes")


def closer():
    time.sleep(2.5)
    app.close()


threading.Thread(target=closer, daemon=True).start()

app.run()
print("window closed, Python still alive")
assert not app.is_open
print("events:", events)
print("SMOKE OK")
