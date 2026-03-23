use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RegisterId {
    #[default]
    Unnamed,
    Named(char),
}

impl RegisterId {
    pub fn named(c: char) -> Option<Self> {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_lowercase() {
            Some(Self::Named(c))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegisterKind {
    #[default]
    Charwise,
    Linewise,
    Blockwise,
}

#[derive(Debug, Clone, Default)]
struct Register {
    text: String,
    kind: RegisterKind,
}

#[derive(Debug, Clone, Default)]
pub struct RegisterFile {
    active: RegisterId,
    unnamed: Register,
    named: HashMap<char, Register>,
}

impl RegisterFile {
    pub fn set_active(&mut self, id: RegisterId) {
        self.active = id;
    }

    pub fn read(&self, id: RegisterId) -> Option<(&str, RegisterKind)> {
        match id {
            RegisterId::Unnamed => {
                if self.unnamed.text.is_empty() {
                    None
                } else {
                    Some((&self.unnamed.text, self.unnamed.kind))
                }
            }
            RegisterId::Named(c) => self
                .named
                .get(&c)
                .and_then(|r| (!r.text.is_empty()).then_some((r.text.as_str(), r.kind))),
        }
    }

    pub fn read_active(&self) -> Option<(&str, RegisterKind)> {
        self.read(self.active)
    }

    pub fn write(&mut self, id: RegisterId, text: String, kind: RegisterKind) {
        match id {
            RegisterId::Unnamed => {
                self.unnamed.text = text;
                self.unnamed.kind = kind;
            }
            RegisterId::Named(c) => {
                self.named.insert(c, Register { text, kind });
            }
        }
    }

    pub fn write_active(&mut self, text: String, kind: RegisterKind) {
        let active = self.active;
        self.write(RegisterId::Unnamed, text.clone(), kind);
        if active != RegisterId::Unnamed {
            self.write(active, text, kind);
        }
    }
}
