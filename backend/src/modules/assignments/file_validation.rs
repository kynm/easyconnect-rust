use crate::error::{AppError, AppResult};
use image::{ImageFormat, ImageReader, Limits};
use std::io::{Cursor, Read};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub(super) const MIB: usize = 1024 * 1024;

fn invalid_file() -> AppError {
    AppError::Validation("Định dạng hoặc nội dung tệp không được hỗ trợ.".into())
}

pub(super) fn validate(name: &str, data: &[u8]) -> AppResult<(&'static str, String)> {
    let extension = safe_extension(name)?;
    let mime = match extension.as_str() {
        "pdf" if data.starts_with(b"%PDF-") => "application/pdf",
        "png" if data.starts_with(b"\x89PNG\r\n\x1a\n") => {
            validate_image(data, ImageFormat::Png)?;
            "image/png"
        }
        "jpg" | "jpeg" if data.starts_with(b"\xff\xd8\xff") => {
            validate_image(data, ImageFormat::Jpeg)?;
            "image/jpeg"
        }
        "webp" if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") => {
            validate_image(data, ImageFormat::WebP)?;
            "image/webp"
        }
        "docx" | "xlsx" | "pptx" | "zip" if data.starts_with(b"PK\x03\x04") => {
            let (mime, root) = match extension.as_str() {
                "docx" => (
                    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                    Some("word/document.xml"),
                ),
                "xlsx" => (
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                    Some("xl/workbook.xml"),
                ),
                "pptx" => (
                    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
                    Some("ppt/presentation.xml"),
                ),
                _ => ("application/zip", None),
            };
            validate_zip(data, root)?;
            mime
        }
        _ => return Err(invalid_file()),
    };
    inspect_bytes(data, false, extension == "pdf")?;
    Ok((mime, extension))
}

fn safe_extension(name: &str) -> AppResult<String> {
    let lower = name.to_ascii_lowercase();
    if name.is_empty() || name.chars().count() > 255 || name.starts_with('.')
        || name.ends_with(['.', ' ']) || name.contains("..")
        || name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{ff01}'..='\u{ff5e}'))
        || lower.split('.').any(forbidden_segment)
    {
        return Err(invalid_file());
    }
    let stem = lower.split('.').next().unwrap_or_default();
    if matches!(stem, "con" | "prn" | "aux" | "nul")
        || (stem.len() == 4
            && (stem.starts_with("com") || stem.starts_with("lpt"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'))
    {
        return Err(invalid_file());
    }
    lower
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_owned())
        .ok_or_else(invalid_file)
}

fn forbidden_segment(segment: &str) -> bool {
    matches!(
        segment,
        "phtml"
            | "phar"
            | "cgi"
            | "pl"
            | "py"
            | "rb"
            | "sh"
            | "bash"
            | "jsp"
            | "jspx"
            | "asp"
            | "aspx"
            | "shtml"
            | "htpasswd"
            | "exe"
            | "dll"
            | "com"
            | "bat"
            | "cmd"
            | "ps1"
            | "vbs"
            | "htm"
            | "html"
            | "xhtml"
            | "js"
            | "mjs"
            | "svg"
            | "htaccess"
    ) || segment
        .strip_prefix("php")
        .is_some_and(|suffix| suffix.bytes().all(|byte| byte.is_ascii_digit()))
}

fn inspect_bytes(data: &[u8], xml: bool, pdf: bool) -> AppResult<()> {
    if data.starts_with(b"MZ") || data.starts_with(b"\x7fELF") {
        return Err(invalid_file());
    }
    let lower = data.to_ascii_lowercase();
    let contains = |needle: &[u8]| lower.windows(needle.len()).any(|window| window == needle);
    if contains(b"<?php")
        || contains(b"<?=")
        || contains(b"<script")
        || (xml && (contains(b"<!doctype") || contains(b"<!entity")))
        || (pdf && (contains(b"/javascript") || contains(b"/launch") || contains(b"/js")))
    {
        return Err(invalid_file());
    }
    Ok(())
}

fn validate_image(data: &[u8], format: ImageFormat) -> AppResult<()> {
    let read = || ImageReader::with_format(Cursor::new(data), format);
    let (width, height) = read().into_dimensions().map_err(|_| invalid_file())?;
    if width > 8192 || height > 8192 || u64::from(width) * u64::from(height) > 16_000_000 {
        return Err(invalid_file());
    }
    let mut reader = read();
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * MIB as u64);
    reader.limits(limits);
    reader.decode().map_err(|_| invalid_file())?;
    Ok(())
}

fn validate_zip(data: &[u8], root: Option<&str>) -> AppResult<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| invalid_file())?;
    if zip.len() > 2000 || root.is_some_and(|part| !zip.file_names().any(|name| name == part)) {
        return Err(invalid_file());
    }
    if root.is_some() && !zip.file_names().any(|name| name == "[Content_Types].xml") {
        return Err(invalid_file());
    }
    let mut total = 0u64;
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(|_| invalid_file())?;
        let lower = entry.name().to_ascii_lowercase();
        if entry.enclosed_name().is_none()
            || lower.contains(['\\', ':'])
            || lower.chars().any(char::is_control)
            || lower.matches('/').count() > 10
            || (lower.split('/').any(|part| part.starts_with('.'))
                && !(root.is_some() && lower == "_rels/.rels"))
            || lower.ends_with("vbaproject.bin")
            || lower.contains("/embeddings/")
            || lower
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .split('.')
                .any(forbidden_segment)
            || [".zip", ".rar", ".7z", ".docx", ".xlsx", ".pptx"]
                .iter()
                .any(|ext| lower.ends_with(ext))
            || entry.is_symlink()
        {
            return Err(invalid_file());
        }
        const MAX_ENTRY: u64 = 16 * MIB as u64;
        let size = entry.size();
        if size > MAX_ENTRY || size > entry.compressed_size().max(1).saturating_mul(100) {
            return Err(invalid_file());
        }
        if entry.is_file() {
            let mut content = Vec::new();
            entry
                .take(MAX_ENTRY + 1)
                .read_to_end(&mut content)
                .map_err(|_| invalid_file())?;
            total += content.len() as u64;
            if content.len() as u64 != size || total > 100 * MIB as u64 {
                return Err(invalid_file());
            }
            inspect_bytes(&content, true, lower.ends_with(".pdf"))?;
        }
    }
    Ok(())
}

pub(crate) async fn scan_clamav(addr: &str, data: &[u8]) -> AppResult<()> {
    let scan = async {
        let mut stream = tokio::net::TcpStream::connect(addr).await?;
        stream.write_all(b"zINSTREAM\0").await?;
        for chunk in data.chunks(8192) {
            stream.write_u32(chunk.len() as u32).await?;
            stream.write_all(chunk).await?;
        }
        stream.write_u32(0).await?;
        let mut response = Vec::new();
        tokio::io::AsyncBufReadExt::read_until(
            &mut tokio::io::BufReader::new(stream.take(1024)),
            0,
            &mut response,
        )
        .await?;
        Ok::<_, std::io::Error>(response)
    };
    match tokio::time::timeout(Duration::from_secs(6), scan).await {
        Ok(Ok(response)) if response == b"stream: OK\0" => Ok(()),
        Ok(Ok(response))
            if response.starts_with(b"stream: ") && response.ends_with(b" FOUND\0") =>
        {
            Err(invalid_file())
        }
        _ => Err(AppError::ServiceUnavailable(
            "Chưa thể quét an toàn tệp. Vui lòng thử lại.".into(),
        )),
    }
}
