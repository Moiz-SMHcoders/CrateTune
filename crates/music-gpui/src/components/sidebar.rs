//! Left navigation: app title, the browse / library entries from
//! [`crate::pages::NAV`] in the order and selection of Appearance → Layout →
//! Sidebar items (`settings/sidebar_prefs.rs`), the library's playlists under them
//! (`sidebar_playlists.rs`), and Settings at the bottom.
//!
//! Appearance → Layout → Sidebar: **Full** (icons and titles; drag its right
//! edge for the width, 176–360 px), **Icons only** (a 68 px rail with tooltips)
//! or **Expand on hover** (the rail; hovering it slides the full sidebar out over
//! the page). A button in the sidebar's header collapses it to the rail and back
//! (in the rail it shows in the logo's place on hover). Rows, headings and the
//! header are as tall in the rail as in the full sidebar, so nothing moves up or
//! down when the slide hands over to the rail.
//! Switching between the full sidebar and the rail, and the hover panel, slide
//! with an eased width (`anim::Tween`): frames only while it moves (~200 ms, per
//! Settings → Animations), none at rest. The queue panel's left edge drags the
//! same way as the sidebar's. A drag re-renders the shell per mouse move and saves
//! the width once, on release.

use gpui::{
    AnyElement, App, Context, Div, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    MouseMoveEvent, ParentElement as _, Pixels, SharedString, StatefulInteractiveElement as _,
    Styled as _, deferred, div, prelude::FluentBuilder as _, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};

use crate::anim::{Frame, Spec, Tween, ease_out_cubic};
use crate::app::MusicApp;
use crate::components::sidebar_playlists::{SectionInput, SidebarPlaylistsState};
use crate::i18n::{Key, text};
use crate::icons::Lucide;
use crate::m3::{M3Text as _, TypeRole};
use crate::pages::NavItem;
use crate::router::Route;
use crate::settings::SectionId;
use crate::settings::glass_prefs::Surface;
use crate::settings::look_prefs::{QUEUE_WIDTHS, SIDEBAR_WIDTHS, SidebarMode};
use crate::settings::sidebar_prefs::SidebarConfig;
use crate::theme::AppColors;

/// The classic (default) width of the full sidebar.
pub const SIDEBAR_WIDTH: f32 = 216.;
/// The icon rail's width.
pub const RAIL_WIDTH: f32 = 68.;
/// The Material 3 navigation rail's width (M3: 80 dp).
pub const M3_RAIL_WIDTH: f32 = 80.;

/// The rail's width in the style shown.
pub fn rail_width() -> f32 {
    if crate::m3::on() {
        M3_RAIL_WIDTH
    } else {
        RAIL_WIDTH
    }
}
/// The grab area along a panel's edge.
const HANDLE: f32 = 6.;
/// Sliding out / back in.
const EXPAND: Spec = Spec::ms(200, ease_out_cubic);
const COLLAPSE: Spec = Spec::ms(170, ease_out_cubic);

/// Material 3: the slide on the emphasized curve (medium durations), the
/// active indicator's growth (emphasized decelerate), and the cross-fade
/// that replaces the slide with reduced motion.
fn expand_spec() -> Spec {
    if crate::m3::on() {
        crate::m3::motion::spec(crate::m3::motion::MEDIUM2, crate::m3::motion::emphasized)
    } else {
        EXPAND
    }
}

fn collapse_spec() -> Spec {
    if crate::m3::on() {
        crate::m3::motion::spec(crate::m3::motion::MEDIUM1, crate::m3::motion::emphasized)
    } else {
        COLLAPSE
    }
}

fn pill_spec() -> Spec {
    crate::m3::motion::spec(
        crate::m3::motion::MEDIUM1,
        crate::m3::motion::emphasized_decelerate,
    )
}

fn fade_spec() -> Spec {
    crate::m3::motion::spec(crate::m3::motion::SHORT4, crate::m3::motion::emphasized)
}
/// Expand on hover waits this long, so passing over the rail doesn't open it.
const HOVER_DELAY: std::time::Duration = std::time::Duration::from_millis(70);
/// A rail entry's icon sits this much further right than a full one's (it is
/// centred in the rail); the sliding sidebar moves it between the two.
const RAIL_NUDGE: f32 = 6.;

/// Which panel's edge is dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelEdge {
    Sidebar,
    Queue,
}

/// Hover, drag and slide state of the sidebar and the queue panel.
#[derive(Default)]
pub struct Panels {
    /// Expand on hover: the pointer is over the rail / over the expanded panel.
    hover_rail: bool,
    hover_panel: bool,
    /// A drag in progress: the edge, where it started (x) and the width then.
    drag: Option<(PanelEdge, Pixels, f32)>,
    /// The width while dragging (saved on release).
    live: Option<(PanelEdge, f32)>,
    /// The sidebar column's width in the layout (full ↔ rail), and the hover
    /// panel's width over the page; created at the first render.
    column: Option<Tween<f32>>,
    overlay: Option<Tween<f32>>,
    /// The playlists section's rows and "Show all".
    pub(crate) playlists: SidebarPlaylistsState,
    /// A slide started and the root was told (it lays the content's layer out
    /// along the sliding edge over a window material).
    slide_told: bool,
    /// Material 3 with reduced motion: the rail and the full sidebar cross-fade
    /// (1 = full) while the column's width changes at once.
    fade: Option<Tween<f32>>,
    /// Material 3: the active entry's indicator, 0 → 1 when the selection moves
    /// (the rail's pill grows from its centre, the drawer's fades in), and the
    /// entry it belongs to.
    pill: Option<Tween<f32>>,
    pill_key: Option<&'static str>,
    /// The indicator's value this render (set before the entries are built).
    pill_now: f32,
}

impl Panels {
    pub fn resizing(&self) -> bool {
        self.drag.is_some()
    }

    fn expanded(&self) -> bool {
        self.hover_rail || self.hover_panel
    }
}

/// What one render of the sidebar shows (read from the settings once).
struct SidebarView {
    items: SidebarConfig,
    playlists: SectionInput,
}

/// The width a drag from `from` (x) with the panel `start` wide to `x` gives
/// `edge`, in its range.
pub fn dragged_width(edge: PanelEdge, from: f32, start: f32, x: f32) -> f32 {
    let (lo, hi) = match edge {
        PanelEdge::Sidebar => SIDEBAR_WIDTHS,
        PanelEdge::Queue => QUEUE_WIDTHS,
    };
    // The sidebar grows to the right, the queue panel (on the right) to the left.
    let delta = match edge {
        PanelEdge::Sidebar => x - from,
        PanelEdge::Queue => from - x,
    };
    (start + delta).clamp(lo, hi).round()
}

impl MusicApp {
    fn sidebar_mode(&self, cx: &App) -> SidebarMode {
        self.settings.read(cx).settings().effects.sidebar
    }

    /// The sidebar column's width tween (sliding between full and rail).
    pub(crate) fn panels_column(&self) -> Option<&Tween<f32>> {
        self.panels.column.as_ref()
    }

    /// The full sidebar's width (while dragging: the dragged one).
    fn full_sidebar_width(&self, cx: &App) -> f32 {
        match self.panels.live {
            Some((PanelEdge::Sidebar, w)) => w,
            _ => self.settings.read(cx).settings().effects.sidebar_width,
        }
    }

    /// The width the sidebar takes in the window's layout, px.
    pub(crate) fn sidebar_width(&self, cx: &App) -> f32 {
        match self.sidebar_mode(cx) {
            SidebarMode::Full => self.full_sidebar_width(cx),
            SidebarMode::Rail | SidebarMode::Hover => rail_width(),
        }
    }

    /// The queue panel's width, px.
    pub(crate) fn queue_width(&self, cx: &App) -> f32 {
        match self.panels.live {
            Some((PanelEdge::Queue, w)) => w,
            _ => self.settings.read(cx).settings().effects.queue_width,
        }
    }

    /// The grab strip along `edge`'s inner side (an absolute child of the panel).
    pub(crate) fn panel_resize_handle(&self, edge: PanelEdge, cx: &mut Context<Self>) -> Div {
        let width = match edge {
            PanelEdge::Sidebar => self.full_sidebar_width(cx),
            PanelEdge::Queue => self.queue_width(cx),
        };
        let line = cx.theme().ring;
        let dragging = self.panels.drag.is_some_and(|(e, ..)| e == edge);
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(HANDLE))
            .map(|this| match edge {
                PanelEdge::Sidebar => this.right(px(-HANDLE / 2.)),
                PanelEdge::Queue => this.left(px(-HANDLE / 2.)),
            })
            .child(
                div()
                    .id(match edge {
                        PanelEdge::Sidebar => "sidebar-resize",
                        PanelEdge::Queue => "queue-resize",
                    })
                    .size_full()
                    .cursor(gpui::CursorStyle::ResizeLeftRight)
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .w(px(2.))
                            .h_full()
                            .when(dragging, |this| this.bg(line))
                            .when(!dragging, |this| {
                                this.hover(move |s| s.bg(line.opacity(0.6)))
                            }),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.panels.drag = Some((edge, e.position.x, width));
                            this.panels.live = Some((edge, width));
                            cx.notify();
                        }),
                    ),
            )
    }

    /// The pointer moved during a drag (`app.rs` listens on the root).
    pub(crate) fn drag_panel_edge(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some((edge, from, start)) = self.panels.drag else {
            return;
        };
        if e.pressed_button != Some(MouseButton::Left) {
            // Released outside the window.
            self.end_panel_resize(cx);
            return;
        }
        let w = dragged_width(edge, f32::from(from), start, f32::from(e.position.x));
        if self.panels.live != Some((edge, w)) {
            self.panels.live = Some((edge, w));
            cx.notify();
        }
    }

    /// The drag ended: keep the width (one settings save).
    pub(crate) fn end_panel_resize(&mut self, cx: &mut Context<Self>) {
        self.panels.drag = None;
        if let Some((edge, w)) = self.panels.live {
            let (sidebar, queue) = match edge {
                PanelEdge::Sidebar => (Some(w), None),
                PanelEdge::Queue => (None, Some(w)),
            };
            self.settings
                .update(cx, |s, cx| s.set_panel_widths(sidebar, queue, cx));
        }
        self.panels.live = None;
        cx.notify();
    }

    /// `@sidebar-hover`: shows the expanded panel as if the pointer were on
    /// the rail (screenshots, checks).
    pub(crate) fn set_sidebar_hover(&mut self, on: bool, cx: &mut Context<Self>) {
        self.panels.hover_rail = on;
        cx.notify();
    }

    pub(crate) fn render_sidebar(
        &mut self,
        frame: &mut Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mode = self.sidebar_mode(cx);
        let full = self.full_sidebar_width(cx);
        let now = frame.now;
        let view = {
            let sidebar = &self.settings.read(cx).settings().sidebar;
            SidebarView {
                items: sidebar.clone(),
                playlists: SectionInput {
                    config: sidebar.playlists.clone(),
                    signed_in: self.store.account.is_signed_in(),
                },
            }
        };

        // The column in the layout slides between the full width and the rail.
        let target = if mode == SidebarMode::Full {
            full
        } else {
            rail_width()
        };
        let dragging = self.panels.drag.is_some();
        let m3 = crate::m3::on();
        // Material 3 with reduced motion: no slide, a cross-fade.
        let fading = m3 && !crate::m3::motion::moves();
        let column = self.panels.column.get_or_insert_with(|| Tween::new(target));
        if dragging || (fading && column.value(now) != target) {
            // Follows the pointer as it is (reduced motion: changes at once).
            *column = Tween::new(target);
        } else {
            let spec = if target > rail_width() {
                expand_spec()
            } else {
                collapse_spec()
            };
            column.animate_to(target, spec, now);
        }
        let width = frame.get(column);
        let sliding = (width - target).abs() > 0.5;
        let full_now = if mode == SidebarMode::Full { 1. } else { 0. };
        let fade = if fading {
            let fade = self.panels.fade.get_or_insert_with(|| Tween::new(full_now));
            fade.animate_to(full_now, fade_spec(), now);
            frame.get(fade)
        } else {
            self.panels.fade = None;
            full_now
        };
        // Material 3: the active entry's indicator grows / fades in when the
        // selection moves.
        let active_key = {
            let current = self.router.route();
            if matches!(current, Route::Settings { .. }) {
                Some("settings")
            } else {
                view.items
                    .entries()
                    .filter(|(_, shown)| *shown)
                    .find_map(|(item, _)| match item {
                        NavItem::Page { key, route, .. } if route().same_page(current) => {
                            Some(*key)
                        }
                        _ => None,
                    })
            }
        };
        let pill = self.panels.pill.get_or_insert_with(|| Tween::new(1.));
        if m3 && active_key != self.panels.pill_key {
            if self.panels.pill_key.is_some() {
                pill.animate_from(0., 1., pill_spec(), now);
            }
            self.panels.pill_key = active_key;
        }
        self.panels.pill_now = if m3 { frame.get(pill) } else { 1. };
        // Once per slide: the root re-renders and follows the slide's frames itself.
        if sliding != self.panels.slide_told {
            self.panels.slide_told = sliding;
            if sliding {
                cx.notify();
            }
        }
        let shown = if m3 && (sliding || (fade > 0. && fade < 1.)) {
            // Material 3: the rail and the full sidebar cross-fade on the way
            // (their entries differ in height, so a hand-over would jump).
            let (w, l) = if sliding {
                (width, labels(width, full))
            } else {
                (target, fade)
            };
            div()
                .relative()
                .flex_none()
                .h_full()
                .w(px(w))
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .h_full()
                        .opacity(1. - l)
                        .child(self.sidebar_panel(&view, true, rail_width(), 0., "rail-", cx)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .h_full()
                        .opacity(l)
                        .child(self.sidebar_panel(&view, false, full, l, "", cx)),
                )
                .into_any_element()
        } else if sliding {
            // On its way: the full sidebar, clipped, its titles fading.
            div()
                .flex_none()
                .h_full()
                .w(px(width))
                .overflow_hidden()
                .child(self.sidebar_panel(&view, false, full, labels(width, full), "", cx))
                .into_any_element()
        } else if mode == SidebarMode::Full {
            let handle = self.panel_resize_handle(PanelEdge::Sidebar, cx);
            div()
                .relative()
                .flex_none()
                .h_full()
                .child(self.sidebar_panel(&view, false, full, 1., "", cx))
                .child(handle)
                .into_any_element()
        } else {
            div()
                .flex_none()
                .h_full()
                .child(self.sidebar_panel(&view, true, rail_width(), 0., "", cx))
                .into_any_element()
        };
        if mode != SidebarMode::Hover {
            self.panels.overlay = None;
            return shown;
        }

        // Expand on hover: the full sidebar slides out over the page.
        let expanded = self.panels.expanded();
        let overlay = self
            .panels
            .overlay
            .get_or_insert_with(|| Tween::new(rail_width()));
        if expanded {
            overlay.animate_to(full, EXPAND.delayed(HOVER_DELAY), now);
        } else {
            overlay.animate_to(rail_width(), COLLAPSE, now);
        }
        let over = frame.get(overlay);
        let panel = (over > rail_width() + 0.5).then(|| {
            let bg = cx.theme().sidebar;
            let panel = self.sidebar_panel(&view, false, full, labels(over, full), "hover-", cx);
            // Painted after the page, over it.
            deferred(
                div()
                    .id("sidebar-expanded")
                    .absolute()
                    .top_0()
                    .left_0()
                    .h_full()
                    .w(px(over))
                    .overflow_hidden()
                    .bg(bg)
                    .shadow_xl()
                    .occlude()
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        if this.panels.hover_panel != *hovered {
                            this.panels.hover_panel = *hovered;
                            cx.notify();
                        }
                    }))
                    .child(panel),
            )
            .with_priority(1)
        });
        div()
            .id("sidebar-rail")
            .relative()
            .flex_none()
            .h_full()
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if this.panels.hover_rail != *hovered {
                    this.panels.hover_rail = *hovered;
                    cx.notify();
                }
            }))
            .child(shown)
            .children(panel)
            .into_any_element()
    }

    /// Settings → Appearance → Layout → Sidebar, from the sidebar's own button.
    fn set_sidebar(&mut self, mode: SidebarMode, cx: &mut Context<Self>) {
        self.panels.hover_rail = false;
        self.panels.hover_panel = false;
        self.settings
            .update(cx, |s, cx| s.set_sidebar_mode(mode, cx));
    }

    /// The sidebar itself: icons and titles, or icons only (`rail`); `prefix`
    /// keeps element ids apart when both are on screen. `labels` is how visible the
    /// titles are (1 at rest, between 0 and 1 while sliding), which also moves the
    /// icons towards where the rail shows them.
    fn sidebar_panel(
        &mut self,
        view: &SidebarView,
        rail: bool,
        width: f32,
        labels: f32,
        prefix: &'static str,
        cx: &mut Context<Self>,
    ) -> Div {
        let mode = self.sidebar_mode(cx);
        let nudge = if rail { 0. } else { RAIL_NUDGE * (1. - labels) };
        let current = self.router.route().clone();
        let colors = AppColors::get(cx);
        let chrome = self.chrome_bg(Surface::Sidebar, cx);
        let theme = cx.theme();
        let (bg, border, muted, fg, hover, active_bg) = (
            chrome,
            theme.sidebar_border,
            theme.muted_foreground,
            theme.sidebar_foreground,
            theme.list_hover,
            theme.sidebar_accent,
        );

        let m3 = crate::m3::Roles::get(cx).copied();
        let pill_now = self.panels.pill_now;
        let entry =
            |id: SharedString, icon: Lucide, title: Key, route: Route, cx: &mut Context<Self>| {
                let active = route.same_page(&current);
                if let Some(r) = m3 {
                    let on_click = cx.listener(move |this, _, window, cx| {
                        this.navigate_click(route.clone(), window, cx)
                    });
                    let pill = if active { pill_now } else { 1. };
                    return m3_entry(id, icon, title, active, rail, labels, nudge, pill, &r)
                        .on_click(on_click);
                }
                h_flex()
                    .id(id)
                    .px_3()
                    .when(nudge > 0., |this| this.pl(px(12. + nudge)))
                    .py(crate::theme::space(7.))
                    .gap_3()
                    .rounded(crate::theme::radius(8.))
                    .text_sm()
                    .cursor_pointer()
                    .when(rail, |this| this.justify_center())
                    .text_color(if active { fg } else { muted })
                    .when(active, |this| {
                        this.bg(active_bg).font_weight(FontWeight::MEDIUM)
                    })
                    .when(!active, |this| {
                        this.hover(move |s| s.bg(hover).text_color(fg))
                    })
                    .child(
                        div()
                            .text_color(if active { colors.accent } else { muted })
                            .child(Icon::new(icon).small()),
                    )
                    // One line in the row's remaining width: GPUI wraps / truncates
                    // by summing unshaped per-character widths, which overestimates
                    // Devanagari; in a box exactly as wide as the shaped text a final
                    // vowel sign would wrap or be cut off.
                    .when(!rail, |this| {
                        this.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .when(labels < 1., |d| d.opacity(labels))
                                .child(text(title)),
                        )
                    })
                    .when(rail, |this| {
                        // As tall as a row with its title, so the rows don't move
                        // when the sliding sidebar turns into the rail.
                        this.child(strut()).tooltip(move |window, cx| {
                            gpui_component::tooltip::Tooltip::new(text(title)).build(window, cx)
                        })
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.navigate_click(route.clone(), window, cx)
                    }))
            };
        // The rail shows a thin divider instead of the group's name, in a box as
        // tall as the name's, so nothing moves up or down while the sidebar slides.
        let group_label = |label: Key| {
            let shown = if rail { 0. } else { labels };
            div()
                .relative()
                .px_3()
                .pt_4()
                .pb_1()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                // Material 3: the drawer's section headline (title small).
                .when(m3.is_some(), |this| {
                    this.px_4().m3_text(TypeRole::TitleSmall)
                })
                .text_color(muted.opacity(shown))
                .truncate()
                .child(text(label))
                .when(shown < 1., |this| {
                    this.child(
                        div()
                            .absolute()
                            .left_3()
                            .right_3()
                            .bottom(px(10.))
                            .h(px(1.))
                            .bg(border.opacity(1. - shown)),
                    )
                })
        };

        // Home stays in the sidebar too, also with the custom top bar's Home button.
        // A heading shows only when an entry follows it before the next one.
        let entries: Vec<&NavItem> = view
            .items
            .entries()
            .filter(|(_, shown)| *shown)
            .map(|(item, _)| item)
            .collect();
        let mut list = v_flex().gap_0p5();
        for (i, item) in entries.iter().enumerate() {
            match item {
                NavItem::Group { title, .. } => {
                    let heads_something = entries[i + 1..]
                        .iter()
                        .take_while(|next| matches!(next, NavItem::Page { .. }))
                        .next()
                        .is_some();
                    if heads_something {
                        list = list.child(group_label(*title));
                    }
                }
                NavItem::Page {
                    key,
                    title,
                    icon,
                    route,
                } => {
                    list = list.child(entry(
                        SharedString::from(format!("{prefix}nav-{key}")),
                        *icon,
                        *title,
                        route(),
                        cx,
                    ))
                }
            }
        }
        // The library's playlists, under a heading like the groups' (its "+" sits
        // over the heading's box, so the box is as tall in the rail).
        let playlists =
            self.render_sidebar_playlists(&view.playlists, rail, labels, nudge, prefix, cx);
        if let Some(playlists) = playlists {
            let new_playlist = (!rail).then(|| {
                div()
                    .absolute()
                    .right_1()
                    .bottom(px(2.))
                    .when(labels < 1., |d| d.opacity(labels))
                    .child(
                        Button::new(SharedString::from(format!("{prefix}sidebar-new-playlist")))
                            .ghost()
                            .xsmall()
                            .icon(Icon::new(Lucide::Plus))
                            .tooltip(t!("library.new_playlist"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_tracks_to_playlist(Vec::new(), window, cx)
                            })),
                    )
            });
            list = list
                .child(
                    group_label(k!("sidebar.playlists.heading"))
                        .id(SharedString::from(format!("{prefix}sidebar-pl-heading")))
                        .children(new_playlist),
                )
                .child(playlists);
        }

        v_flex()
            .w(px(width))
            .flex_none()
            .h_full()
            .bg(bg)
            .border_r_1()
            .border_color(border)
            .px_2()
            .py_3()
            .child(
                h_flex()
                    .px_3()
                    .pb_2()
                    .gap_2()
                    .when(rail, |this| this.px_0().justify_center())
                    .map(|this| {
                        if rail && mode == SidebarMode::Rail {
                            // The rail's expand button takes the logo's place on hover
                            // (a row of its own would push the entries down from where
                            // the full sidebar has them).
                            this.child(
                                div()
                                    .relative()
                                    .group("sidebar-rail-head")
                                    .child(
                                        div()
                                            .group_hover("sidebar-rail-head", |s| s.opacity(0.))
                                            .child(crate::logo::logo(26.)),
                                    )
                                    .child(
                                        h_flex()
                                            .absolute()
                                            .inset_0()
                                            .justify_center()
                                            .opacity(0.)
                                            .group_hover("sidebar-rail-head", |s| s.opacity(1.))
                                            .child(self.sidebar_toggle(mode, prefix, 1., cx)),
                                    ),
                            )
                            .child(strut().text_lg())
                        } else if rail {
                            this.child(crate::logo::logo(26.)).child(strut().text_lg())
                        } else {
                            this.child(crate::logo::logo(26.))
                        }
                    })
                    .when(!rail, |this| {
                        this.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .when(labels < 1., |d| d.opacity(labels))
                                .child(crate::identity::APP_NAME),
                        )
                        .child(self.sidebar_toggle(mode, prefix, labels, cx))
                    }),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}sidebar-scroll")))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(list),
            )
            .child(
                div()
                    .pt_2()
                    .when(m3.is_none(), |this| this.border_t_1().border_color(border))
                    .child(entry(
                        SharedString::from(format!("{prefix}nav-settings")),
                        Lucide::Settings,
                        k!("nav.settings"),
                        Route::Settings {
                            section: match &current {
                                Route::Settings { section } => *section,
                                _ => SectionId::default(),
                            },
                        },
                        cx,
                    )),
            )
    }
}

impl MusicApp {
    /// The header's button: collapse the full sidebar to the rail, expand the rail,
    /// or keep the hover panel open (Appearance → Layout → Sidebar).
    fn sidebar_toggle(
        &mut self,
        mode: SidebarMode,
        prefix: &'static str,
        labels: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (icon, tip, next) = match mode {
            SidebarMode::Full => (
                Lucide::PanelLeftClose,
                t!("sidebar.collapse"),
                SidebarMode::Rail,
            ),
            SidebarMode::Rail => (
                Lucide::PanelLeftOpen,
                t!("sidebar.expand"),
                SidebarMode::Full,
            ),
            SidebarMode::Hover => (
                Lucide::PanelLeftOpen,
                t!("sidebar.keep_open"),
                SidebarMode::Full,
            ),
        };
        div()
            .flex_none()
            .when(labels < 1., |d| d.opacity(labels))
            .child(
                Button::new(SharedString::from(format!("{prefix}sidebar-toggle")))
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(icon))
                    .tooltip(tip)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_sidebar(next, cx))),
            )
    }
}

/// A Material 3 navigation entry: the drawer's (full sidebar) 48 px row with a
/// full-pill active indicator on the secondary container, or the rail's 56 × 32
/// pill behind the icon with the label under it; hover and press are 8 % / 10 %
/// state layers of the content colour.
#[allow(clippy::too_many_arguments)]
fn m3_entry(
    id: SharedString,
    icon: Lucide,
    title: Key,
    active: bool,
    rail: bool,
    labels: f32,
    nudge: f32,
    pill: f32,
    r: &crate::m3::Roles,
) -> gpui::Stateful<Div> {
    use crate::m3::{HOVER, PRESSED};
    // The indicator's entrance: the rail's pill grows from its centre (fades
    // with reduced motion), the drawer's fades in.
    let grows = rail && crate::m3::motion::moves();
    let (indicator, content) = if active {
        (
            r.secondary_container.opacity(if grows { 1. } else { pill }),
            r.on_secondary_container,
        )
    } else {
        (r.secondary_container.opacity(0.), r.on_surface_variant)
    };
    let hover = r.on_surface.opacity(HOVER);
    let pressed = r.on_surface.opacity(PRESSED);
    if rail {
        let group = SharedString::from(format!("{id}-group"));
        return v_flex()
            .id(id)
            .group(group.clone())
            .w_full()
            .py(crate::theme::space(4.))
            .gap_1()
            .items_center()
            .cursor_pointer()
            .child(
                h_flex()
                    .id("indicator")
                    .w(px(if grows { 56. * pill } else { 56. }))
                    .h(px(32.))
                    .flex_none()
                    .justify_center()
                    .rounded_full()
                    .bg(indicator)
                    .text_color(content)
                    .when(!active, |this| {
                        this.group_hover(group.clone(), move |s| s.bg(hover))
                    })
                    .active(move |s| {
                        s.bg(if active {
                            crate::m3::Roles::layer(indicator, content, PRESSED)
                        } else {
                            pressed
                        })
                    })
                    .child(Icon::new(icon).size(px(20.))),
            )
            .child(
                div()
                    .w_full()
                    .px_1()
                    .text_center()
                    .truncate()
                    .m3_text(TypeRole::LabelMedium)
                    .when(active, |this| this.font_weight(FontWeight::SEMIBOLD))
                    .text_color(if active {
                        r.on_surface
                    } else {
                        r.on_surface_variant
                    })
                    .child(text(title)),
            );
    }
    h_flex()
        .id(id)
        .h(crate::theme::space(48.))
        .px_4()
        .when(nudge > 0., |this| this.pl(px(16. + nudge)))
        .gap_3()
        .rounded_full()
        .cursor_pointer()
        .bg(indicator)
        .text_color(content)
        .m3_text(TypeRole::LabelLarge)
        .when(!active, |this| this.hover(move |s| s.bg(hover)))
        .active(move |s| {
            s.bg(if active {
                crate::m3::Roles::layer(indicator, content, PRESSED)
            } else {
                pressed
            })
        })
        .child(Icon::new(icon).size(px(20.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .when(labels < 1., |d| d.opacity(labels))
                .child(text(title)),
        )
}

/// An empty, zero-width line of text: gives a row without its title (the rail)
/// the title's line height.
fn strut() -> Div {
    div().w_0().overflow_hidden().child("\u{200B}")
}

/// How visible the titles are at `width` (0 at the rail, 1 at `full`).
fn labels(width: f32, full: f32) -> f32 {
    ((width - rail_width()) / (full - rail_width()).max(1.)).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_fade_with_the_width() {
        assert_eq!(labels(RAIL_WIDTH, SIDEBAR_WIDTH), 0.);
        assert_eq!(labels(SIDEBAR_WIDTH, SIDEBAR_WIDTH), 1.);
        let mid = labels((RAIL_WIDTH + SIDEBAR_WIDTH) / 2., SIDEBAR_WIDTH);
        assert!((mid - 0.5).abs() < 1e-4);
        assert_eq!(labels(40., SIDEBAR_WIDTH), 0.);
    }

    #[test]
    fn dragging_stays_in_range() {
        assert_eq!(dragged_width(PanelEdge::Sidebar, 200., 216., 250.), 266.);
        assert_eq!(
            dragged_width(PanelEdge::Sidebar, 200., 216., 0.),
            SIDEBAR_WIDTHS.0
        );
        assert_eq!(
            dragged_width(PanelEdge::Sidebar, 200., 216., 900.),
            SIDEBAR_WIDTHS.1
        );
        // The queue panel sits on the right: moving left widens it.
        assert_eq!(dragged_width(PanelEdge::Queue, 900., 340., 860.), 380.);
        assert_eq!(
            dragged_width(PanelEdge::Queue, 900., 340., 2000.),
            QUEUE_WIDTHS.0
        );
        assert!((SIDEBAR_WIDTHS.0..=SIDEBAR_WIDTHS.1).contains(&SIDEBAR_WIDTH));
    }
}
