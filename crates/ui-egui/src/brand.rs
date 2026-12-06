//! The VectorCraft brand mark: the app icon (the engraved dragon, `assets/app-icon/`, see its
//! README). The PNG carries the icon's rounded corners; it is decoded once and shared by the app
//! bar's `Picture` and the About box, which upload and mipmap it themselves.

use std::sync::{Arc, OnceLock};

use egui::{Color32, ColorImage};

/// 128 px: sharp at 44 pt on a 2× display.
const ICON_PNG: &[u8] = include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.vectorcraft.png");

/// Identity supplied by an embedding application. The host owns its assets and
/// attribution; upstream contributor credits remain available in About.
#[derive(Clone, Copy, Debug)]
pub struct Branding {
    pub name: &'static str,
    pub icon_png: &'static [u8],
    pub attribution: &'static str,
}

pub(crate) fn name(branding: Option<&Branding>) -> &'static str {
    branding.map_or_else(crate::os_window::name, |brand| brand.name)
}

/// Keep the translated wording while substituting the embedding app's identity.
pub(crate) fn label(branding: Option<&Branding>, translated: &str) -> String {
    branding.map_or_else(|| translated.to_owned(), |brand| translated.replace("VectorCraft", brand.name))
}

/// The key a `Picture` stores the brand mark's texture under.
pub(crate) const BRAND_KEY: u64 = 0x5643_4252_414e_4421;

/// Each static host asset has its own Picture texture in a shared egui context.
pub(crate) fn picture_key(branding: Option<&Branding>) -> u64 {
    branding.map_or(BRAND_KEY, |brand| egui::Id::unique((BRAND_KEY, brand.icon_png.as_ptr(), brand.icon_png.len())).value())
}

/// The icon's pixels (one transparent pixel if it couldn't be decoded, which a test rules out).
fn decode(bytes: &[u8]) -> ColorImage {
    match craft_image_codecs::decode_as(craft_image_codecs::Format::Png, bytes) {
        Ok(img) => ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img.to_rgba8()),
        Err(_) => ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// The brand mark's image, decoded on first use.
pub(crate) fn image(branding: Option<&Branding>) -> Arc<ColorImage> {
    if let Some(brand) = branding {
        return Arc::new(decode(brand.icon_png));
    }
    static IMAGE: OnceLock<Arc<ColorImage>> = OnceLock::new();
    IMAGE.get_or_init(|| Arc::new(decode(ICON_PNG))).clone()
}

/// The shared About dialog draws SVG marks. Its icon renderer accepts paths and shapes,
/// so represent the host's PNG as a thumbnail of coloured rectangles.
pub(crate) fn about_mark(brand: &Branding) -> Option<craft::ui::patterns::form_dialogs::AboutImage> {
    use craft::ui::patterns::form_dialogs::AboutImage;
    use std::{fmt::Write, sync::Mutex};

    // AboutImage takes a static asset. Keep one thumbnail for each distinct static host PNG
    // over the process lifetime, including when several windows share it.
    type Asset = &'static [u8];
    static MARKS: Mutex<Vec<(Asset, Asset)>> = Mutex::new(Vec::new());
    let mut marks = MARKS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, svg)) = marks.iter().find(|(png, _)| std::ptr::eq(*png, brand.icon_png)) {
        return Some(AboutImage::svg(brand.name, svg));
    }
    let png = craft_image_codecs::decode_as(craft_image_codecs::Format::Png, brand.icon_png).ok()?;
    let rgba = image::RgbaImage::from_raw(png.width(), png.height(), png.to_rgba8())?;
    let thumb = image::DynamicImage::ImageRgba8(rgba).thumbnail(64, 64).into_rgba8();
    let mut svg =
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" shape-rendering="crispEdges">"#, thumb.width(), thumb.height());
    for (x, y, pixel) in thumb.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        if a > 0 {
            write!(svg, r##"<rect x="{x}" y="{y}" width="1" height="1" fill="#{r:02x}{g:02x}{b:02x}" opacity="{:.3}"/>"##, f32::from(a) / 255.0)
                .ok()?;
        }
    }
    svg.push_str("</svg>");
    let svg: &'static [u8] = Box::leak(svg.into_bytes().into_boxed_slice());
    marks.push((brand.icon_png, svg));
    Some(AboutImage::svg(brand.name, svg))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A broken or replaced asset falls back to one transparent pixel, and the bar and About lose
    /// their mark.
    #[test]
    fn the_icon_is_not_the_transparent_fallback() {
        let img = image(None);
        let [w, h] = img.size;
        assert!(w > 1 && h > 1, "{:?}", img.size);
        let centre = img.pixels[(h / 2) * w + w / 2].a();
        assert_eq!(centre, 255, "the centre is opaque");
        assert!(img.pixels[0].a() < centre, "the rounded corner is more transparent than the centre");
    }

    #[test]
    fn host_identity_changes_title_and_uses_a_separate_cached_icon() {
        let brand = Branding { name: "Embedded Editor", icon_png: b"invalid PNG", attribution: "Independent adaptation" };
        let app = crate::VectorcraftApp::new(vectorcraft_engine::Session::new(), crate::Services { branding: Some(brand), ..Default::default() });
        assert_eq!(crate::chrome::window_title(&app), "Embedded Editor");
        assert_eq!(image(Some(&brand)).size, [1, 1]);
        assert_ne!(picture_key(Some(&brand)), picture_key(None));
        assert_eq!(picture_key(Some(&brand)), picture_key(app.services.branding.as_ref()));
        assert_eq!(name(None), crate::os_window::name());
    }

    #[test]
    fn host_labels_preserve_the_translated_wording() {
        let brand = Branding { name: "Embedded Editor", icon_png: b"", attribution: "Independent adaptation" };
        assert_eq!(label(None, "Welcome to VectorCraft"), "Welcome to VectorCraft");
        assert_eq!(label(Some(&brand), "Welcome to VectorCraft"), "Welcome to Embedded Editor");
        assert_eq!(label(Some(&brand), "关于 VectorCraft"), "关于 Embedded Editor");
    }

    #[test]
    fn about_can_draw_the_mark_from_a_hosts_png() {
        let brand = Branding { name: "Embedded Editor", icon_png: ICON_PNG, attribution: "" };
        let mark = about_mark(&brand).unwrap();
        let tree = craft::ui::primitives::svg_tree::parse(mark.svg).unwrap();
        assert!(!tree.root().children().is_empty());
        assert_eq!(mark.label.as_str(), brand.name);
        assert!(std::ptr::eq(mark.svg, about_mark(&brand).unwrap().svg));
        assert!(about_mark(&Branding { icon_png: b"invalid PNG", ..brand }).is_none());
    }
}
