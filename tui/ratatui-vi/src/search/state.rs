#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchDir {
    Forward,
    Backward,
}

#[derive(Debug, Clone)]
pub struct SearchState {
    pub dir: SearchDir,
    pub pattern: String,
}

impl SearchState {
    pub fn new(dir: SearchDir, pattern: String) -> Self {
        Self { dir, pattern }
    }
}

