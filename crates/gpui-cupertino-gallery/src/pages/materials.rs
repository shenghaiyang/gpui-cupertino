use gpui::{
    BoxShadow, Div, IntoElement, ParentElement, Pixels, Styled, div, linear_color_stop,
    linear_gradient, px, rgb,
};
use gpui_cupertino::{CupertinoTheme, LiquidGlass};

use crate::ui::section_title;

pub fn page(theme: &CupertinoTheme) -> Div {
    let materials = &theme.materials;
    div()
        .flex()
        .flex_col()
        .gap_8()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(section_title(theme, "Materials"))
                .child(
                    backdrop().p_6().flex().gap_4().children(
                        [
                            ("Ultra Thick", materials.ultra_thick),
                            ("Thick", materials.thick),
                            ("Medium", materials.medium),
                            ("Thin", materials.thin),
                            ("Ultra Thin", materials.ultra_thin),
                        ]
                        .into_iter()
                        .map(|(name, color)| {
                            div()
                                .w(px(130.0))
                                .h(px(100.0))
                                .rounded(px(5.0))
                                .bg(color)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(name)
                        }),
                    ),
                ),
        )
        .child(glass_section(theme))
}

fn backdrop() -> Div {
    div().rounded(px(10.0)).bg(linear_gradient(
        120.0,
        linear_color_stop(rgb(0x2B6CB0), 0.0),
        linear_color_stop(rgb(0xB83280), 1.0),
    ))
}

fn glass_section(theme: &CupertinoTheme) -> impl IntoElement {
    let glass = &theme.glass;
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(section_title(theme, "Liquid Glass"))
        .child(
            backdrop()
                .p_6()
                .flex()
                .items_center()
                .gap_6()
                .child(glass_block(theme, glass.large, px(160.0), "Large"))
                .child(glass_block(theme, glass.medium, px(120.0), "Medium"))
                .child(glass_block(theme, glass.small, px(48.0), "Small")),
        )
}

fn glass_block(
    theme: &CupertinoTheme,
    glass: LiquidGlass,
    glass_size: Pixels,
    name: &'static str,
) -> impl IntoElement {
    let mut block = div().w(glass_size).h(glass_size).relative();
    if let Some(shadow) = glass.shadow {
        block = block.shadow(vec![
            BoxShadow::new(px(0.0), shadow.offset_y, shadow.color.into()).blur_radius(shadow.blur),
        ]);
    }
    block
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(glass.radius)
                .bg(glass.fill),
        )
        .children(glass.tint.map(|tint| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(glass.radius)
                .bg(tint)
        }))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(glass.radius)
                .border_1()
                .border_color(glass.highlight),
        )
        .child(
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.colors.label)
                .child(name),
        )
}
