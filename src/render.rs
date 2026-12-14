//! Turns the UI tree into a single self-contained HTML document.

use crate::dom::{Config, ContainerKind, Node};
use crate::theme;

pub fn esc(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn num(value: f64) -> String {
    if value.fract().abs() < f64::EPSILON {
        format!("{}", value as i64)
    } else {
        format!("{:.2}", value)
    }
}

pub(crate) fn js_str(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

pub fn document(cfg: &Config, nodes: &[Node]) -> String {
    let mut body = String::new();
    render_nodes(nodes, &mut body);

    let mut root_style = format!("max-width:{}px;padding:{}px;", num(cfg.max_width), num(cfg.padding));

    let body_class = if cfg.center {
        root_style.push_str("justify-content:center;min-height:100vh;");
        " class=\"vg-center\""
    } else {
        ""
    };

    let theme = match cfg.theme.as_str() {
        "light" => "light",
        "auto" => "auto",
        _ => "dark",
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>{css}</style>
</head>
<body{body_class}>
<main class="vg-root" style="{root_style}">
{body}
</main>
<script>{script}</script>
</body>
</html>"#,
        theme = theme,
        title = esc(&cfg.title),
        css = theme::stylesheet(&cfg.accent, &cfg.accent2),
        body_class = body_class,
        root_style = root_style,
        body = body,
        script = SCRIPT,
    )
}

fn render_nodes(nodes: &[Node], out: &mut String) {
    for node in nodes {
        render_node(node, out);
    }
}

fn render_node(node: &Node, out: &mut String) {
    match node {
        Node::Container(container) => {
            let mut classes = match container.kind {
                ContainerKind::Column => "vg-column".to_string(),
                ContainerKind::Row => {
                    if container.wrap {
                        "vg-row".to_string()
                    } else {
                        "vg-row vg-nowrap".to_string()
                    }
                }
                ContainerKind::Card => "vg-card".to_string(),
            };
            if container.grow {
                classes.push_str(" vg-grow");
            }

            let mut style = String::new();
            if let Some(gap) = container.gap {
                style.push_str(&format!("gap:{}px;", num(gap)));
            }
            if let Some(padding) = container.padding {
                style.push_str(&format!("padding:{}px;", num(padding)));
            }
            if container.grow {
                style.push_str("flex:1 1 0;");
            }
            if let Some(align) = container.align {
                style.push_str(&format!("align-items:{};", align.css()));
            }

            out.push_str(&format!("<div class=\"{}\"", classes));
            if !style.is_empty() {
                out.push_str(&format!(" style=\"{}\"", style));
            }
            out.push('>');

            if let Some(title) = &container.title {
                out.push_str(&format!("<div class=\"vg-card-title\">{}</div>", esc(title)));
            }

            render_nodes(&container.children, out);
            out.push_str("</div>");
        }
        Node::Heading { id, text, level } => {
            let level = (*level).clamp(1, 3);
            out.push_str(&format!(
                "<h{level} class=\"vg-h{level}\" data-vg-text=\"{id}\">{text}</h{level}>",
                level = level,
                id = id,
                text = esc(text),
            ));
        }
        Node::Text { id, text, muted } => {
            out.push_str(&format!(
                "<p class=\"vg-text{}\" data-vg-text=\"{id}\">{text}</p>",
                if *muted { " vg-muted" } else { "" },
                id = id,
                text = esc(text),
            ));
        }
        Node::Button { id, label, variant } => {
            out.push_str(&format!(
                "<button type=\"button\" class=\"vg-btn vg-btn-{}\" data-vg-click=\"{id}\">{label}</button>",
                variant.class(),
                id = id,
                label = esc(label),
            ));
        }
        Node::Input {
            id,
            placeholder,
            value,
            password,
        } => {
            let kind = if *password { "password" } else { "text" };
            out.push_str(&format!(
                "<input class=\"vg-input\" type=\"{kind}\" data-vg-input=\"{id}\" placeholder=\"{placeholder}\" value=\"{value}\">",
                kind = kind,
                id = id,
                placeholder = esc(placeholder),
                value = esc(value),
            ));
        }
        Node::Switch { id, label, checked } => {
            out.push_str(&format!(
                "<label class=\"vg-switch\"><input type=\"checkbox\" data-vg-toggle=\"{id}\"{checked}><span class=\"vg-switch-ui\"></span><span class=\"vg-switch-text\">{label}</span></label>",
                id = id,
                checked = if *checked { " checked" } else { "" },
                label = esc(label),
            ));
        }
        Node::Badge { text, tone } => {
            out.push_str(&format!(
                "<span class=\"vg-badge vg-badge-{}\">{}</span>",
                tone.class(),
                esc(text)
            ));
        }
        Node::Divider => out.push_str("<div class=\"vg-divider\"></div>"),
        Node::Spacer { size } => {
            out.push_str(&format!(
                "<div class=\"vg-spacer\" style=\"height:{}px\"></div>",
                num(*size)
            ));
        }
        Node::Image { src, alt, height } => {
            let style = height
                .map(|h| format!(" style=\"height:{}px;object-fit:cover\"", num(h)))
                .unwrap_or_default();
            out.push_str(&format!(
                "<img class=\"vg-image\" src=\"{}\" alt=\"{}\"{}>",
                esc(src),
                esc(alt),
                style
            ));
        }
        Node::Link { text, href } => {
            out.push_str(&format!(
                "<a class=\"vg-link\" href=\"{}\" target=\"_blank\" rel=\"noreferrer noopener\">{}</a>",
                esc(href),
                esc(text)
            ));
        }
        Node::Progress { id, value, label } => {
            let value = value.clamp(0.0, 100.0);
            out.push_str("<div class=\"vg-progress-wrap\">");
            if let Some(label) = label {
                out.push_str(&format!(
                    "<div class=\"vg-progress-head\"><span>{}</span><span data-vg-progress-text=\"{id}\">{}%</span></div>",
                    esc(label),
                    value.round() as i64,
                    id = id
                ));
            }
            out.push_str(&format!(
                "<div class=\"vg-progress\"><div class=\"vg-progress-bar\" data-vg-progress=\"{id}\" style=\"width:{}%\"></div></div></div>",
                value,
                id = id
            ));
        }
        Node::Html { id, raw } => {
            out.push_str(&format!(
                "<div data-vg-html=\"{id}\">{raw}</div>",
                id = id,
                raw = raw
            ));
        }
    }
}

const SCRIPT: &str = r#"
(function () {
  "use strict";

  var post = function (message) {
    try {
      window.ipc.postMessage(JSON.stringify(message));
    } catch (error) {
      console.log("visgui:", message);
    }
  };

  document.addEventListener("click", function (event) {
    var el = event.target.closest("[data-vg-click]");
    if (el) {
      post({ type: "click", id: Number(el.dataset.vgClick) });
    }
  });

  document.addEventListener("input", function (event) {
    var el = event.target.closest("[data-vg-input]");
    if (el) {
      post({ type: "input", id: Number(el.dataset.vgInput), value: el.value });
    }
  });

  document.addEventListener("change", function (event) {
    var el = event.target.closest("[data-vg-toggle]");
    if (el) {
      post({ type: "toggle", id: Number(el.dataset.vgToggle), checked: el.checked });
    }
  });

  var pick = function (selector) {
    return document.querySelector(selector);
  };

  var toastBox = function () {
    var box = document.getElementById("vg-toasts");
    if (!box) {
      box = document.createElement("div");
      box.id = "vg-toasts";
      document.body.appendChild(box);
    }
    return box;
  };

  window.vg = {
    setText: function (id, text) {
      var el = pick('[data-vg-text="' + id + '"]');
      if (el) el.textContent = text;
    },
    setValue: function (id, value) {
      var el = pick('[data-vg-input="' + id + '"]');
      if (el) el.value = value;
    },
    setChecked: function (id, value) {
      var el = pick('[data-vg-toggle="' + id + '"]');
      if (el) el.checked = Boolean(value);
    },
    setProgress: function (id, value) {
      var v = Math.max(0, Math.min(100, Number(value)));
      var bar = pick('[data-vg-progress="' + id + '"]');
      if (bar) bar.style.width = v + "%";
      var text = pick('[data-vg-progress-text="' + id + '"]');
      if (text) text.textContent = Math.round(v) + "%";
    },
    setHtml: function (id, html) {
      var el = pick('[data-vg-html="' + id + '"]');
      if (el) el.innerHTML = html;
    },
    setTheme: function (name) {
      document.documentElement.dataset.theme = name;
    },
    toast: function (message, kind) {
      var box = toastBox();
      var toast = document.createElement("div");
      toast.className = "vg-toast vg-toast-" + (kind || "info");
      toast.textContent = message;
      box.appendChild(toast);
      setTimeout(function () {
        toast.classList.add("vg-toast-out");
        setTimeout(function () {
          toast.remove();
        }, 320);
      }, 2600);
    }
  };
})();
"#;
