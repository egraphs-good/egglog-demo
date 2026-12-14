use egglog_experimental::{CommandOutput, SerializeConfig};
use log::{Level, Log, Metadata, Record};
use wasm_bindgen::prelude::*;
use web_sys::console;

#[wasm_bindgen(getter_with_clone)]
pub struct Result {
    pub text: String,
    pub dot: String,
    pub json: String,
    pub omitted: String,
    /// The text of each proof printed by a `prove` command.
    pub proofs: Vec<String>,
}

fn proof_texts(outputs: &[CommandOutput]) -> Vec<String> {
    outputs
        .iter()
        .filter(|output| matches!(output, CommandOutput::ProveExists { .. }))
        .map(|output| output.to_string())
        .collect()
}

/// egglog's proof viewer module, from the egglog that prints the proofs.
#[wasm_bindgen]
pub fn proof_viewer_js() -> String {
    egglog_experimental::proof::VIEWER_JS.to_string()
}

#[wasm_bindgen]
pub fn run_program(input: &str, proofs: bool) -> Result {
    let mut egraph = if proofs {
        // The experimental `run-schedule` shadows the built-in command with a
        // user-defined command that proof encoding does not support.
        egglog_experimental::EGraph::default().with_proofs_enabled()
    } else {
        egglog_experimental::new_experimental_egraph()
    };
    match egraph.parse_and_run_program(Some("web-demo.egg".into()), input) {
        // TODO: `serialize` does not understand the proof encoding yet: it emits the
        // internal proof tables and puts every term in its own e-class. Skip it in
        // proof mode until it does (the page hides the visualization to match).
        Ok(outputs) if proofs => Result {
            text: outputs.iter().map(|s| s.to_string()).collect(),
            dot: "".to_string(),
            omitted: "".to_string(),
            json: "{}".to_string(),
            proofs: proof_texts(&outputs),
        },
        Ok(outputs) => {
            let output = egraph.serialize(SerializeConfig {
                max_functions: Some(40),
                max_calls_per_function: Some(40),
                ..Default::default()
            });
            Result {
                text: outputs
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(""),
                dot: output.egraph.to_dot(),
                omitted: output.omitted_description(),
                json: serde_json::to_string(&output.egraph).unwrap(),
                proofs: vec![],
            }
        }
        Err(e) => Result {
            text: e.to_string(),
            dot: "".to_string(),
            omitted: "".to_string(),
            json: "{}".to_string(),
            proofs: vec![],
        },
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    init();
    console_error_panic_hook::set_once();
}

/// The log styles
struct Style {
    lvl_trace: String,
    lvl_debug: String,
    lvl_info: String,
    lvl_warn: String,
    lvl_error: String,
}

impl Style {
    fn new() -> Self {
        let base = String::from("color: white; padding: 0 3px; background:");
        Style {
            lvl_trace: format!("{} gray;", base),
            lvl_debug: format!("{} blue;", base),
            lvl_info: format!("{} green;", base),
            lvl_warn: format!("{} orange;", base),
            lvl_error: format!("{} darkred;", base),
        }
    }

    fn get_lvl_style(&self, lvl: Level) -> &str {
        match lvl {
            Level::Trace => &self.lvl_trace,
            Level::Debug => &self.lvl_debug,
            Level::Info => &self.lvl_info,
            Level::Warn => &self.lvl_warn,
            Level::Error => &self.lvl_error,
        }
    }
}

// This is inspired by wasm_logger
struct WebDemoLogger {
    style: Style,
}

impl Log for WebDemoLogger {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            let style = &self.style;
            let s = format!(
                "<span style=\"{}\">{}</span>\n{}\n",
                style.get_lvl_style(record.level()),
                record.level(),
                record.args(),
            );
            log(record.level().as_str(), &s);
        }
    }

    fn flush(&self) {}
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen]
    fn log(level: &str, s: &str);
}

pub fn init() {
    let max_level = Level::Debug;
    let wl = WebDemoLogger {
        style: Style::new(),
    };

    match log::set_boxed_logger(Box::new(wl)) {
        Ok(_) => log::set_max_level(max_level.to_level_filter()),
        Err(e) => console::error_1(&JsValue::from(e.to_string())),
    }
}
