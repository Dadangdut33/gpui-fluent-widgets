/// Localizable widget strings matching `FluentTranslator`.
#[derive(Debug, Clone)]
pub struct FluentTranslator {
    pub ok: &'static str,
    pub cancel: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
    pub close: &'static str,
    pub search: &'static str,
    pub reset: &'static str,
    pub add_folder: &'static str,
    pub choose_color: &'static str,
    pub choose_file: &'static str,
    pub choose_folder: &'static str,
    pub record_shortcut: &'static str,
    pub press_keys: &'static str,
    pub empty: &'static str,
}

impl Default for FluentTranslator {
    fn default() -> Self {
        Self {
            ok: "OK",
            cancel: "Cancel",
            yes: "Yes",
            no: "No",
            close: "Close",
            search: "Search",
            reset: "Reset",
            add_folder: "Add folder",
            choose_color: "Choose color",
            choose_file: "Choose file",
            choose_folder: "Choose folder",
            record_shortcut: "Record shortcut",
            press_keys: "Press key combination...",
            empty: "No items",
        }
    }
}
