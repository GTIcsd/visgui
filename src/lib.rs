//! visGUI — beautiful desktop interfaces for Python, powered by Rust.
//!
//! Python builds a small declarative tree; Rust renders it to a polished HTML
//! document and hosts it in a native window using the operating system web view.

mod dom;
mod render;
mod theme;
mod window;

use std::collections::HashMap;
use std::sync::Arc;

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyModule;

use dom::*;
use window::Runtime;

/// One of the widgets that carries a Python callback.
fn dispatch(py: Python<'_>, app: &Bound<'_, App>, payload: &str) -> PyResult<()> {
    let Ok(message) = serde_json::from_str::<serde_json::Value>(payload) else {
        return Ok(());
    };
    let kind = message["type"].as_str().unwrap_or_default().to_string();
    let id = message["id"].as_u64().unwrap_or(0);

    let callback = {
        let this = app.borrow();
        this.callbacks.get(&id).map(|callback| callback.clone_ref(py))
    };
    let Some(callback) = callback else {
        return Ok(());
    };

    let event = Py::new(
        py,
        Event {
            kind,
            id,
            value: message["value"].as_str().map(str::to_string),
            checked: message["checked"].as_bool(),
            app_ref: app.clone().unbind(),
        },
    )?;

    callback.bind(py).call1((event,))?;
    Ok(())
}

/// A tiny handle that closes the current container when a `with` block ends.
#[pyclass(module = "visgui", name = "Group")]
pub struct Group {
    app: Py<App>,
}

#[pymethods]
impl Group {
    fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (_exc_type=None, _exc=None, _traceback=None))]
    fn __exit__(
        &self,
        py: Python<'_>,
        _exc_type: Option<&Bound<'_, PyAny>>,
        _exc: Option<&Bound<'_, PyAny>>,
        _traceback: Option<&Bound<'_, PyAny>>,
    ) -> bool {
        self.app.borrow_mut(py).end_container();
        false
    }
}

/// Event passed to every callback. `event.app` lets you update the UI live.
#[pyclass(module = "visgui", name = "Event")]
pub struct Event {
    /// `click`, `input` or `toggle`.
    #[pyo3(get)]
    kind: String,
    /// Numeric id of the widget that produced the event.
    #[pyo3(get)]
    id: u64,
    /// Current text for `input` events.
    #[pyo3(get)]
    value: Option<String>,
    /// Current state for `toggle` events.
    #[pyo3(get)]
    checked: Option<bool>,
    app_ref: Py<App>,
}

#[pymethods]
impl Event {
    /// The `App` that owns this event, for updating widgets or showing a toast.
    #[getter]
    fn app(&self, py: Python<'_>) -> Py<App> {
        self.app_ref.clone_ref(py)
    }

    fn __repr__(&self) -> String {
        format!(
            "Event(kind='{}', id={}, value={:?}, checked={:?})",
            self.kind, self.id, self.value, self.checked
        )
    }
}

/// The main entry point: build a window, declare widgets, call `run()`.
#[pyclass(module = "visgui", name = "App")]
pub struct App {
    config: Config,
    stack: Vec<Container>,
    callbacks: HashMap<u64, Py<PyAny>>,
    next_id: u64,
    runtime: Arc<Runtime>,
    started: bool,
}

impl App {
    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn push(&mut self, node: Node) {
        self.stack
            .last_mut()
            .expect("root container always exists")
            .children
            .push(node);
    }

    fn begin(
        &mut self,
        kind: ContainerKind,
        gap: Option<f64>,
        padding: Option<f64>,
        grow: bool,
        align: Option<String>,
        wrap: bool,
        title: Option<String>,
    ) {
        let mut container = Container::new(kind);
        container.gap = gap;
        container.padding = padding;
        container.grow = grow;
        container.align = align.as_deref().and_then(Align::parse);
        container.wrap = wrap;
        container.title = title;
        self.stack.push(container);
    }

    fn end_container(&mut self) {
        if self.stack.len() > 1 {
            let container = self.stack.pop().expect("checked above");
            self.push(Node::Container(container));
        }
    }

    /// Close containers the user forgot to close, innermost first.
    fn collapse(&mut self) {
        while self.stack.len() > 1 {
            self.end_container();
        }
    }

    fn eval(&self, script: String) {
        self.runtime.push(script);
    }
}

#[pymethods]
impl App {
    #[new]
    #[pyo3(signature = (
        title=None,
        width=1000.0,
        height=720.0,
        *,
        theme=None,
        accent=None,
        accent2=None,
        resizable=true,
        padding=32.0,
        max_width=1080.0,
        center=false,
        debug=false
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        title: Option<String>,
        width: f64,
        height: f64,
        theme: Option<String>,
        accent: Option<String>,
        accent2: Option<String>,
        resizable: bool,
        padding: f64,
        max_width: f64,
        center: bool,
        debug: bool,
    ) -> PyResult<Self> {
        let accent = accent
            .as_deref()
            .and_then(theme::sanitize_hex)
            .unwrap_or_else(|| "#7c5cff".to_string());
        let accent2 = accent2
            .as_deref()
            .and_then(theme::sanitize_hex)
            .unwrap_or_else(|| theme::derive_accent2(&accent));

        let theme_name = match theme.as_deref() {
            None | Some("dark") => "dark",
            Some("light") => "light",
            Some("auto") => "auto",
            Some(other) => {
                return Err(PyValueError::new_err(format!(
                    "unknown theme '{other}'; expected 'dark', 'light' or 'auto'"
                )))
            }
        };

        if width < 200.0 || height < 200.0 {
            return Err(PyValueError::new_err("window must be at least 200x200"));
        }

        let mut root = Container::new(ContainerKind::Column);
        root.gap = Some(16.0);

        Ok(App {
            config: Config {
                title: title.unwrap_or_else(|| "visGUI".to_string()),
                width,
                height,
                theme: theme_name.to_string(),
                accent,
                accent2,
                resizable,
                padding,
                max_width,
                center,
                debug,
            },
            stack: vec![root],
            callbacks: HashMap::new(),
            next_id: 1,
            runtime: Arc::new(Runtime::new()),
            started: false,
        })
    }

    // ----- containers -----------------------------------------------------

    #[pyo3(signature = (gap=None, padding=None, *, grow=false, align=None))]
    fn column<'py>(
        slf: &Bound<'py, Self>,
        gap: Option<f64>,
        padding: Option<f64>,
        grow: bool,
        align: Option<String>,
    ) -> PyResult<Group> {
        slf.borrow_mut()
            .begin(ContainerKind::Column, gap, padding, grow, align, true, None);
        Ok(Group {
            app: slf.clone().unbind(),
        })
    }

    #[pyo3(signature = (gap=None, padding=None, *, grow=false, align=None, wrap=true))]
    fn row<'py>(
        slf: &Bound<'py, Self>,
        gap: Option<f64>,
        padding: Option<f64>,
        grow: bool,
        align: Option<String>,
        wrap: bool,
    ) -> PyResult<Group> {
        slf.borrow_mut()
            .begin(ContainerKind::Row, gap, padding, grow, align, wrap, None);
        Ok(Group {
            app: slf.clone().unbind(),
        })
    }

    #[pyo3(signature = (title=None, *, gap=None, padding=None, grow=false))]
    fn card<'py>(
        slf: &Bound<'py, Self>,
        title: Option<String>,
        gap: Option<f64>,
        padding: Option<f64>,
        grow: bool,
    ) -> PyResult<Group> {
        slf.borrow_mut()
            .begin(ContainerKind::Card, gap, padding, grow, None, true, title);
        Ok(Group {
            app: slf.clone().unbind(),
        })
    }

    /// Close the innermost container manually (the `with` blocks do this for you).
    fn end(&mut self) {
        self.end_container();
    }

    // ----- widgets --------------------------------------------------------

    #[pyo3(signature = (text, *, level=1, id=None))]
    fn heading(&mut self, text: String, level: u8, id: Option<u64>) -> u64 {
        let id = id.unwrap_or_else(|| self.take_id());
        self.push(Node::Heading {
            id,
            text,
            level,
        });
        id
    }

    #[pyo3(signature = (text, *, muted=false, id=None))]
    fn text(&mut self, text: String, muted: bool, id: Option<u64>) -> u64 {
        let id = id.unwrap_or_else(|| self.take_id());
        self.push(Node::Text { id, text, muted });
        id
    }

    #[pyo3(signature = (label, *, on_click=None, variant=None, id=None))]
    fn button(
        &mut self,
        label: String,
        on_click: Option<Py<PyAny>>,
        variant: Option<String>,
        id: Option<u64>,
    ) -> u64 {
        let id = id.unwrap_or_else(|| self.take_id());
        if let Some(callback) = on_click {
            self.callbacks.insert(id, callback);
        }
        self.push(Node::Button {
            id,
            label,
            variant: Variant::parse(variant.as_deref().unwrap_or("primary")),
        });
        id
    }

    #[pyo3(signature = (placeholder=None, value=None, *, on_change=None, password=false, id=None))]
    fn input(
        &mut self,
        placeholder: Option<String>,
        value: Option<String>,
        on_change: Option<Py<PyAny>>,
        password: bool,
        id: Option<u64>,
    ) -> u64 {
        let id = id.unwrap_or_else(|| self.take_id());
        if let Some(callback) = on_change {
            self.callbacks.insert(id, callback);
        }
        self.push(Node::Input {
            id,
            placeholder: placeholder.unwrap_or_default(),
            value: value.unwrap_or_default(),
            password,
        });
        id
    }

    #[pyo3(signature = (label, *, checked=false, on_change=None, id=None))]
    fn switch(
        &mut self,
        label: String,
        checked: bool,
        on_change: Option<Py<PyAny>>,
        id: Option<u64>,
    ) -> u64 {
        let id = id.unwrap_or_else(|| self.take_id());
        if let Some(callback) = on_change {
            self.callbacks.insert(id, callback);
        }
        self.push(Node::Switch {
            id,
            label,
            checked,
        });
        id
    }

    #[pyo3(signature = (value, *, label=None, id=None))]
    fn progress(&mut self, value: f64, label: Option<String>, id: Option<u64>) -> u64 {
        let id = id.unwrap_or_else(|| self.take_id());
        self.push(Node::Progress { id, value, label });
        id
    }

    #[pyo3(signature = (text, *, tone=None))]
    fn badge(&mut self, text: String, tone: Option<String>) -> u64 {
        let id = self.take_id();
        self.push(Node::Badge {
            text,
            tone: Tone::parse(tone.as_deref().unwrap_or("accent")),
        });
        id
    }

    #[pyo3(signature = (src, *, alt=None, height=None))]
    fn image(&mut self, src: String, alt: Option<String>, height: Option<f64>) {
        self.push(Node::Image {
            src,
            alt: alt.unwrap_or_default(),
            height,
        });
    }

    fn link(&mut self, text: String, href: String) {
        self.push(Node::Link { text, href });
    }

    fn divider(&mut self) {
        self.push(Node::Divider);
    }

    #[pyo3(signature = (size=16.0))]
    fn spacer(&mut self, size: f64) {
        self.push(Node::Spacer { size });
    }

    /// Inject raw HTML into the layout (trusted content only).
    #[pyo3(signature = (raw, *, id=None))]
    fn html(&mut self, raw: String, id: Option<u64>) -> u64 {
        let id = id.unwrap_or_else(|| self.take_id());
        self.push(Node::Html { id, raw });
        id
    }

    // ----- live updates ---------------------------------------------------

    /// Show a floating notification in the bottom right corner.
    #[pyo3(signature = (message, *, kind="info"))]
    fn toast(&self, message: String, kind: &str) {
        self.eval(format!(
            "window.vg && window.vg.toast({}, {});",
            render::js_str(&message),
            render::js_str(kind)
        ));
    }

    /// Replace the text of a heading or a paragraph.
    fn set_text(&self, id: u64, text: &str) {
        self.eval(format!(
            "window.vg && window.vg.setText({}, {});",
            id,
            render::js_str(text)
        ));
    }

    /// Replace the content of an input.
    fn set_value(&self, id: u64, value: &str) {
        self.eval(format!(
            "window.vg && window.vg.setValue({}, {});",
            id,
            render::js_str(value)
        ));
    }

    fn set_checked(&self, id: u64, checked: bool) {
        self.eval(format!(
            "window.vg && window.vg.setChecked({}, {});",
            id, checked
        ));
    }

    fn set_progress(&self, id: u64, value: f64) {
        self.eval(format!(
            "window.vg && window.vg.setProgress({}, {});",
            id, value
        ));
    }

    /// Replace the inner HTML of a node created with `html()`.
    fn set_html(&self, id: u64, html: &str) {
        self.eval(format!(
            "window.vg && window.vg.setHtml({}, {});",
            id,
            render::js_str(html)
        ));
    }

    fn set_theme(&self, theme: &str) {
        self.eval(format!(
            "window.vg && window.vg.setTheme({});",
            render::js_str(theme)
        ));
    }

    /// Run arbitrary JavaScript inside the window (advanced escape hatch).
    fn execute_js(&self, script: &str) {
        self.eval(script.to_string());
    }

    // ----- rendering ------------------------------------------------------

    /// Return the complete HTML document (useful for debugging or static export).
    fn to_html(&mut self) -> String {
        self.collapse();
        render::document(&self.config, &self.stack[0].children)
    }

    /// Write the document to disk.
    fn save_html(&mut self, path: String) -> PyResult<()> {
        let html = self.to_html();
        std::fs::write(&path, html)
            .map_err(|err| PyRuntimeError::new_err(format!("cannot write {path}: {err}")))
    }

    /// Open the UI in the default browser instead of a native window.
    fn open_in_browser(&mut self) -> PyResult<String> {
        let html = self.to_html();
        let path = std::env::temp_dir().join(format!("visgui-{}.html", std::process::id()));
        std::fs::write(&path, html)
            .map_err(|err| PyRuntimeError::new_err(format!("cannot write preview: {err}")))?;
        let display = path.display().to_string();
        #[cfg(target_os = "windows")]
        let status = std::process::Command::new("cmd")
            .args(["/C", "start", "", &display])
            .status();
        #[cfg(target_os = "macos")]
        let status = std::process::Command::new("open").arg(&display).status();
        #[cfg(all(unix, not(target_os = "macos")))]
        let status = std::process::Command::new("xdg-open").arg(&display).status();

        match status {
            Ok(_) => Ok(display),
            Err(err) => Err(PyRuntimeError::new_err(format!(
                "cannot open the browser: {err}"
            ))),
        }
    }

    /// Show the window and enter the event loop. Blocks until the window closes.
    fn run(slf: &Bound<'_, Self>, py: Python<'_>) -> PyResult<()> {
        let (config, html, runtime, app) = {
            let mut this = slf.borrow_mut();
            if this.started {
                return Err(PyRuntimeError::new_err("App.run() can only be called once"));
            }
            this.started = true;
            this.collapse();
            let config = this.config.clone();
            let html = render::document(&config, &this.stack[0].children);
            (config, html, this.runtime.clone(), slf.clone().unbind())
        };

        let result = py.allow_threads(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                window::run(&config, html, runtime, move |message| {
                    Python::with_gil(|py| {
                        let bound = app.bind(py);
                        if let Err(err) = dispatch(py, bound, message) {
                            err.print(py);
                        }
                    });
                })
            }));

            match outcome {
                Ok(result) => result,
                Err(_) => Err(
                    "cannot start the window; create and run App from the main thread".to_string(),
                ),
            }
        });

        result.map_err(PyRuntimeError::new_err)
    }

    /// Ask the window to close.
    fn close(&self) {
        self.runtime.close();
    }

    /// `True` while the window is open.
    #[getter]
    fn is_open(&self) -> bool {
        self.runtime.is_running()
    }

    fn __repr__(&self) -> String {
        format!(
            "App(title='{}', theme='{}', size={}x{})",
            self.config.title, self.config.theme, self.config.width, self.config.height
        )
    }
}

#[pymodule]
fn visgui(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<App>()?;
    module.add_class::<Group>()?;
    module.add_class::<Event>()?;
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add("__all__", vec!["App", "Group", "Event"])?;
    Ok(())
}
