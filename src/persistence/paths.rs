use std::path::PathBuf;

pub(crate) fn data_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("med-tracker"))
}
