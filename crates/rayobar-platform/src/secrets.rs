//! Blocking OS credential APIs belong on a worker. Scope the LLM account to
//! its configured endpoint so changing servers never carries a stored key over.
pub fn stored(account: &str) -> Option<String> {
    keyring::Entry::new("RayoBar", account)
        .ok()
        .and_then(|e| e.get_password().ok())
        .filter(|s| !s.is_empty())
}
pub fn get(account: &str, variable: &str) -> Option<String> {
    stored(account)
        .or_else(|| std::env::var(variable).ok())
        .filter(|s| !s.is_empty())
}
pub fn save(account: &str, value: &str) -> Result<(), &'static str> {
    keyring::Entry::new("RayoBar", account)
        .and_then(|e| e.set_password(value))
        .map_err(|_| "Unlock the OS keyring and save again.")
}
