mod page;
mod pages;
mod ui;

use gpui::{
    App, AppContext, BorrowAppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, point, px, size,
};
use gpui_cupertino::{
    Appearance, ContextMenu, ControlSize, CupertinoText, CupertinoTheme, PopUpButton,
    PulldownButton, SegmentedControl, Sidebar, SidebarItem, SidebarSection, SidebarSectionHeader,
    SidebarSize, TextField, ThemeConfig, init, theme,
};
use gpui_platform::application;

use page::{COMPONENT_PAGES, DESIGN_PAGES, Page};
use ui::tile;

const NAV_SIZE: SidebarSize = SidebarSize::Medium;

fn nav_header(title: &'static str) -> SidebarSectionHeader {
    SidebarSectionHeader::new(title).size(NAV_SIZE)
}

pub struct Gallery {
    pub page: Page,
    pub plain_field: Entity<TextField>,
    pub filled_field: Entity<TextField>,
    pub search_field: Entity<TextField>,
    pub search_value_field: Entity<TextField>,
    pub disabled_field: Entity<TextField>,
    pub disabled_search_field: Entity<TextField>,
    pub field_sizes: Vec<Entity<TextField>>,
    pub search_sizes: Vec<Entity<TextField>>,
    pub pop_up: Entity<PopUpButton>,
    pub pulldown: Entity<PulldownButton>,
    pub pop_up_sizes: Vec<Entity<PopUpButton>>,
    pub pulldown_sizes: Vec<Entity<PulldownButton>>,
    pub context_menu: Entity<ContextMenu>,
    pub switch_a: bool,
    pub switch_b: bool,
    pub checkbox_a: bool,
    pub radio: usize,
    pub segment: usize,
    pub segment_duo: usize,
    pub slider: f32,
    pub slider_ticks: f32,
    pub slider_center: f32,
    pub progress_value: f32,
    pub stepper: i32,
    pub selected_row: usize,
    pub list_scroll: ScrollHandle,
    pub strip_scroll: ScrollHandle,
    pub scroll_active: bool,
    pub scroll_tick: u64,
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(window, cx);
        let sidebar = self.render_sidebar(&theme, cx);
        let header = self.render_header(&theme, cx);
        let body = self.render_body(&theme, window, cx);

        div()
            .id("gallery")
            .size_full()
            .flex()
            .bg(theme.colors.window_background)
            .text_color(theme.colors.label)
            .text_style(theme.typography.body.regular)
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(header)
                    .child(body),
            )
    }
}

impl Gallery {
    fn render_sidebar(
        &self,
        theme: &CupertinoTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let entity = cx.entity();

        let mut components = SidebarSection::new(nav_header("Components"));
        for page in COMPONENT_PAGES {
            components = components.child(self.nav_item(page, theme, &entity));
        }

        let mut design = SidebarSection::new(nav_header("Design"));
        for page in DESIGN_PAGES {
            design = design.child(self.nav_item(page, theme, &entity));
        }

        div()
            .w(px(240.0))
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(theme.colors.secondary_fill)
            .child(
                Sidebar::new()
                    .child(div().h(px(40.0)).flex_none())
                    .child(
                        div()
                            .flex_none()
                            .px(px(6.0))
                            .pt(px(14.0))
                            .pb(px(10.0))
                            .text_style(theme.typography.title3.emphasized)
                            .child("Cupertino Gallery"),
                    )
                    .child(
                        div()
                            .id("sidebar-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .child(components)
                            .child(design),
                    ),
            )
    }

    fn nav_item(
        &self,
        page: Page,
        theme: &CupertinoTheme,
        entity: &Entity<Self>,
    ) -> impl IntoElement {
        let entity = entity.clone();
        SidebarItem::new(page.title())
            .id(SharedString::from(format!("nav-{}", page.title())))
            .size(NAV_SIZE)
            .selected(self.page == page)
            .leading(tile(theme.colors.accent_color(page.accent()), px(18.0)))
            .on_click(move |_, _, cx| {
                entity.update(cx, |this, cx| {
                    this.page = page;
                    cx.notify();
                });
            })
    }

    fn render_header(
        &self,
        theme: &CupertinoTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let entity = cx.entity();
        let appearance = Appearance::ALL
            .iter()
            .position(|appearance| *appearance == theme.appearance)
            .unwrap_or(0);

        div()
            .h(px(56.0))
            .px(px(24.0))
            .flex()
            .items_center()
            .gap_6()
            .border_b_1()
            .border_color(theme.colors.secondary_fill)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .text_style(theme.typography.title2.emphasized)
                            .child(self.page.title()),
                    )
                    .child(
                        div()
                            .text_style(theme.typography.caption1.regular)
                            .text_color(theme.colors.secondary_label)
                            .child(self.page.subtitle()),
                    ),
            )
            .child(
                SegmentedControl::new(["Light", "Dark", "Vibrant Light", "Vibrant Dark"])
                    .id("appearance")
                    .selected(Some(appearance))
                    .on_change(move |index, _, cx| {
                        let appearance = Appearance::ALL[index];
                        entity.update(cx, |_, cx| {
                            let mut config = cx.global::<ThemeConfig>().clone();
                            config.appearance = Some(appearance);
                            cx.set_global(config);
                            cx.notify();
                        });
                    }),
            )
    }

    fn render_body(
        &self,
        theme: &CupertinoTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .id("gallery-content")
            .flex_1()
            .overflow_y_scroll()
            .p(px(24.0))
            .child(
                div()
                    .w_full()
                    .max_w(px(760.0))
                    .child(self.page_content(theme, window, cx)),
            )
    }

    fn page_content(
        &self,
        theme: &CupertinoTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        match self.page {
            Page::Buttons => pages::buttons::page(theme).into_any_element(),
            Page::Checkboxes => self.checkboxes_page(theme, cx).into_any_element(),
            Page::Containers => pages::containers::page(theme).into_any_element(),
            Page::Lists => self.lists_page(theme, cx).into_any_element(),
            Page::Menus => pages::menus::page(theme).into_any_element(),
            Page::Popups => self.popups_page(theme).into_any_element(),
            Page::Progress => self.progress_page(theme, cx).into_any_element(),
            Page::RadioButtons => self.radio_buttons_page(theme, cx).into_any_element(),
            Page::Scrollbars => self.scrollbars_page(theme, window, cx).into_any_element(),
            Page::SegmentedControls => self.segmented_controls_page(theme, cx).into_any_element(),
            Page::Sidebars => pages::sidebars::page(theme).into_any_element(),
            Page::Sliders => self.sliders_page(theme, cx).into_any_element(),
            Page::Steppers => self.steppers_page(theme, cx).into_any_element(),
            Page::Switches => self.switches_page(theme, cx).into_any_element(),
            Page::Tables => pages::tables::page(theme).into_any_element(),
            Page::TextFields => self.text_fields_page(theme).into_any_element(),
            Page::Wells => pages::wells::page(theme).into_any_element(),
            Page::Colors => pages::colors::page(theme).into_any_element(),
            Page::Typography => pages::typography::page(theme).into_any_element(),
            Page::Materials => pages::materials::page(theme).into_any_element(),
        }
    }
}

fn main() {
    application().run(|cx: &mut App| {
        init(cx);
        let window_size = size(px(1080.0), px(760.0));
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, window_size, cx)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Gpui Cupertino Gallery".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(19.), px(19.))),
                }),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| Gallery {
                    page: Page::Buttons,
                    plain_field: cx.new(|cx| TextField::new(cx).placeholder("Value")),
                    filled_field: cx.new(|cx| TextField::new(cx).value("Value")),
                    search_field: cx.new(TextField::search),
                    search_value_field: cx.new(|cx| TextField::search(cx).value("Query")),
                    disabled_field: cx
                        .new(|cx| TextField::new(cx).value("Disabled").disabled(true)),
                    disabled_search_field: cx
                        .new(|cx| TextField::search(cx).value("Disabled").disabled(true)),
                    field_sizes: ControlSize::ALL
                        .iter()
                        .map(|size| {
                            cx.new(|cx| TextField::new(cx).placeholder("Value").size(*size))
                        })
                        .collect(),
                    search_sizes: ControlSize::ALL
                        .iter()
                        .map(|size| cx.new(|cx| TextField::search(cx).size(*size)))
                        .collect(),
                    pop_up: cx.new(|cx| {
                        PopUpButton::new(cx, vec!["Small".into(), "Medium".into(), "Large".into()])
                            .selected(Some(1))
                            .width(px(140.0))
                    }),
                    pulldown: cx.new(|cx| {
                        PulldownButton::new(
                            cx,
                            "Actions",
                            vec!["Duplicate".into(), "Rename".into(), "Delete".into()],
                        )
                        .width(px(140.0))
                    }),
                    pop_up_sizes: ControlSize::ALL
                        .iter()
                        .map(|size| {
                            cx.new(|cx| {
                                PopUpButton::new(
                                    cx,
                                    vec!["Small".into(), "Medium".into(), "Large".into()],
                                )
                                .selected(Some(1))
                                .size(*size)
                                .width(px(140.0))
                            })
                        })
                        .collect(),
                    pulldown_sizes: ControlSize::ALL
                        .iter()
                        .map(|size| {
                            cx.new(|cx| {
                                PulldownButton::new(
                                    cx,
                                    "Actions",
                                    vec!["Duplicate".into(), "Rename".into(), "Delete".into()],
                                )
                                .size(*size)
                                .width(px(140.0))
                            })
                        })
                        .collect(),
                    context_menu: cx.new(|cx| {
                        ContextMenu::new(
                            cx,
                            vec!["Cut".into(), "Copy".into(), "Paste".into()],
                            || div().p_4().child("Right-click here").into_any_element(),
                        )
                    }),
                    switch_a: false,
                    switch_b: true,
                    checkbox_a: true,
                    radio: 1,
                    segment: 0,
                    segment_duo: 1,
                    slider: 0.4,
                    slider_ticks: 0.45,
                    slider_center: 0.65,
                    progress_value: 0.6,
                    stepper: 3,
                    selected_row: 0,
                    list_scroll: ScrollHandle::new(),
                    strip_scroll: ScrollHandle::new(),
                    scroll_active: false,
                    scroll_tick: 0,
                })
            },
        )
        .detach();
        cx.activate(true);
    });
}
