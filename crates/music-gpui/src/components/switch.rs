//! The app's switch: gpui-component's in the CrateTune style, the Material 3
//! switch in that style (the same builder, so call sites don't care).
//!
//! M3 switch (spec): a 52 × 32 track, full pill. Off: the highest surface
//! container with a 2 px outline border and a 16 px thumb in the outline colour;
//! on: the primary track and a 24 px thumb in on-primary. Hover lays an 8 % state
//! layer of the thumb's colour over the track; disabled is 38 % opaque. `small()`
//! draws it at 40 × 24 (thumbs 12 / 18), for dense rows.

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

/// Track width / height and the thumb's off / on diameter.
fn metrics(small: bool) -> (f32, f32, f32, f32) {
    if small {
        (40., 24., 12., 18.)
    } else {
        (52., 32., 16., 24.)
    }
}

impl RenderOnce for Switch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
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
        let (track, border, thumb, size) = if checked {
            (r.primary, r.primary, r.on_primary, on)
        } else {
            (r.surface_container_highest, r.outline, r.outline, off)
        };
        let hover = crate::m3::Roles::layer(track, thumb, crate::m3::HOVER);
        let inset = (h - size) / 2.;
        let x = if checked { w - size - inset } else { inset };
        let disabled = self.disabled;
        let handler = self.on_click.filter(|_| !disabled);
        h_flex()
            .id(self.id)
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
                            .absolute()
                            // Inside the 2 px border.
                            .left(px(x - 2.))
                            .top(px(inset - 2.))
                            .size(px(size))
                            .rounded_full()
                            .bg(thumb),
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
