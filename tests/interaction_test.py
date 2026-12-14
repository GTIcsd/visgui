"""Interaction test: simulate clicks and typing inside the native window.

The test drives the page through ``execute_js``, so it exercises the whole
chain: HTML -> DOM event -> IPC -> Rust -> Python callback.

Run: python tests/interaction_test.py
"""

import pathlib
import sys
import threading
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

import visgui as vg  # noqa: E402

app = vg.App(title="visGUI interaction test", width=760, height=560, theme="dark")
events = []

with app.column(gap=16):
    app.heading("Interaction test")
    app.button("Press", on_click=lambda e: events.append(("click", e.id)))
    app.input("Name", on_change=lambda e: events.append(("input", e.value)))
    app.switch("Toggle", on_change=lambda e: events.append(("toggle", e.checked)))
    status = app.text("idle", muted=True)


def driver():
    time.sleep(1.8)  # let the web view finish loading
    app.execute_js("document.querySelector('.vg-btn').click()")
    app.execute_js(
        "var i=document.querySelector('.vg-input');"
        "i.value='Аня';"
        "i.dispatchEvent(new Event('input',{bubbles:true}));"
    )
    app.execute_js("document.querySelector('.vg-switch input').click()")
    time.sleep(1.2)
    app.set_text(status, "done")
    time.sleep(0.4)
    app.close()


threading.Thread(target=driver, daemon=True).start()
app.run()

print("events:", events)
kinds = [kind for kind, _ in events]
assert "click" in kinds, "click callback was not delivered"
assert ("input", "Аня") in events, f"input callback was not delivered: {events}"
assert ("toggle", True) in events, f"toggle callback was not delivered: {events}"
assert not app.is_open
print("INTERACTION OK")
