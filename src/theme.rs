//! Design tokens, colour helpers and the stylesheet that ships with the app.

/// Rotate the hue of an accent colour to get a pleasant gradient partner.
pub fn derive_accent2(hex: &str) -> String {
    let Some((r, g, b)) = parse_hex(hex) else {
        return "#4cc9f0".to_string();
    };
    let (h, s, l) = rgb_to_hsl(r, g, b);
    let h2 = (h + 360.0 - 48.0) % 360.0;
    let s2 = (s * 0.92).clamp(0.45, 1.0);
    let l2 = (l + 0.07).clamp(0.35, 0.78);
    let (r2, g2, b2) = hsl_to_rgb(h2, s2, l2);
    format!("#{:02x}{:02x}{:02x}", r2, g2, b2)
}

/// Normalise a user supplied colour: accepts `#rgb`, `#rrggbb`, `rgb(...)` is not
/// supported on purpose — we only need something safe to inline into CSS.
pub fn sanitize_hex(value: &str) -> Option<String> {
    let trimmed = value.trim();
    let body = trimmed.strip_prefix('#')?;
    let full = match body.len() {
        3 => body
            .chars()
            .flat_map(|c| [c, c])
            .collect::<String>(),
        6 => body.to_string(),
        _ => return None,
    };
    if full.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{}", full.to_ascii_lowercase()))
    } else {
        None
    }
}

fn parse_hex(hex: &str) -> Option<(f64, f64, f64)> {
    let value = sanitize_hex(hex)?;
    let r = u8::from_str_radix(&value[1..3], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&value[3..5], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&value[5..7], 16).ok()? as f64 / 255.0;
    Some((r, g, b))
}

fn rgb_to_hsl(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let delta = max - min;
    if delta.abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    let h = if max == r {
        ((g - b) / delta + if g < b { 6.0 } else { 0.0 }) * 60.0
    } else if max == g {
        ((b - r) / delta + 2.0) * 60.0
    } else {
        ((r - g) / delta + 4.0) * 60.0
    };
    (h, s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let to_u8 = |v: f64| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    (to_u8(r1), to_u8(g1), to_u8(b1))
}

pub fn stylesheet(accent: &str, accent2: &str) -> String {
    CSS.replace("@@ACCENT@@", accent)
        .replace("@@ACCENT2@@", accent2)
}

const CSS: &str = r#"
*, *::before, *::after { box-sizing: border-box; }

:root {
  color-scheme: dark;
  --accent: @@ACCENT@@;
  --accent-2: @@ACCENT2@@;
  --accent-soft: color-mix(in srgb, var(--accent) 18%, transparent);
  --accent-ring: color-mix(in srgb, var(--accent) 32%, transparent);
  --accent-glow: color-mix(in srgb, var(--accent) 45%, transparent);

  --bg: #0a0b10;
  --bg-2: #10121a;
  --surface: rgba(255, 255, 255, 0.045);
  --surface-2: rgba(255, 255, 255, 0.075);
  --surface-hover: rgba(255, 255, 255, 0.10);
  --border: rgba(255, 255, 255, 0.085);
  --border-strong: rgba(255, 255, 255, 0.16);

  --text: #eef0f7;
  --text-muted: #a3a9bc;
  --text-faint: #6e7488;

  --input-bg: rgba(0, 0, 0, 0.30);
  --card-base: rgba(17, 19, 29, 0.72);
  --card-top: rgba(255, 255, 255, 0.085);
  --card-bottom: rgba(255, 255, 255, 0.022);
  --card-inner: rgba(255, 255, 255, 0.06);

  --shadow: 0 28px 60px -30px rgba(0, 0, 0, 0.85), 0 2px 10px rgba(0, 0, 0, 0.25);
  --radius: 18px;
}

html[data-theme="light"] {
  color-scheme: light;
  --bg: #f2f3fa;
  --bg-2: #ffffff;
  --surface: rgba(16, 20, 42, 0.045);
  --surface-2: rgba(16, 20, 42, 0.075);
  --surface-hover: rgba(16, 20, 42, 0.10);
  --border: rgba(16, 20, 42, 0.10);
  --border-strong: rgba(16, 20, 42, 0.18);

  --text: #12162a;
  --text-muted: #555d78;
  --text-faint: #8a91a8;

  --input-bg: #ffffff;
  --card-base: rgba(255, 255, 255, 0.88);
  --card-top: rgba(255, 255, 255, 0.92);
  --card-bottom: rgba(255, 255, 255, 0.66);
  --card-inner: rgba(255, 255, 255, 0.9);

  --shadow: 0 26px 60px -30px rgba(23, 26, 52, 0.32), 0 2px 8px rgba(23, 26, 52, 0.06);
}

@media (prefers-color-scheme: light) {
  html[data-theme="auto"] {
    color-scheme: light;
    --bg: #f2f3fa;
    --bg-2: #ffffff;
    --surface: rgba(16, 20, 42, 0.045);
    --surface-2: rgba(16, 20, 42, 0.075);
    --surface-hover: rgba(16, 20, 42, 0.10);
    --border: rgba(16, 20, 42, 0.10);
    --border-strong: rgba(16, 20, 42, 0.18);
    --text: #12162a;
    --text-muted: #555d78;
    --text-faint: #8a91a8;
    --input-bg: #ffffff;
    --card-base: rgba(255, 255, 255, 0.88);
    --card-top: rgba(255, 255, 255, 0.92);
    --card-bottom: rgba(255, 255, 255, 0.66);
    --card-inner: rgba(255, 255, 255, 0.9);
    --shadow: 0 26px 60px -30px rgba(23, 26, 52, 0.32), 0 2px 8px rgba(23, 26, 52, 0.06);
  }
}

html, body { min-height: 100%; }

body {
  margin: 0;
  color: var(--text);
  font-family: "Segoe UI Variable Display", "Segoe UI", Inter, -apple-system,
    BlinkMacSystemFont, system-ui, sans-serif;
  font-size: 15px;
  line-height: 1.55;
  background-color: var(--bg);
  background-image:
    radial-gradient(900px 520px at 8% -12%, color-mix(in srgb, var(--accent) 24%, transparent), transparent 62%),
    radial-gradient(820px 520px at 104% -6%, color-mix(in srgb, var(--accent-2) 19%, transparent), transparent 58%),
    linear-gradient(180deg, var(--bg-2) 0%, var(--bg) 46%, var(--bg) 100%);
  background-attachment: fixed;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
  overflow-x: hidden;
}

::selection { background: var(--accent-soft); color: var(--text); }

::-webkit-scrollbar { width: 10px; height: 10px; }
::-webkit-scrollbar-track { background: transparent; }
::-webkit-scrollbar-thumb {
  background: var(--border-strong);
  border-radius: 99px;
  border: 2px solid transparent;
  background-clip: content-box;
}
::-webkit-scrollbar-thumb:hover { background: var(--text-faint); background-clip: content-box; }

body.vg-center {
  display: flex;
  align-items: center;
  justify-content: center;
}

.vg-root {
  position: relative;
  width: 100%;
  margin: 0 auto;
  padding: 34px;
  display: flex;
  flex-direction: column;
  animation: vg-fade 0.5s ease both;
}

.vg-root > * { animation: vg-rise 0.55s cubic-bezier(0.22, 0.61, 0.36, 1) both; }
.vg-root > *:nth-child(2) { animation-delay: 0.04s; }
.vg-root > *:nth-child(3) { animation-delay: 0.08s; }
.vg-root > *:nth-child(4) { animation-delay: 0.12s; }
.vg-root > *:nth-child(5) { animation-delay: 0.16s; }
.vg-root > *:nth-child(n + 6) { animation-delay: 0.2s; }

.vg-column { display: flex; flex-direction: column; min-width: 0; }
.vg-row { display: flex; flex-direction: row; align-items: center; flex-wrap: wrap; min-width: 0; }
.vg-row.vg-nowrap { flex-wrap: nowrap; }
.vg-grow { flex: 1 1 0; }

.vg-card {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
  padding: 24px;
  border-radius: 22px;
  border: 1px solid var(--border);
  background-color: var(--card-base);
  background-image: linear-gradient(158deg, var(--card-top), var(--card-bottom));
  box-shadow: var(--shadow), inset 0 1px 0 var(--card-inner);
  backdrop-filter: blur(20px) saturate(130%);
  transition: border-color 0.25s ease, transform 0.25s ease, box-shadow 0.25s ease;
}

.vg-card:hover { border-color: var(--border-strong); }

.vg-card-title {
  margin: 0;
  font-size: 12.5px;
  font-weight: 650;
  letter-spacing: 0.10em;
  text-transform: uppercase;
  color: var(--text-faint);
}

.vg-h1, .vg-h2, .vg-h3 {
  margin: 0;
  font-weight: 720;
  letter-spacing: -0.028em;
  line-height: 1.14;
  text-wrap: balance;
}

.vg-h1 {
  font-size: clamp(28px, 4.4vw, 40px);
  background-image: linear-gradient(120deg, var(--text) 30%, color-mix(in srgb, var(--accent) 62%, var(--text)) 100%);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}
.vg-h2 { font-size: clamp(22px, 3vw, 28px); }
.vg-h3 { font-size: clamp(18px, 2.2vw, 21px); }

.vg-text { margin: 0; color: var(--text); max-width: 72ch; text-wrap: pretty; }
.vg-text.vg-muted { color: var(--text-muted); }

.vg-divider {
  height: 1px;
  width: 100%;
  border: 0;
  background: linear-gradient(90deg, transparent, var(--border-strong), transparent);
}

.vg-btn {
  appearance: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 12px 20px;
  border: 1px solid transparent;
  border-radius: 13px;
  font: inherit;
  font-size: 14.5px;
  font-weight: 620;
  line-height: 1;
  cursor: pointer;
  user-select: none;
  white-space: nowrap;
  transition: transform 0.16s ease, box-shadow 0.22s ease, background-color 0.22s ease,
    border-color 0.22s ease, color 0.22s ease;
}
.vg-btn:active { transform: translateY(1px) scale(0.985); }
.vg-btn:focus-visible { outline: none; box-shadow: 0 0 0 4px var(--accent-ring); }
.vg-column > .vg-btn, .vg-card > .vg-btn { align-self: flex-start; }

.vg-btn-primary {
  color: #ffffff;
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.18);
  background-image: linear-gradient(
    135deg,
    color-mix(in srgb, var(--accent) 94%, #000),
    color-mix(in srgb, var(--accent-2) 86%, #000)
  );
  box-shadow: 0 12px 28px -14px var(--accent-glow), inset 0 1px 0 rgba(255, 255, 255, 0.28);
}
.vg-btn-primary:hover {
  transform: translateY(-1px);
  box-shadow: 0 18px 36px -16px var(--accent-glow), inset 0 1px 0 rgba(255, 255, 255, 0.34);
}

.vg-btn-secondary {
  color: var(--text);
  background-color: var(--surface-2);
  border-color: var(--border);
}
.vg-btn-secondary:hover { background-color: var(--surface-hover); border-color: var(--border-strong); }

.vg-btn-ghost { color: var(--text-muted); background-color: transparent; }
.vg-btn-ghost:hover { color: var(--text); background-color: var(--surface); }

.vg-btn-danger {
  color: #ffffff;
  background-image: linear-gradient(135deg, #ff5f7e, #e11d48);
  box-shadow: 0 12px 28px -14px rgba(225, 29, 72, 0.75), inset 0 1px 0 rgba(255, 255, 255, 0.22);
}
.vg-btn-danger:hover { transform: translateY(-1px); }

.vg-input {
  width: 100%;
  min-width: 0;
  padding: 12px 15px;
  border: 1px solid var(--border);
  border-radius: 13px;
  background-color: var(--input-bg);
  color: var(--text);
  font: inherit;
  font-size: 14.5px;
  outline: none;
  transition: border-color 0.2s ease, box-shadow 0.2s ease, background-color 0.2s ease;
}
.vg-input::placeholder { color: var(--text-faint); }
.vg-input:hover { border-color: var(--border-strong); }
.vg-input:focus {
  border-color: color-mix(in srgb, var(--accent) 70%, var(--border));
  box-shadow: 0 0 0 4px var(--accent-ring);
  background-color: color-mix(in srgb, var(--input-bg) 88%, var(--accent) 12%);
}

.vg-switch {
  display: inline-flex;
  position: relative;
  align-items: center;
  gap: 11px;
  cursor: pointer;
  user-select: none;
  color: var(--text);
  font-size: 14.5px;
}
.vg-switch input { position: absolute; opacity: 0; width: 0; height: 0; }
.vg-switch-ui {
  position: relative;
  flex: none;
  width: 44px;
  height: 26px;
  border-radius: 99px;
  border: 1px solid var(--border);
  background-color: var(--surface-2);
  transition: background-color 0.22s ease, border-color 0.22s ease, box-shadow 0.22s ease;
}
.vg-switch-ui::after {
  content: "";
  position: absolute;
  top: 3px;
  left: 3px;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: #ffffff;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.35);
  transition: transform 0.24s cubic-bezier(0.34, 1.56, 0.64, 1);
}
.vg-switch input:checked + .vg-switch-ui {
  border-color: transparent;
  background-image: linear-gradient(135deg, var(--accent), var(--accent-2));
  box-shadow: 0 6px 18px -8px var(--accent-glow);
}
.vg-switch input:checked + .vg-switch-ui::after { transform: translateX(18px); }
.vg-switch input:focus-visible + .vg-switch-ui { box-shadow: 0 0 0 4px var(--accent-ring); }

.vg-badge {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 11px;
  border-radius: 99px;
  border: 1px solid var(--border-strong);
  background-color: var(--surface);
  font-size: 12px;
  font-weight: 640;
  letter-spacing: 0.01em;
  color: var(--text-muted);
}
.vg-badge-accent {
  color: color-mix(in srgb, var(--accent) 78%, var(--text));
  border-color: color-mix(in srgb, var(--accent) 34%, transparent);
  background-color: color-mix(in srgb, var(--accent) 12%, transparent);
}
.vg-badge-success {
  color: #4ade80;
  border-color: rgba(74, 222, 128, 0.32);
  background-color: rgba(74, 222, 128, 0.12);
}
.vg-badge-warning {
  color: #fbbf24;
  border-color: rgba(251, 191, 36, 0.32);
  background-color: rgba(251, 191, 36, 0.12);
}
.vg-badge-danger {
  color: #fb7185;
  border-color: rgba(251, 113, 133, 0.32);
  background-color: rgba(251, 113, 133, 0.12);
}

.vg-progress-wrap { display: flex; flex-direction: column; gap: 8px; width: 100%; }
.vg-progress-head {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  font-size: 12.5px;
  color: var(--text-muted);
}
.vg-progress {
  height: 8px;
  width: 100%;
  border-radius: 99px;
  background-color: var(--surface-2);
  overflow: hidden;
}
.vg-progress-bar {
  height: 100%;
  border-radius: inherit;
  background-image: linear-gradient(90deg, var(--accent), var(--accent-2));
  box-shadow: 0 0 16px -2px var(--accent-glow);
  transition: width 0.4s cubic-bezier(0.22, 0.61, 0.36, 1);
}

.vg-image {
  display: block;
  max-width: 100%;
  height: auto;
  border-radius: 14px;
  border: 1px solid var(--border);
}

.vg-link {
  color: color-mix(in srgb, var(--accent) 78%, var(--text));
  text-decoration: none;
  border-bottom: 1px solid color-mix(in srgb, var(--accent) 35%, transparent);
  transition: border-color 0.2s ease, color 0.2s ease;
}
.vg-link:hover { border-bottom-color: var(--accent); color: var(--accent); }

.vg-spacer { flex: none; }

#vg-toasts {
  position: fixed;
  right: 22px;
  bottom: 22px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  z-index: 9999;
  pointer-events: none;
}
.vg-toast {
  min-width: 180px;
  max-width: 360px;
  padding: 12px 16px;
  border-radius: 14px;
  border: 1px solid var(--border-strong);
  background-color: color-mix(in srgb, var(--bg-2) 82%, transparent);
  box-shadow: 0 18px 40px -18px rgba(0, 0, 0, 0.7);
  backdrop-filter: blur(18px);
  color: var(--text);
  font-size: 14px;
  animation: vg-toast-in 0.32s cubic-bezier(0.22, 0.61, 0.36, 1) both;
}
.vg-toast-success { border-color: rgba(74, 222, 128, 0.45); }
.vg-toast-error, .vg-toast-danger { border-color: rgba(251, 113, 133, 0.45); }
.vg-toast-out { animation: vg-toast-out 0.28s ease both; }

@keyframes vg-fade { from { opacity: 0; } to { opacity: 1; } }
@keyframes vg-rise {
  from { opacity: 0; transform: translateY(12px); }
  to { opacity: 1; transform: translateY(0); }
}
@keyframes vg-toast-in {
  from { opacity: 0; transform: translateY(10px) scale(0.97); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}
@keyframes vg-toast-out {
  to { opacity: 0; transform: translateY(6px) scale(0.98); }
}

@media (max-width: 720px) {
  .vg-root { padding: 20px; }
  .vg-card { padding: 18px; border-radius: 18px; }
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation-duration: 0.001ms !important; transition-duration: 0.001ms !important; }
}
"#;
