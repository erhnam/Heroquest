use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vitality {
    pub body: u8,
    pub max_body: u8,
    pub mind: u8,
    pub max_mind: u8,
}

impl Vitality {
    pub fn new(body: u8, mind: u8) -> Self {
        Self {
            body,
            max_body: body,
            mind,
            max_mind: mind,
        }
    }

    pub fn lose_body(&mut self, amount: u8) {
        self.body = self.body.saturating_sub(amount);
    }

    pub fn heal_body(&mut self, amount: u8) {
        self.body = self.body.saturating_add(amount).min(self.max_body);
    }
}

impl Default for Vitality {
    fn default() -> Self {
        Self::new(1, 1)
    }
}
