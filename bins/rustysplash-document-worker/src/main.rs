//! One supervised process per document. Only the private pipe carries input
//! and output. No file argument, persistent cache or diagnostic text channel.

use std::process::ExitCode;

use splash_chat::document::wire::{
    Failure, Limits, MAX_CHARACTERS, MAX_MEMORY_BYTES, MAX_PAGE_PIXELS, MAX_PAGES, MAX_PDF_BYTES,
    MAX_RENDERED_BYTES, Page, enter_raster, enter_text, guard_pages, receive, respond,
};
use xberg_native_pdf::PdfDocument;
use xberg_native_pdf::rendering::render_png_page_with_budget;

fn main() -> ExitCode {
    // The handshake checks the sandbox and installs process limits before
    // accepting source bytes. Never invoke Xberg on a failed handshake.
    let Ok((pdf, limits)) = receive() else {
        return ExitCode::FAILURE;
    };
    match respond(render(pdf, limits)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn render(pdf: Vec<u8>, limits: Limits) -> Result<Vec<Page>, Failure> {
    if pdf.len() > MAX_PDF_BYTES {
        return Err(Failure::Limit);
    }
    let document = PdfDocument::from_bytes(pdf).map_err(|_| Failure::Invalid)?;
    if !document.is_authenticated() {
        return Err(Failure::Invalid);
    }
    let count = document.page_count().map_err(|_| Failure::Invalid)?;
    guard_pages(count, limits.pages.min(MAX_PAGES))?;
    // Selectable text can be independent of visible ink. Retain that layer
    // for extraction and let the renderer honor the actual paint operators.
    document.set_keep_white_text(true);
    let mut characters = limits.characters.min(MAX_CHARACTERS);
    let mut rendered = limits.rendered.min(MAX_RENDERED_BYTES);
    let mut pages = Vec::with_capacity(count);
    for index in 0..count {
        let raster = Raster::plan(&document, index)?;
        enter_text(index)?;
        let extracted = document.extract_text(index).map_err(|_| Failure::Invalid)?;
        characters = characters
            .checked_sub(extracted.chars().count())
            .ok_or(Failure::Limit)?;
        let text = format!("PDF page {}:\n{}\n", index + 1, extracted.trim());
        let png = raster.render(&document, index)?;
        document.release_page_caches();
        document.release_form_stream_cache();

        let page = Page { text, png };
        rendered = rendered
            .checked_sub(page.rendered_bytes())
            .ok_or(Failure::Limit)?;
        pages.push(page);
    }
    Ok(pages)
}

struct Raster {
    dpi: u32,
    width: u32,
    height: u32,
}

impl Raster {
    fn plan(document: &PdfDocument, index: usize) -> Result<Self, Failure> {
        // Reject missing page bounds before Xberg can substitute Letter.
        document.get_page_media_box(index).map_err(|_| Failure::Invalid)?;
        let info = document.get_page_info(index).map_err(|_| Failure::Invalid)?;
        let area = info.media_box;
        // Match Xberg's full-page MediaBox normalization in f32, including
        // rounding at non-zero origins and the quarter-turn axis swap.
        let mut width = (area.x + area.width) - area.x;
        let mut height = (area.y + area.height) - area.y;
        if matches!(info.rotation.rem_euclid(360), 90 | 270) {
            std::mem::swap(&mut width, &mut height);
        }
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(Failure::Invalid);
        }
        if width.max(height) / width.min(height) > 200.0 {
            return Err(Failure::Limit);
        }
        let w = f64::from(width);
        let h = f64::from(height);
        let mut scale = (MAX_PAGE_PIXELS as f64 / w / h).sqrt().min(2.0);
        while (w * scale).ceil() * (h * scale).ceil() > MAX_PAGE_PIXELS as f64 {
            scale *= 0.99;
        }

        // The budgeted renderer takes whole DPI. Round down, then use its
        // own f32 ceiling rule to admit the canvas before allocation.
        let dpi = (scale * 72.0).floor() as u32;
        let actual = dpi as f32 / 72.0;
        let width = (width * actual).ceil() as u32;
        let height = (height * actual).ceil() as u32;
        if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PAGE_PIXELS as u64 {
            return Err(Failure::Limit);
        }
        Ok(Self { dpi, width, height })
    }

    fn render(&self, document: &PdfDocument, index: usize) -> Result<Vec<u8>, Failure> {
        // Source bytes and earlier page results remain resident. The parent
        // independently enforces the total process budget and wall deadline.
        const WORKSPACE: usize = MAX_MEMORY_BYTES - MAX_PDF_BYTES - MAX_RENDERED_BYTES;
        enter_raster(index)?;
        let image = render_png_page_with_budget(document, index, self.dpi, WORKSPACE)
            .map_err(|_| Failure::Invalid)?;
        if image.width != self.width || image.height != self.height || image.data.is_empty() {
            return Err(Failure::Invalid);
        }
        Ok(image.data)
    }
}
