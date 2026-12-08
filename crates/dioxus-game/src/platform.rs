//! Small platform shims that differ between wasm and native targets.

/// Yield for roughly one frame so the UI can paint before blocking work.
pub async fn next_frame() {
    #[cfg(target_arch = "wasm32")]
    gloo_timers::future::TimeoutFuture::new(16).await;
    #[cfg(not(target_arch = "wasm32"))]
    tokio::time::sleep(std::time::Duration::from_millis(16)).await;
}
