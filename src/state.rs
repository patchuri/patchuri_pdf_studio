use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub enum ActiveTab {
    Merger,
    Converter,
    Splitter,
    Compressor,
}

pub struct AppState {
    pub current_tab: ActiveTab,
    pub merger_files: Vec<PathBuf>,
    pub status_message: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_tab: ActiveTab::Merger,
            merger_files: Vec::new(),
            status_message: "Status: Siap digunakan.".to_string(),
        }
    }
}