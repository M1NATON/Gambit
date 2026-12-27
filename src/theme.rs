use gpui_kit::{
    component::{Theme, ThemeMode},
    *,
};
fn color(n: u32) -> Hsla {
    rgb(n).into()
}
pub fn init(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |t| {
        #[cfg(windows)]
        {
            t.font_family = "Segoe UI Variable Text".into();
        }
        t.font_size = px(16.);
        t.radius = px(10.);
        t.radius_lg = px(14.);
        t.background = color(0x14171e);
        t.foreground = color(0xf1f4fa);
        t.group_box = color(0x202530);
        t.muted = color(0x2b313e);
        t.muted_foreground = color(0xa6b1c5);
        t.border = color(0x343b49);
        t.primary = color(0xffcd70);
        t.primary_foreground = color(0x231e14);
        t.primary_hover = color(0xffdb94);
        t.primary_active = color(0xf4b84a);
        t.secondary = t.muted;
        t.secondary_foreground = t.foreground;
        t.secondary_hover = color(0x383f50);
        t.secondary_active = color(0x444e60);
        t.button_primary = t.primary;
        t.button_primary_hover = t.primary_hover;
        t.button_primary_active = t.primary_active;
        t.button_primary_foreground = t.primary_foreground;
        t.button_secondary = color(0x333c4c);
        t.button_secondary_hover = color(0x414d60);
        t.button_secondary_active = color(0x526581);
        t.button_secondary_foreground = t.foreground;
        t.title_bar = t.group_box;
        t.title_bar_border = t.border;
        t.accent = t.secondary_hover;
        t.accent_foreground = t.foreground;
        t.ring = t.primary;
        t.success = color(0x6adab0);
        t.danger = color(0xff8087);
    });
}
pub fn grade(i: usize) -> Hsla {
    color([0x61d8af, 0x9bd893, 0x90baff, 0xffd06a, 0xffa15e, 0xff797c][i])
}
pub fn board(i: usize) -> [Hsla; 2] {
    match i {
        1 => [color(0xe8eddb), color(0x739788)],
        2 => [color(0xf2dfc0), color(0xb78d6a)],
        _ => [color(0xe5edf5), color(0x6e8fae)],
    }
}
pub fn selected() -> Hsla {
    color(0xf9cd73)
}
pub fn last(light: bool) -> Hsla {
    color(if light { 0xf6e6a8 } else { 0xd7bd73 })
}
pub fn arrow() -> Hsla {
    color(0xf28c28).opacity(0.9)
}
pub fn ink() -> Hsla {
    color(0x161f2b)
}
pub fn paper() -> Hsla {
    color(0xeff3fa)
}
