//! A picture of what the window shows, for `tabs.captureVisibleTab`. `src/webext.svelte.js` cuts out the page: the rest of the
//! app never goes to an extension.
use crate::Res;
use tauri::AppHandle;

/// The whole window as a PNG, in a `data:` address.
#[cfg(windows)]
#[tauri::command]
pub(crate) async fn extension_capture(app: AppHandle) -> Res<String> {
    use base64::Engine;
    use tauri::Manager;
    let failed = || "The page could not be captured".to_string();
    let (send, receive) = tokio::sync::oneshot::channel();
    let view = app.get_webview("main").ok_or_else(failed)?;
    // When something goes wrong in there, `send` is dropped and the waiting ends.
    view.with_webview(move |v| {
        let _ = capture(&v.controller(), send);
    })
    .map_err(|e| e.to_string())?;
    let wait = std::time::Duration::from_secs(10);
    let bytes: Option<Vec<u8>> = tokio::time::timeout(wait, receive)
        .await
        .ok()
        .and_then(Result::ok);
    let bytes = bytes.filter(|b| !b.is_empty()).ok_or_else(failed)?;
    let b = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:image/png;base64,{b}"))
}
#[cfg(windows)]
fn capture(
    controller: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller,
    send: tokio::sync::oneshot::Sender<Vec<u8>>,
) -> windows::core::Result<()> {
    use webview2_com::CapturePreviewCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
    use windows::Win32::System::Com::{STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
    use windows::Win32::UI::Shell::SHCreateMemStream;
    // SAFETY: this runs on the thread of the webview, and the stream lives as long as the handler that reads it.
    unsafe {
        let stream = SHCreateMemStream(None).ok_or_else(windows::core::Error::from_thread)?;
        let from = stream.clone();
        let done = CapturePreviewCompletedHandler::create(Box::new(move |result| {
            result?;
            let mut about = STATSTG::default();
            from.Stat(&raw mut about, STATFLAG_NONAME)?;
            let size = usize::try_from(about.cbSize).unwrap_or(0).min(80 << 20);
            from.Seek(0, STREAM_SEEK_SET, None)?;
            let mut bytes = vec![0u8; size];
            let mut read = 0u32;
            from.Read(
                bytes.as_mut_ptr().cast(),
                u32::try_from(size).unwrap_or(0),
                Some(&raw mut read),
            )
            .ok()?;
            bytes.truncate(read as usize);
            let _ = send.send(bytes);
            Ok(())
        }));
        controller.CoreWebView2()?.CapturePreview(
            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
            &stream,
            &done,
        )
    }
}
#[cfg(not(windows))]
#[tauri::command]
pub(crate) async fn extension_capture(_app: AppHandle) -> Res<String> {
    Err("Taking a picture of the page only works on Windows".into())
}
