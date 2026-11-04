//! The VectorCraft brand mark: the app icon (the engraved dragon, `assets/app-icon/`, see its
//! README). The PNG carries the icon's rounded corners; it is decoded once per context into a
//! mipmapped texture, so it stays crisp from the 18 pt app-bar mark to the About box.

use egui::{Color32, Context, Id, Rect, TextureHandle, TextureOptions, Ui, pos2};

/// 128 px: sharp at 44 pt on a 2× display, and the mipmaps keep 22 pt clean.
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
    branding.map_or("VectorCraft", |brand| brand.name)
}

/// Keep the translated wording while substituting the embedding app's identity.
pub(crate) fn label(branding: Option<&Branding>, translated: &str) -> String {
    branding.map_or_else(|| translated.to_owned(), |brand| translated.replace("VectorCraft", brand.name))
}

/// The icon's pixels (one transparent pixel if it couldn't be decoded, which a test rules out).
fn decode(icon: &[u8]) -> egui::ColorImage {
    match image::load_from_memory_with_format(icon, image::ImageFormat::Png) {
        Ok(img) => {
            let img = img.to_rgba8();
            egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
        }
        Err(_) => egui::ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// The icon texture, uploaded on first use and kept in the context.
fn texture(ctx: &Context, branding: Option<&Branding>) -> TextureHandle {
    let icon = branding.map_or(ICON_PNG, |brand| brand.icon_png);
    // Static host assets have stable addresses. Separate cache entries prevent
    // one embedded app from reusing another app's icon in the same context.
    let id = Id::unique(("vectorcraft-brand-mark", icon.as_ptr(), icon.len()));
    if let Some(tex) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return tex;
    }
    let options = TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
    let tex = ctx.load_texture("vectorcraft-brand-mark", decode(icon), options);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

/// Paint the mark into `r` (square).
pub fn paint_mark(ui: &Ui, r: Rect, branding: Option<&Branding>) {
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().image(texture(ui.ctx(), branding).id(), r, uv, Color32::WHITE);
}

/// The mark's texture id (tests: find the painted marks among the shapes).
#[cfg(test)]
pub fn texture_id(ctx: &Context, branding: Option<&Branding>) -> egui::TextureId {
    texture(ctx, branding).id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VectorcraftApp;

    #[test]
    fn the_icon_decodes_to_a_rounded_128_px_tile() {
        let img = decode(ICON_PNG);
        assert_eq!(img.size, [128, 128]);
        // Rounded corners: the corner pixel is transparent, the centre opaque.
        assert_eq!(img.pixels[0].a(), 0);
        assert_eq!(img.pixels[64 * 128 + 64].a(), 255);
    }

    #[test]
    fn the_app_bar_paints_the_icon_from_one_cached_texture() {
        let ctx = Context::default();
        crate::theme::install_fonts(&ctx);
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        // The system title bar hides the in-app mark (the OS draws its own icon), so paint the
        // app-drawn bar here.
        app.custom_titlebar = true;
        let mut frame = || {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| crate::chrome::app_bar(&mut app, ui));
            let uploads = out.textures_delta.set.values().flat_map(|d| d.iter()).filter(|d| d.image.size() == [128, 128]).count();
            out.textures_delta.clear();
            let marks: Vec<Rect> = out
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    egui::Shape::Mesh(m) if m.texture_id == texture(&ctx, None).id() => Some(m.calc_bounds()),
                    _ => None,
                })
                .collect();
            (uploads, marks)
        };
        let (uploads, marks) = frame();
        assert_eq!(uploads, 1);
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].size(), egui::vec2(18.0, 18.0));
        // Later frames reuse the texture.
        let (uploads, marks) = frame();
        assert_eq!((uploads, marks.len()), (0, 1));
    }

    #[test]
    fn host_identity_changes_title_and_uses_a_separate_cached_icon() {
        let brand = Branding { name: "Embedded Editor", icon_png: b"invalid PNG", attribution: "Independent adaptation" };
        let app = VectorcraftApp::new(vectorcraft_engine::Session::new(), crate::Services { branding: Some(brand), ..Default::default() });
        assert_eq!(crate::chrome::window_title(&app), "Embedded Editor");
        let ctx = Context::default();
        let host = texture(&ctx, Some(&brand));
        assert_eq!(host.size(), [1, 1]);
        assert_ne!(host.id(), texture(&ctx, None).id());
        assert_eq!(host.id(), texture(&ctx, Some(&brand)).id());
        assert_eq!(name(None), "VectorCraft");
    }

    #[test]
    fn host_labels_preserve_the_translated_wording() {
        let brand = Branding { name: "Embedded Editor", icon_png: b"", attribution: "Independent adaptation" };
        assert_eq!(label(None, "Welcome to VectorCraft"), "Welcome to VectorCraft");
        assert_eq!(label(Some(&brand), "Welcome to VectorCraft"), "Welcome to Embedded Editor");
        assert_eq!(label(Some(&brand), "关于 VectorCraft"), "关于 Embedded Editor");
    }
}
