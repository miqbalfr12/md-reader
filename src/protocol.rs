use crate::app_state::normalize_display_path;
use crate::folder;
use crate::markdown;
use percent_encoding::{AsciiSet, CONTROLS, percent_decode_str, utf8_percent_encode};
use std::borrow::Cow;
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use wry::http::{HeaderValue, Request, Response, StatusCode};

const QUERY_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'&')
    .add(b'+')
    .add(b'=')
    .add(b'?');

mod vendor_fonts {
    include!(concat!(env!("OUT_DIR"), "/vendor_fonts.rs"));
}

const INDEX_HTML: &str = include_str!("../assets/ui/index.html");
const APP_CSS: &str = include_str!("../assets/ui/app.css");
const APP_JS: &str = include_str!("../assets/ui/app.js");

const KATEX_CSS: &str = include_str!("../assets/vendor/katex/katex.min.css");
const KATEX_JS: &str = include_str!("../assets/vendor/katex/katex.min.js");
const MERMAID_JS: &str = include_str!("../assets/vendor/mermaid/mermaid.min.js");

pub fn handle_protocol(
    request: Request<Vec<u8>>,
    allowed_images: &Arc<RwLock<HashSet<PathBuf>>>,
    allowed_pdfs: &Arc<RwLock<HashSet<PathBuf>>>,
    allowed_media: &Arc<RwLock<HashSet<PathBuf>>>,
) -> Response<Cow<'static, [u8]>> {
    let uri = request.uri();
    let path = uri.path();

    match path {
        "/" | "/index.html" => text_response(
            StatusCode::OK,
            "text/html; charset=utf-8",
            INDEX_HTML.as_bytes(),
        ),
        "/app.css" => text_response(
            StatusCode::OK,
            "text/css; charset=utf-8",
            APP_CSS.as_bytes(),
        ),
        "/app.js" => text_response(
            StatusCode::OK,
            "application/javascript; charset=utf-8",
            APP_JS.as_bytes(),
        ),
        "/syntax.css" => text_response(
            StatusCode::OK,
            "text/css; charset=utf-8",
            markdown::syntax_css().as_bytes(),
        ),
        "/vendor/katex/katex.min.css" => {
            cached_response("text/css; charset=utf-8", KATEX_CSS.as_bytes())
        }
        "/vendor/katex/katex.min.js" => {
            cached_response("application/javascript; charset=utf-8", KATEX_JS.as_bytes())
        }
        "/vendor/mermaid/mermaid.min.js" => cached_response(
            "application/javascript; charset=utf-8",
            MERMAID_JS.as_bytes(),
        ),
        p if p.starts_with("/vendor/katex/fonts/") => {
            let font_name = p.trim_start_matches("/vendor/katex/fonts/");
            if let Some(bytes) = vendor_fonts::get_katex_font(font_name) {
                cached_response("font/woff2", bytes)
            } else {
                not_found()
            }
        }
        "/__local" => serve_local_image(uri.query(), allowed_images),
        "/__pdf" => serve_local_pdf(request.headers().get("range"), uri.query(), allowed_pdfs),
        "/__media" => serve_local_media(request.headers().get("range"), uri.query(), allowed_media),
        _ => not_found(),
    }
}

fn serve_local_image(
    query: Option<&str>,
    allowed_images: &Arc<RwLock<HashSet<PathBuf>>>,
) -> Response<Cow<'static, [u8]>> {
    let Some(raw_path) = extract_query_param(query, "path") else {
        return status_response(StatusCode::BAD_REQUEST, b"Missing path");
    };

    let decoded = percent_decode_str(&raw_path)
        .decode_utf8_lossy()
        .into_owned();
    let requested = PathBuf::from(&decoded);
    let Ok(canonical) = fs::canonicalize(&requested) else {
        return not_found();
    };
    let normalized = normalize_display_path(&canonical);

    let is_allowed = allowed_images
        .read()
        .map(|set| set.contains(&normalized))
        .unwrap_or(false);

    if !is_allowed {
        return status_response(StatusCode::FORBIDDEN, b"Image path not allowed");
    }

    let Ok(bytes) = fs::read(&normalized) else {
        return not_found();
    };

    let mime = image_mime_for_path(&normalized);
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", mime)
        .header("X-Content-Type-Options", "nosniff")
        .header("Cache-Control", "no-cache")
        .body(Cow::Owned(bytes))
        .unwrap()
}

pub fn build_local_pdf_url(path: &Path, cache_tag: u64, fragment: Option<&str>) -> String {
    let encoded = utf8_percent_encode(&path.to_string_lossy(), QUERY_ENCODE_SET).to_string();
    let mut url = format!("http://app.localhost/__pdf?path={encoded}&v={cache_tag}");
    if let Some(frag) = fragment {
        let cleaned: String = frag
            .trim()
            .trim_start_matches('#')
            .chars()
            .filter(|c| !matches!(c, '\r' | '\n' | '\0'))
            .collect();
        if !cleaned.is_empty() {
            url.push('#');
            url.push_str(&cleaned);
        }
    }
    url
}

const MAX_MEDIA_CHUNK: u64 = 8 * 1024 * 1024;

pub fn build_local_media_url(path: &Path, cache_tag: u64, fragment: Option<&str>) -> String {
    let encoded = utf8_percent_encode(&path.to_string_lossy(), QUERY_ENCODE_SET).to_string();
    let mut url = format!("http://app.localhost/__media?path={encoded}&v={cache_tag}");
    if let Some(frag) = fragment {
        let cleaned: String = frag
            .trim()
            .trim_start_matches('#')
            .chars()
            .filter(|c| !matches!(c, '\r' | '\n' | '\0'))
            .collect();
        if !cleaned.is_empty() {
            url.push('#');
            url.push_str(&cleaned);
        }
    }
    url
}

#[derive(Debug, PartialEq, Eq)]
enum ByteRangeParse {
    None,
    Satisfiable(u64, u64),
    Unsatisfiable,
}

fn parse_single_byte_range(header_val: Option<&HeaderValue>, total_len: u64) -> ByteRangeParse {
    let Some(val) = header_val.and_then(|v| v.to_str().ok()) else {
        return ByteRangeParse::None;
    };
    let Some(spec) = val.trim().strip_prefix("bytes=") else {
        return ByteRangeParse::None;
    };
    if spec.contains(',') {
        return ByteRangeParse::None;
    }
    let Some((start_str, end_str)) = spec.trim().split_once('-') else {
        return ByteRangeParse::None;
    };
    if total_len == 0 {
        return ByteRangeParse::Unsatisfiable;
    }

    if start_str.is_empty() {
        let Ok(suffix) = end_str.parse::<u64>() else {
            return ByteRangeParse::None;
        };
        if suffix == 0 {
            return ByteRangeParse::Unsatisfiable;
        }
        let start = total_len.saturating_sub(suffix);
        return ByteRangeParse::Satisfiable(start, total_len - 1);
    }

    let Ok(start) = start_str.parse::<u64>() else {
        return ByteRangeParse::None;
    };
    if start >= total_len {
        return ByteRangeParse::Unsatisfiable;
    }

    let end = if end_str.is_empty() {
        total_len - 1
    } else {
        let Ok(parsed_end) = end_str.parse::<u64>() else {
            return ByteRangeParse::None;
        };
        if parsed_end < start {
            return ByteRangeParse::Unsatisfiable;
        }
        parsed_end.min(total_len - 1)
    };

    ByteRangeParse::Satisfiable(start, end)
}

fn serve_local_pdf(
    range_header: Option<&HeaderValue>,
    query: Option<&str>,
    allowed_pdfs: &Arc<RwLock<HashSet<PathBuf>>>,
) -> Response<Cow<'static, [u8]>> {
    let Some(raw_path) = extract_query_param(query, "path") else {
        return status_response(StatusCode::BAD_REQUEST, b"Missing path");
    };

    let decoded = percent_decode_str(&raw_path)
        .decode_utf8_lossy()
        .into_owned();
    let requested = PathBuf::from(&decoded);
    let Ok(canonical) = fs::canonicalize(&requested) else {
        return not_found();
    };
    let normalized = normalize_display_path(&canonical);

    let is_allowed = folder::is_pdf_file(&normalized)
        && allowed_pdfs
            .read()
            .map(|set| set.contains(&normalized))
            .unwrap_or(false);

    if !is_allowed {
        return status_response(StatusCode::FORBIDDEN, b"PDF path not allowed");
    }

    let Ok(mut file) = fs::File::open(&normalized) else {
        return not_found();
    };
    let Ok(meta) = file.metadata() else {
        return not_found();
    };
    let total_len = meta.len();

    match parse_single_byte_range(range_header, total_len) {
        ByteRangeParse::Unsatisfiable => Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header("Content-Range", format!("bytes */{total_len}"))
            .header("X-Content-Type-Options", "nosniff")
            .body(Cow::Borrowed(&b"Range not satisfiable"[..]))
            .unwrap(),
        ByteRangeParse::Satisfiable(start, end) => {
            let chunk_len = (end - start + 1) as usize;
            let mut buf = vec![0u8; chunk_len];
            if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut buf).is_err() {
                return status_response(StatusCode::INTERNAL_SERVER_ERROR, b"Failed to read PDF");
            }
            Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header("Content-Type", "application/pdf")
                .header("Accept-Ranges", "bytes")
                .header("Content-Range", format!("bytes {start}-{end}/{total_len}"))
                .header("Content-Length", chunk_len.to_string())
                .header("X-Content-Type-Options", "nosniff")
                .header("Cache-Control", "no-store")
                .body(Cow::Owned(buf))
                .unwrap()
        }
        ByteRangeParse::None => {
            let mut bytes = Vec::with_capacity(total_len as usize);
            if file.read_to_end(&mut bytes).is_err() {
                return status_response(StatusCode::INTERNAL_SERVER_ERROR, b"Failed to read PDF");
            }
            Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", "application/pdf")
                .header("Accept-Ranges", "bytes")
                .header("Content-Length", bytes.len().to_string())
                .header("X-Content-Type-Options", "nosniff")
                .header("Cache-Control", "no-store")
                .body(Cow::Owned(bytes))
                .unwrap()
        }
    }
}

fn serve_local_media(
    range_header: Option<&HeaderValue>,
    query: Option<&str>,
    allowed_media: &Arc<RwLock<HashSet<PathBuf>>>,
) -> Response<Cow<'static, [u8]>> {
    let Some(raw_path) = extract_query_param(query, "path") else {
        return status_response(StatusCode::BAD_REQUEST, b"Missing path");
    };

    let decoded = percent_decode_str(&raw_path)
        .decode_utf8_lossy()
        .into_owned();
    let requested = PathBuf::from(&decoded);
    let Ok(canonical) = fs::canonicalize(&requested) else {
        return not_found();
    };
    let normalized = normalize_display_path(&canonical);

    let is_allowed = folder::is_media_file(&normalized)
        && allowed_media
            .read()
            .map(|set| set.contains(&normalized))
            .unwrap_or(false);

    if !is_allowed {
        return status_response(StatusCode::FORBIDDEN, b"Media path not allowed");
    }

    let Ok(mut file) = fs::File::open(&normalized) else {
        return not_found();
    };
    let Ok(meta) = file.metadata() else {
        return not_found();
    };
    let total_len = meta.len();
    let mime = media_mime_for_path(&normalized);

    match parse_single_byte_range(range_header, total_len) {
        ByteRangeParse::Unsatisfiable => Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header("Content-Range", format!("bytes */{total_len}"))
            .header("X-Content-Type-Options", "nosniff")
            .body(Cow::Borrowed(&b"Range not satisfiable"[..]))
            .unwrap(),
        ByteRangeParse::Satisfiable(start, raw_end) => {
            let end = raw_end.min(start.saturating_add(MAX_MEDIA_CHUNK - 1));
            let chunk_len = (end - start + 1) as usize;
            let mut buf = vec![0u8; chunk_len];
            if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut buf).is_err() {
                return status_response(StatusCode::INTERNAL_SERVER_ERROR, b"Failed to read media");
            }
            Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header("Content-Type", mime)
                .header("Accept-Ranges", "bytes")
                .header("Content-Range", format!("bytes {start}-{end}/{total_len}"))
                .header("Content-Length", chunk_len.to_string())
                .header("X-Content-Type-Options", "nosniff")
                .header("Cache-Control", "no-store")
                .body(Cow::Owned(buf))
                .unwrap()
        }
        ByteRangeParse::None => {
            let mut bytes = Vec::with_capacity(total_len as usize);
            if file.read_to_end(&mut bytes).is_err() {
                return status_response(StatusCode::INTERNAL_SERVER_ERROR, b"Failed to read media");
            }
            Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", mime)
                .header("Accept-Ranges", "bytes")
                .header("Content-Length", bytes.len().to_string())
                .header("X-Content-Type-Options", "nosniff")
                .header("Cache-Control", "no-store")
                .body(Cow::Owned(bytes))
                .unwrap()
        }
    }
}

pub fn media_mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());
    match ext.as_deref() {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        Some("ico") => "image/x-icon",
        Some("avif") => "image/avif",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("ogg") => "audio/ogg",
        Some("m4a") => "audio/mp4",
        Some("aac") => "audio/aac",
        Some("flac") => "audio/flac",
        Some("opus") => "audio/opus",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mkv") => "video/x-matroska",
        Some("mov") => "video/quicktime",
        _ => "application/octet-stream",
    }
}

pub fn extract_query_param(query: Option<&str>, key: &str) -> Option<String> {
    let q = query?;
    for pair in q.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == key
        {
            return Some(v.to_string());
        }
    }
    None
}

pub fn image_mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());
    match ext.as_deref() {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        Some("ico") => "image/x-icon",
        Some("avif") => "image/avif",
        _ => "application/octet-stream",
    }
}

fn text_response(
    status: StatusCode,
    mime: &'static str,
    body: &'static [u8],
) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .header("X-Content-Type-Options", "nosniff")
        .body(Cow::Borrowed(body))
        .unwrap()
}

fn cached_response(mime: &'static str, body: &'static [u8]) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", mime)
        .header("Cache-Control", "public, max-age=31536000, immutable")
        .header("X-Content-Type-Options", "nosniff")
        .body(Cow::Borrowed(body))
        .unwrap()
}

fn status_response(status: StatusCode, msg: &'static [u8]) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(Cow::Borrowed(msg))
        .unwrap()
}

fn not_found() -> Response<Cow<'static, [u8]>> {
    status_response(StatusCode::NOT_FOUND, b"Not found")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unallowlisted_local_image() {
        let temp_img = std::env::temp_dir().join("md_reader_proto_secret.png");
        fs::write(&temp_img, b"fake-png").unwrap();

        let allowed = Arc::new(RwLock::new(HashSet::new()));
        let q = format!(
            "path={}",
            percent_encoding::utf8_percent_encode(
                &temp_img.to_string_lossy(),
                percent_encoding::NON_ALPHANUMERIC
            )
        );
        let resp = serve_local_image(Some(&q), &allowed);
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        let _ = fs::remove_file(&temp_img);
    }

    #[test]
    fn serves_allowlisted_local_image() {
        let temp_img = std::env::temp_dir().join("md_reader_proto_ok.png");
        fs::write(&temp_img, b"fake-png-bytes").unwrap();
        let canon = normalize_display_path(&fs::canonicalize(&temp_img).unwrap());

        let mut set = HashSet::new();
        set.insert(canon.clone());
        let allowed = Arc::new(RwLock::new(set));

        let q = format!(
            "path={}",
            percent_encoding::utf8_percent_encode(
                &canon.to_string_lossy(),
                percent_encoding::NON_ALPHANUMERIC
            )
        );
        let resp = serve_local_image(Some(&q), &allowed);
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(resp.headers().get("Content-Type").unwrap(), "image/png");
        assert_eq!(resp.body().as_ref(), b"fake-png-bytes");

        let _ = fs::remove_file(&temp_img);
    }

    #[test]
    fn detects_image_mimes() {
        assert_eq!(image_mime_for_path(Path::new("a.svg")), "image/svg+xml");
        assert_eq!(image_mime_for_path(Path::new("a.JPG")), "image/jpeg");
        assert_eq!(image_mime_for_path(Path::new("a.webp")), "image/webp");
    }

    #[test]
    fn rejects_unallowlisted_local_pdf() {
        let temp_pdf = std::env::temp_dir().join("md_reader_proto_secret.pdf");
        fs::write(&temp_pdf, b"%PDF-1.4\nsecret").unwrap();

        let allowed = Arc::new(RwLock::new(HashSet::new()));
        let q = format!(
            "path={}",
            utf8_percent_encode(&temp_pdf.to_string_lossy(), QUERY_ENCODE_SET)
        );
        let resp = serve_local_pdf(None, Some(&q), &allowed);
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        let _ = fs::remove_file(&temp_pdf);
    }

    #[test]
    fn serves_allowlisted_local_pdf_full_and_range() {
        let temp_pdf = std::env::temp_dir().join("md_reader_proto_ok.pdf");
        fs::write(&temp_pdf, b"%PDF-1.4\nhello-world").unwrap();
        let canon = normalize_display_path(&fs::canonicalize(&temp_pdf).unwrap());

        let mut set = HashSet::new();
        set.insert(canon.clone());
        let allowed = Arc::new(RwLock::new(set));

        let q = format!(
            "path={}",
            utf8_percent_encode(&canon.to_string_lossy(), QUERY_ENCODE_SET)
        );
        let full = serve_local_pdf(None, Some(&q), &allowed);
        assert_eq!(full.status(), StatusCode::OK);
        assert_eq!(
            full.headers().get("Content-Type").unwrap(),
            "application/pdf"
        );
        assert_eq!(full.body().as_ref(), b"%PDF-1.4\nhello-world");

        let range_hdr = HeaderValue::from_static("bytes=0-7");
        let partial = serve_local_pdf(Some(&range_hdr), Some(&q), &allowed);
        assert_eq!(partial.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            partial.headers().get("Content-Range").unwrap(),
            "bytes 0-7/20"
        );
        assert_eq!(partial.body().as_ref(), b"%PDF-1.4");

        let bad_range = HeaderValue::from_static("bytes=100-200");
        let unsatisfiable = serve_local_pdf(Some(&bad_range), Some(&q), &allowed);
        assert_eq!(unsatisfiable.status(), StatusCode::RANGE_NOT_SATISFIABLE);

        let _ = fs::remove_file(&temp_pdf);
    }

    #[test]
    fn builds_local_pdf_url_with_and_without_fragment() {
        let p = Path::new(r"C:\docs\Materi #1.pdf");
        let u1 = build_local_pdf_url(p, 7, None);
        assert!(u1.starts_with("http://app.localhost/__pdf?path="));
        assert!(u1.ends_with("&v=7"));
        assert!(!u1.contains("Materi #1"));

        let u2 = build_local_pdf_url(p, 8, Some("#page=5"));
        assert!(u2.ends_with("&v=8#page=5"));

        let u3 = build_local_pdf_url(p, 9, Some("page=12\r\n"));
        assert!(u3.ends_with("&v=9#page=12"));
    }

    #[test]
    fn rejects_unallowlisted_local_media() {
        let temp_media = std::env::temp_dir().join("md_reader_proto_secret.mp3");
        fs::write(&temp_media, b"ID3-secret").unwrap();

        let allowed = Arc::new(RwLock::new(HashSet::new()));
        let q = format!(
            "path={}",
            utf8_percent_encode(&temp_media.to_string_lossy(), QUERY_ENCODE_SET)
        );
        let resp = serve_local_media(None, Some(&q), &allowed);
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        let _ = fs::remove_file(&temp_media);
    }

    #[test]
    fn serves_allowlisted_local_media_full_and_range() {
        let temp_media = std::env::temp_dir().join("md_reader_proto_ok.mp4");
        fs::write(&temp_media, b"0123456789abcdef").unwrap();
        let canon = normalize_display_path(&fs::canonicalize(&temp_media).unwrap());

        let mut set = HashSet::new();
        set.insert(canon.clone());
        let allowed = Arc::new(RwLock::new(set));

        let q = format!(
            "path={}",
            utf8_percent_encode(&canon.to_string_lossy(), QUERY_ENCODE_SET)
        );
        let full = serve_local_media(None, Some(&q), &allowed);
        assert_eq!(full.status(), StatusCode::OK);
        assert_eq!(full.headers().get("Content-Type").unwrap(), "video/mp4");
        assert_eq!(full.body().as_ref(), b"0123456789abcdef");

        let range_hdr = HeaderValue::from_static("bytes=4-9");
        let partial = serve_local_media(Some(&range_hdr), Some(&q), &allowed);
        assert_eq!(partial.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            partial.headers().get("Content-Range").unwrap(),
            "bytes 4-9/16"
        );
        assert_eq!(partial.body().as_ref(), b"456789");

        let bad_range = HeaderValue::from_static("bytes=100-200");
        let unsatisfiable = serve_local_media(Some(&bad_range), Some(&q), &allowed);
        assert_eq!(unsatisfiable.status(), StatusCode::RANGE_NOT_SATISFIABLE);

        let _ = fs::remove_file(&temp_media);
    }

    #[test]
    fn detects_media_mimes_and_builds_media_url() {
        assert_eq!(media_mime_for_path(Path::new("a.mp3")), "audio/mpeg");
        assert_eq!(media_mime_for_path(Path::new("a.opus")), "audio/opus");
        assert_eq!(media_mime_for_path(Path::new("a.mkv")), "video/x-matroska");
        assert_eq!(media_mime_for_path(Path::new("a.mov")), "video/quicktime");
        assert_eq!(media_mime_for_path(Path::new("a.svg")), "image/svg+xml");

        let p = Path::new(r"C:\media\clip #1.mp4");
        let u = build_local_media_url(p, 3, Some("#t=12"));
        assert!(u.starts_with("http://app.localhost/__media?path="));
        assert!(u.ends_with("&v=3#t=12"));
    }
}
