#[derive(Default)]
pub struct Config {
    pub dark: bool,
    pub notify: bool,
}
impl Config {
    pub fn load() -> Self {
        let v = std::fs::read("prefs").unwrap_or_default();
        Self {
            dark: v.first() == Some(&1),
            notify: v.get(1) == Some(&1),
        }
    }
    pub fn save(&self) -> bool {
        std::fs::write("prefs", [self.dark as u8, self.notify as u8]).is_ok()
    }
}
