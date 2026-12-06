use gpui_cupertino::AccentColor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Buttons,
    Checkboxes,
    Containers,
    Lists,
    Menus,
    Popups,
    Progress,
    RadioButtons,
    Scrollbars,
    SegmentedControls,
    Sidebars,
    Sliders,
    Steppers,
    Switches,
    Tables,
    TextFields,
    Wells,
    Colors,
    Typography,
    Materials,
}

pub const COMPONENT_PAGES: [Page; 17] = [
    Page::Buttons,
    Page::Checkboxes,
    Page::Containers,
    Page::Lists,
    Page::Menus,
    Page::Popups,
    Page::Progress,
    Page::RadioButtons,
    Page::Scrollbars,
    Page::SegmentedControls,
    Page::Sidebars,
    Page::Sliders,
    Page::Steppers,
    Page::Switches,
    Page::Tables,
    Page::TextFields,
    Page::Wells,
];

pub const DESIGN_PAGES: [Page; 3] = [Page::Colors, Page::Materials, Page::Typography];

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Buttons => "Buttons",
            Self::Checkboxes => "Checkboxes",
            Self::Containers => "Containers",
            Self::Lists => "Lists",
            Self::Menus => "Menus",
            Self::Popups => "Popups",
            Self::Progress => "Progress indicators",
            Self::RadioButtons => "Radio Buttons",
            Self::Scrollbars => "Scrollbars",
            Self::SegmentedControls => "Segmented Controls",
            Self::Sidebars => "Sidebars",
            Self::Sliders => "Sliders",
            Self::Steppers => "Steppers",
            Self::Switches => "Switches",
            Self::Tables => "Tables",
            Self::TextFields => "Text Fields",
            Self::Wells => "Wells",
            Self::Colors => "Colors",
            Self::Typography => "Typography",
            Self::Materials => "Materials & Glass",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Buttons => "Push buttons, toggle buttons and five sizes.",
            Self::Checkboxes => "Off, on, mixed and disabled checkbox states.",
            Self::Containers => "Window chrome, popovers, sheets, alerts and notifications.",
            Self::Lists => "Selectable rows and alternating row backgrounds.",
            Self::Menus => "Menu sizes with headers, shortcuts, submenus and selection.",
            Self::Popups => {
                "Pop up and pulldown buttons in five sizes, plus context menus and group boxes."
            }
            Self::Progress => "Determinate and indeterminate linear and circular indicators.",
            Self::RadioButtons => "Single-selection radio buttons and their states.",
            Self::Scrollbars => "Overlay scrollbars following a scrollable list and static states.",
            Self::SegmentedControls => "Two and three segment selection controls in five sizes.",
            Self::Sidebars => {
                "Section headers, folder disclosure and selectable rows in three sizes."
            }
            Self::Sliders => "Standard, ticked, center-biased and disabled sliders in five sizes.",
            Self::Steppers => "Up and down cells with pressed, disabled and size variants.",
            Self::Switches => "On, off and disabled switch states.",
            Self::Tables => "Sortable column headers above alternating rows.",
            Self::TextFields => "Standard and search fields in five sizes with focus states.",
            Self::Wells => "Color and image wells in five sizes and their states.",
            Self::Colors => "Text colors, fills and accent colors across the current appearance.",
            Self::Typography => "The eleven SF Pro text styles in regular and emphasized weights.",
            Self::Materials => "Translucent materials and liquid glass surfaces.",
        }
    }

    pub fn accent(self) -> AccentColor {
        match self {
            Self::Buttons => AccentColor::Blue,
            Self::Checkboxes => AccentColor::Indigo,
            Self::Containers => AccentColor::Purple,
            Self::Lists => AccentColor::Pink,
            Self::Menus => AccentColor::Orange,
            Self::Popups => AccentColor::Yellow,
            Self::Progress => AccentColor::Green,
            Self::RadioButtons => AccentColor::Mint,
            Self::Scrollbars => AccentColor::Teal,
            Self::SegmentedControls => AccentColor::Cyan,
            Self::Sidebars => AccentColor::Green,
            Self::Sliders => AccentColor::Red,
            Self::Steppers => AccentColor::Brown,
            Self::Switches => AccentColor::Blue,
            Self::Tables => AccentColor::Indigo,
            Self::TextFields => AccentColor::Purple,
            Self::Wells => AccentColor::Pink,
            Self::Colors => AccentColor::Yellow,
            Self::Typography => AccentColor::Gray,
            Self::Materials => AccentColor::Teal,
        }
    }
}
