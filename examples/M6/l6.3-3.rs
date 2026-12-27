#[cfg(feature = "trace")]
pub fn describe(id: u32) -> String {
    format!("capteur {id}")
}
