use crate::app_state::{MarginPreset, Orientation, PaperSize, PrintPresets, PrintScale};
use crate::events::AppEvent;
use std::path::Path;
use tao::event_loop::EventLoopProxy;

#[cfg(target_os = "windows")]
pub fn export_to_pdf(
    webview: &wry::WebView,
    output_path: &Path,
    doc_title: &str,
    presets: &PrintPresets,
    proxy: EventLoopProxy<AppEvent>,
) {
    use std::os::windows::ffi::OsStrExt;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PRINT_ORIENTATION_LANDSCAPE, COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT,
        ICoreWebView2_7, ICoreWebView2Environment6, ICoreWebView2PrintSettings,
    };
    use webview2_com::PrintToPdfCompletedHandler;
    use windows::core::{Interface, PCWSTR};
    use wry::WebViewExtWindows;

    let path_owned = output_path.to_path_buf();

    let result: Result<(), String> = (|| {
        let core_wv = webview.webview();
        let wv_7: ICoreWebView2_7 = core_wv
            .cast()
            .map_err(|e| format!("WebView2 PrintToPdf interface unavailable: {e}"))?;

        let env = webview.environment();
        let env_6: ICoreWebView2Environment6 = env
            .cast()
            .map_err(|e| format!("WebView2 PrintSettings interface unavailable: {e}"))?;

        let settings: ICoreWebView2PrintSettings = unsafe {
            env_6
                .CreatePrintSettings()
                .map_err(|e| format!("Failed to create PrintSettings: {e}"))?
        };

        let (portrait_w_in, portrait_h_in) = match presets.paper_size {
            PaperSize::A4 => (210.0 / 25.4, 297.0 / 25.4),
            PaperSize::Letter => (8.5, 11.0),
            PaperSize::Legal => (8.5, 14.0),
        };

        let (page_w, page_h, orientation) = match presets.orientation {
            Orientation::Portrait => (
                portrait_w_in,
                portrait_h_in,
                COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT,
            ),
            Orientation::Landscape => (
                portrait_h_in,
                portrait_w_in,
                COREWEBVIEW2_PRINT_ORIENTATION_LANDSCAPE,
            ),
        };

        let side_margin_mm = match presets.margin_preset {
            MarginPreset::Normal => 18.0,
            MarginPreset::Narrow => 10.0,
            MarginPreset::Wide => 25.0,
            MarginPreset::Minimal => 6.0,
        };
        let vertical_margin_mm = if presets.show_header_footer && side_margin_mm < 12.5 {
            12.5
        } else {
            side_margin_mm
        };

        let side_margin_in = side_margin_mm / 25.4;
        let vertical_margin_in = vertical_margin_mm / 25.4;

        let scale = match presets.scale {
            PrintScale::Pct100 => 1.0,
            PrintScale::Pct90 => 0.9,
            PrintScale::Pct80 => 0.8,
            PrintScale::Fit => 0.85,
        };

        let wide_path: Vec<u16> = output_path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let wide_title: Vec<u16> = doc_title.encode_utf16().chain(std::iter::once(0)).collect();
        let wide_footer: Vec<u16> = " ".encode_utf16().chain(std::iter::once(0)).collect();

        unsafe {
            settings
                .SetOrientation(orientation)
                .map_err(|e| format!("SetOrientation failed: {e}"))?;
            settings
                .SetPageWidth(page_w)
                .map_err(|e| format!("SetPageWidth failed: {e}"))?;
            settings
                .SetPageHeight(page_h)
                .map_err(|e| format!("SetPageHeight failed: {e}"))?;
            settings
                .SetMarginTop(vertical_margin_in)
                .map_err(|e| format!("SetMarginTop failed: {e}"))?;
            settings
                .SetMarginBottom(vertical_margin_in)
                .map_err(|e| format!("SetMarginBottom failed: {e}"))?;
            settings
                .SetMarginLeft(side_margin_in)
                .map_err(|e| format!("SetMarginLeft failed: {e}"))?;
            settings
                .SetMarginRight(side_margin_in)
                .map_err(|e| format!("SetMarginRight failed: {e}"))?;
            settings
                .SetScaleFactor(scale)
                .map_err(|e| format!("SetScaleFactor failed: {e}"))?;
            settings
                .SetShouldPrintBackgrounds(true)
                .map_err(|e| format!("SetShouldPrintBackgrounds failed: {e}"))?;
            settings
                .SetShouldPrintHeaderAndFooter(presets.show_header_footer)
                .map_err(|e| format!("SetShouldPrintHeaderAndFooter failed: {e}"))?;

            if presets.show_header_footer {
                settings
                    .SetHeaderTitle(PCWSTR(wide_title.as_ptr()))
                    .map_err(|e| format!("SetHeaderTitle failed: {e}"))?;
                settings
                    .SetFooterUri(PCWSTR(wide_footer.as_ptr()))
                    .map_err(|e| format!("SetFooterUri failed: {e}"))?;
            }

            let proxy_cb = proxy.clone();
            let path_cb = path_owned.clone();
            let handler = PrintToPdfCompletedHandler::create(Box::new(move |hr, is_successful| {
                let (ok, error) = if hr.is_ok() && is_successful {
                    (true, None)
                } else {
                    (
                        false,
                        Some(format!(
                            "PrintToPdf failed (HRESULT: {:?}, success: {})",
                            hr, is_successful
                        )),
                    )
                };
                let _ = proxy_cb.send_event(AppEvent::PdfExportFinished {
                    ok,
                    output_path: path_cb.clone(),
                    error,
                });
                Ok(())
            }));

            wv_7.PrintToPdf(PCWSTR(wide_path.as_ptr()), &settings, &handler)
                .map_err(|e| format!("PrintToPdf call failed: {e}"))?;
        }

        Ok(())
    })();

    if let Err(err) = result {
        let _ = proxy.send_event(AppEvent::PdfExportFinished {
            ok: false,
            output_path: path_owned,
            error: Some(err),
        });
    }
}

#[cfg(not(target_os = "windows"))]
pub fn export_to_pdf(
    _webview: &wry::WebView,
    output_path: &Path,
    _doc_title: &str,
    _presets: &PrintPresets,
    proxy: EventLoopProxy<AppEvent>,
) {
    let _ = proxy.send_event(AppEvent::PdfExportFinished {
        ok: false,
        output_path: output_path.to_path_buf(),
        error: Some("Direct WebView2 PrintToPdf is only supported on Windows.".to_string()),
    });
}
