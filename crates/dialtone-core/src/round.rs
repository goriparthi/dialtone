/// One probe round: each DNS round trip (None when lost) and one TCP connect, in milliseconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Round {
    pub at_ms: u64,
    pub dns_ms: Vec<Option<f64>>,
    pub connect_ms: Option<f64>,
}

impl Round {
    /// Nothing came back at all: no DNS reply and no connection.
    pub fn is_dark(&self) -> bool {
        self.dns_ms.iter().all(Option::is_none) && self.connect_ms.is_none()
    }
}
