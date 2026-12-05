//! The app's switch: gpui-component's in the CrateTune style, the Material 3
//! switch in that style (the same builder, so call sites don't care).
//!
//! M3 switch (spec): a 52 × 32 track, full pill. Off: the highest surface
//! container with a 2 px outline border and a 16 px thumb in the outline colour;
//! on: the primary track and a 24 px thumb in on-primary. Hover lays an 8 % state
//! layer of the thumb's colour over the track; disabled is 38 % opaque. `small()`
//! draws it at 40 × 24 (thumbs 12 / 18), for dense rows.
//!
//! Motion (M3): pressed, the thumb grows to 28 px (22 small); a toggle moves
//! and grows it (16 → 24) and cross-fades the colours over 250 ms on the
//! emphasized curve. The state is a tween kept per switch (`use_keyed_state`)
//! that asks for frames only while it runs. Reduced motion: the thumb jumps,
//! the colours fade; off (or `MUSIC_NO_TRANSITIONS`): instant.

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::text::Text;
use gpui_component::{Disableable, Sizable, Size, h_flex};

type Handler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    small: bool,
    label: Option<Text>,
    on_click: Option<Handler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            small: false,
            label: None,
            on_click: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn label(mut self, label: impl Into<Text>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called with the requested value (controlled, as gpui-component's).
    pub fn on_click(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl Sizable for Switch {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.small = matches!(size.into(), Size::XSmall | Size::Small);
        self
    }
}

impl Disableable for Switch {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A switch's toggle animation: the value it was last drawn with and the
/// tween from off (0) to on (1).
struct Motion {
    checked: bool,
    t: crate::anim::Tween<f32>,
}

/// The thumb's diameter while pressed.
fn pressed_size(small: bool) -> f32 {
    if small { 22. } else { 28. }
}

/// Track width / height and the thumb's off / on diameter.
fn metrics(small: bool) -> (f32, f32, f32, f32) {
    if small {
        (40., 24., 12., 18.)
    } else {
        (52., 32., 16., 24.)
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(r) = crate::m3::Roles::get(cx).copied() else {
            let mut s = gpui_component::switch::Switch::new(self.id)
                .checked(self.checked)
                .disabled(self.disabled);
            if self.small {
                s = s.small();
            }
            if let Some(label) = self.label {
                s = s.label(label);
            }
            if let Some(f) = self.on_click {
                s = s.on_click(move |v, w, cx| f(v, w, cx));
            }
            return s.into_any_element();
        };
        let (w, h, off, on) = metrics(self.small);
        let checked = self.checked;
        let target = if checked { 1. } else { 0. };
        let now = std::time::Instant::now();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| Motion {
            checked,
            t: crate::anim::Tween::new(target),
        });
        let p = state.update(cx, |m, _| {
            if m.checked != checked {
                m.checked = checked;
                m.t.animate_to(
                    target,
                    crate::m3::motion::spec(
                        crate::m3::motion::MEDIUM1,
                        crate::m3::motion::emphasized,
                    ),
                    now,
                );
            }
            if m.t.is_running(now) {
                window.request_animation_frame();
            }
            m.t.value(now)
        });
        // Reduced motion: the colours fade, the thumb doesn't travel.
        let travel = if crate::m3::motion::moves() {
            p
        } else {
            target
        };
        // In RGB (a grey's hue would swing through others in HSL).
        let mix = |a: gpui::Hsla, b: gpui::Hsla| -> gpui::Hsla {
            use gpui::Interpolate as _;
            gpui::Rgba::interpolate(a.into(), b.into(), p).into()
        };
        let (track, border, thumb) = (
            mix(r.surface_container_highest, r.primary),
            mix(r.outline, r.primary),
            mix(r.outline, r.on_primary),
        );
        let size = off + (on - off) * travel;
        let hover = crate::m3::Roles::layer(track, thumb, crate::m3::HOVER);
        let inset = (h - size) / 2.;
        let x = inset + (w - size - 2. * inset) * travel;
        let pressed = pressed_size(self.small);
        let center = x + size / 2.;
        let group = gpui::SharedString::from(format!("m3-switch-{:?}", self.id));
        let disabled = self.disabled;
        let handler = self.on_click.filter(|_| !disabled);
        h_flex()
            .id(self.id)
            .group(group.clone())
            .gap_2()
            .items_center()
            .when(disabled, |this| this.opacity(0.38))
            .when(!disabled, |this| this.cursor_pointer())
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(px(w))
                    .h(px(h))
                    .rounded_full()
                    .bg(track)
                    .border_2()
                    .border_color(border)
                    .when(!disabled, |this| this.hover(move |s| s.bg(hover)))
                    .child(
                        div()
                            .id("thumb")
                            .absolute()
                            // Inside the 2 px border.
                            .left(px(x - 2.))
                            .top(px(inset - 2.))
                            .size(px(size))
                            .rounded_full()
                            .bg(thumb)
                            .when(!disabled, |this| {
                                this.group_active(group.clone(), move |s| {
                                    s.left(px(center - pressed / 2. - 2.))
                                        .top(px((h - pressed) / 2. - 2.))
                                        .size(px(pressed))
                                })
                            }),
                    ),
            )
            .children(self.label)
            .when_some(handler, |this, f| {
                this.on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    f(&!checked, window, cx)
                })
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::metrics;

    #[test]
    fn thumbs_fit_the_track() {
        for small in [false, true] {
            let (w, h, off, on) = metrics(small);
            assert!(off < on && on < h && h < w);
        }
        assert_eq!(metrics(false), (52., 32., 16., 24.));
    }
}
