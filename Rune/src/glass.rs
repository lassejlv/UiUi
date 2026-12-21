use rune::compose::{Compositor, DeviceKey, Frame};
use rune::render::{EffectPhase, KIND_EFFECT};
use rune::{Color, El, el};
use rune_fx::{Fx, FxFrame, FxOptions, FxRenderer, FxSlot, LensParams, Shape, rgb};
use rune_gpu::TextureFormat;

const LENS: u32 = 1;
const PAIR: u32 = 2;

pub fn glass_pair(width: f32, height: f32, radius: f32, dark: bool, spacing: f32, gap: f32) -> El {
    let tint = if dark { Color::BLACK } else { Color::WHITE };
    el().size(width * 2.0 + gap, height)
        .radius(radius)
        .effect(PAIR)
        .effect_backdrop(true)
        .effect_bleed(18.0)
        .effect_data([gap, spacing, u8::from(dark) as f32, 0.0])
        .effect_fallback(tint.alpha(0.5))
}

pub fn lens(width: f32, height: f32, radius: f32, dark: bool, frost: f32, veil: f32) -> El {
    let tint = if dark { Color::BLACK } else { Color::WHITE };
    let rim = if frost < 0.1 { 0.24 } else { 0.10 };
    el().size(width, height)
        .radius(radius)
        .effect(LENS)
        .effect_backdrop(true)
        .effect_bleed(18.0)
        .effect_data([frost, veil, u8::from(dark) as f32, 0.0])
        .effect_fallback(tint.alpha((veil + 0.18).min(1.0)))
        .effect_fallback_border(0.7, Color::WHITE.alpha(0.6))
        .child(
            el().size(width, height)
                .absolute(0.0, 0.0)
                .radius(radius)
                .border(
                    0.55,
                    if dark {
                        Color::WHITE.alpha(0.10)
                    } else {
                        Color::BLACK.alpha(rim)
                    },
                ),
        )
}

fn optics([frost, veil, dark, _]: [f32; 4], radius: f32) -> LensParams {
    let lifted = frost < 0.1;
    LensParams {
        frost: if dark > 0.5 { frost } else { frost * 0.20 },
        veil: if dark > 0.5 || lifted {
            veil
        } else {
            (veil * 1.3).min(0.95)
        },
        tint: rgb(if dark > 0.5 { 0x121215 } else { 0xffffff }),
        bevel: if lifted { radius * 0.48 } else { 3.0 },
        depth: if lifted { radius * 0.25 } else { 1.5 },
        dispersion: if lifted { 0.08 } else { 0.015 },
        magnification: if lifted { 0.91 } else { 1.0 },
        shadow: if lifted { 0.10 } else { 0.015 },
        rim: if lifted { 0.15 } else { 0.25 },
        ..Default::default()
    }
}

struct Pipeline {
    device: DeviceKey,
    format: TextureFormat,
    renderer: FxRenderer,
}

#[derive(Default)]
pub struct GlassCompositor {
    pipeline: Option<Pipeline>,
}

impl<S: 'static> Compositor<S> for GlassCompositor {
    fn release_gpu(&mut self) {
        self.pipeline = None;
    }

    fn render(&mut self, frame: &mut Frame<'_, S>) {
        let mut indices = Vec::new();
        let mut layers = Vec::new();
        let mut slots = Vec::new();
        let paint = frame.rt.paint_buffers_mut();
        for (index, item) in paint.instances.iter().enumerate() {
            if item.params[1] != KIND_EFFECT {
                continue;
            }
            let scale = item.params[3];
            let [x, y, w, h] = item.rect.map(|v| v / scale);
            let radius = item.radii[0].abs() / scale;
            let (shape, params) = match paint.marks.get(index).copied().unwrap_or_default() & 0xff {
                LENS => (Shape::rounded(x, y, w, h, radius), optics(item.uv, radius)),
                PAIR => {
                    let [gap, spacing, dark, _] = item.uv;
                    let width = (w - gap) / 2.0;
                    let params = LensParams {
                        second: Some(Shape::rounded(x + width + gap, y, width, h, radius)),
                        union_k: (spacing * 2.0).max(0.01),
                        ..optics([0.6, 0.4, dark, 0.0], radius)
                    };
                    (Shape::rounded(x, y, width, h, radius), params)
                }
                _ => continue,
            };
            indices.push(index as u32);
            layers.push(Fx::lens(params).on(shape));
            slots.push(FxSlot::default().scale(scale).clip(item.clip, item.fade));
        }
        if layers.is_empty() {
            frame.draw_ui();
            return;
        }
        let device = frame.device_key();
        let format = frame.format;
        if self
            .pipeline
            .as_ref()
            .is_some_and(|p| p.device != device || p.format != format)
        {
            self.pipeline = None;
        }
        let pipeline = self.pipeline.get_or_insert_with(|| Pipeline {
            device,
            format,
            renderer: FxRenderer::with_pipeline_cache(
                frame.device,
                format,
                FxOptions { dither: true },
                frame.pipeline_cache().as_ref(),
            ),
        });
        let fx = &mut pipeline.renderer;
        fx.add_format(frame.device, frame.ui.layer_format());
        fx.set_srgb_blend(frame.srgb_blend());
        fx.prepare_with_encoder(
            frame.device,
            frame.queue,
            frame.encoder,
            &FxFrame {
                viewport: [frame.size.0, frame.size.1],
                scale: 1.0,
                layers: &layers,
                backdrop: None,
                sources: &[],
            },
            &slots,
        );
        let clear = frame.rt.clear_color();
        frame.prepare_ui();
        frame
            .ui
            .draw_with_backdrop(frame.encoder, frame.target, clear, &mut |phase, site| {
                let Ok(slot) = indices.binary_search(&site.index) else {
                    return;
                };
                match phase {
                    EffectPhase::Backdrop(encoder) => {
                        if let Some(backdrop) = site.backdrop {
                            fx.blur_backdrop(frame.device, frame.queue, encoder, backdrop, slot);
                        }
                    }
                    EffectPhase::Draw(pass) => {
                        fx.draw_layer_in(pass, site.format, site.origin, slot)
                    }
                }
            });
    }
}
