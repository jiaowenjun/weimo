use anyhow::Result;

#[test]
fn health_ok() -> Result<()> {
    if std::env::var("WEIMO_RUN_INTEGRATION_TESTS").ok().as_deref() != Some("1") {
        return Ok(());
    }
    let base =
        std::env::var("WEIMO_API_BASE_URL").unwrap_or_else(|_| "http://localhost:8000".to_string());
    let url = format!("{}/health", base.trim_end_matches('/'));
    let body = reqwest::blocking::get(url)?.text()?;
    assert!(body.contains("OK"));
    Ok(())
}
