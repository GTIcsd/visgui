//! Native window + web view host, and the queue of JavaScript updates.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::window::WindowBuilder;
use wry::http::Request;
use wry::{PageLoadEvent, WebContext, WebViewBuilder};

use crate::dom::Config;

/// WebView2 keeps a browser profile on disk. Without an explicit location it
/// tries to create one next to the host executable, which fails when Python
/// lives in a read-only directory such as `C:\Program Files`.
fn data_directory() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("visGUI").join("webview2")
}

pub enum UserEvent {
    /// Run the JavaScript commands that Python queued.
    Flush,
    /// Leave the event loop and return control to Python.
    Close,
}

pub struct Runtime {
    commands: Mutex<Vec<String>>,
    proxy: Mutex<Option<EventLoopProxy<UserEvent>>>,
    running: AtomicBool,
}

impl Runtime {
    pub fn new() -> Runtime {
        Runtime {
            commands: Mutex::new(Vec::new()),
            proxy: Mutex::new(None),
            running: AtomicBool::new(false),
        }
    }

    /// Queue a JavaScript snippet and ask the window to execute it.
    pub fn push(&self, script: String) {
        if let Ok(mut queue) = self.commands.lock() {
            queue.push(script);
        }
        self.notify();
    }

    pub fn notify(&self) {
        if let Ok(proxy) = self.proxy.lock() {
            if let Some(proxy) = proxy.as_ref() {
                let _ = proxy.send_event(UserEvent::Flush);
            }
        }
    }

    pub fn close(&self) {
        if let Ok(proxy) = self.proxy.lock() {
            if let Some(proxy) = proxy.as_ref() {
                let _ = proxy.send_event(UserEvent::Close);
            }
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    fn drain(&self) -> Vec<String> {
        match self.commands.lock() {
            Ok(mut queue) => std::mem::take(&mut *queue),
            Err(_) => Vec::new(),
        }
    }
}

pub fn run(
    config: &Config,
    html: String,
    runtime: Arc<Runtime>,
    on_message: impl Fn(&str) + 'static,
) -> Result<(), String> {
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    let proxy = event_loop.create_proxy();
    if let Ok(mut slot) = runtime.proxy.lock() {
        *slot = Some(proxy);
    }
    runtime.running.store(true, Ordering::SeqCst);

    let window = WindowBuilder::new()
        .with_title(config.title.as_str())
        .with_inner_size(LogicalSize::new(config.width, config.height))
        .with_min_inner_size(LogicalSize::new(420.0, 320.0))
        .with_resizable(config.resizable)
        .build(&event_loop)
        .map_err(|err| {
            clear_runtime(&runtime);
            format!("cannot create a window: {err}")
        })?;

    let ipc_runtime = runtime.clone();
    let load_runtime = runtime.clone();
    let background = match config.theme.as_str() {
        "light" => (242u8, 243u8, 250u8, 255u8),
        _ => (10u8, 11u8, 16u8, 255u8),
    };
    let profile = data_directory();
    let _ = std::fs::create_dir_all(&profile);
    let mut context = WebContext::new(Some(profile));
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_html(html)
        .with_background_color(background)
        .with_devtools(config.debug)
        .with_ipc_handler(move |request: Request<String>| {
            on_message(request.body());
            ipc_runtime.notify();
        })
        .with_on_page_load_handler(move |event, _url| {
            if let PageLoadEvent::Finished = event {
                load_runtime.notify();
            }
        })
        .build(&window)
        .map_err(|err| {
            clear_runtime(&runtime);
            format!("cannot create the web view: {err}")
        })?;

    let loop_runtime = runtime.clone();
    event_loop.run_return(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Flush) => {
                for script in loop_runtime.drain() {
                    let _ = webview.evaluate_script(&script);
                }
            }
            Event::UserEvent(UserEvent::Close) => *control_flow = ControlFlow::Exit,
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            _ => {}
        }
    });

    clear_runtime(&runtime);
    Ok(())
}

fn clear_runtime(runtime: &Arc<Runtime>) {
    runtime.running.store(false, Ordering::SeqCst);
    if let Ok(mut slot) = runtime.proxy.lock() {
        *slot = None;
    }
}
