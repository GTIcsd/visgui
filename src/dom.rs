//! The tiny declarative UI tree that Python builds and Rust renders.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

impl Variant {
    pub fn parse(value: &str) -> Variant {
        match value.to_ascii_lowercase().as_str() {
            "secondary" | "default" => Variant::Secondary,
            "ghost" | "text" => Variant::Ghost,
            "danger" | "destructive" => Variant::Danger,
            _ => Variant::Primary,
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Variant::Primary => "primary",
            Variant::Secondary => "secondary",
            Variant::Ghost => "ghost",
            Variant::Danger => "danger",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Accent,
    Success,
    Warning,
    Danger,
    Neutral,
}

impl Tone {
    pub fn parse(value: &str) -> Tone {
        match value.to_ascii_lowercase().as_str() {
            "success" | "green" => Tone::Success,
            "warning" | "amber" => Tone::Warning,
            "danger" | "red" => Tone::Danger,
            "neutral" | "muted" => Tone::Neutral,
            _ => Tone::Accent,
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Tone::Accent => "accent",
            Tone::Success => "success",
            Tone::Warning => "warning",
            Tone::Danger => "danger",
            Tone::Neutral => "neutral",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    Stretch,
}

impl Align {
    pub fn parse(value: &str) -> Option<Align> {
        match value.to_ascii_lowercase().as_str() {
            "start" | "left" | "top" => Some(Align::Start),
            "center" | "middle" => Some(Align::Center),
            "end" | "right" | "bottom" => Some(Align::End),
            "stretch" | "fill" => Some(Align::Stretch),
            _ => None,
        }
    }

    pub fn css(self) -> &'static str {
        match self {
            Align::Start => "flex-start",
            Align::Center => "center",
            Align::End => "flex-end",
            Align::Stretch => "stretch",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContainerKind {
    Column,
    Row,
    Card,
}

pub struct Container {
    pub kind: ContainerKind,
    pub gap: Option<f64>,
    pub padding: Option<f64>,
    pub grow: bool,
    pub align: Option<Align>,
    pub wrap: bool,
    pub title: Option<String>,
    pub children: Vec<Node>,
}

impl Container {
    pub fn new(kind: ContainerKind) -> Container {
        Container {
            kind,
            gap: None,
            padding: None,
            grow: false,
            align: None,
            wrap: true,
            title: None,
            children: Vec::new(),
        }
    }
}

pub enum Node {
    Container(Container),
    Heading {
        id: u64,
        text: String,
        level: u8,
    },
    Text {
        id: u64,
        text: String,
        muted: bool,
    },
    Button {
        id: u64,
        label: String,
        variant: Variant,
    },
    Input {
        id: u64,
        placeholder: String,
        value: String,
        password: bool,
    },
    Switch {
        id: u64,
        label: String,
        checked: bool,
    },
    Badge {
        text: String,
        tone: Tone,
    },
    Divider,
    Spacer {
        size: f64,
    },
    Image {
        src: String,
        alt: String,
        height: Option<f64>,
    },
    Link {
        text: String,
        href: String,
    },
    Progress {
        id: u64,
        value: f64,
        label: Option<String>,
    },
    Html {
        id: u64,
        raw: String,
    },
}

#[derive(Clone)]
pub struct Config {
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub theme: String,
    pub accent: String,
    pub accent2: String,
    pub resizable: bool,
    pub padding: f64,
    pub max_width: f64,
    pub center: bool,
    pub debug: bool,
}
