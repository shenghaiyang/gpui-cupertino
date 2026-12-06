use gpui::{FontWeight, Pixels, Styled, px};

pub const SYSTEM_FONT: &str = ".SystemUIFont";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: Pixels,
    pub line_height: Pixels,
    pub weight: FontWeight,
}

impl TextStyle {
    pub fn new(size: f32, line_height: f32, weight: f32) -> Self {
        Self {
            size: px(size),
            line_height: px(line_height),
            weight: FontWeight(weight),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStylePair {
    pub regular: TextStyle,
    pub emphasized: TextStyle,
}

impl TextStylePair {
    fn new(size: f32, line_height: f32, regular: f32, emphasized: f32) -> Self {
        Self {
            regular: TextStyle::new(size, line_height, regular),
            emphasized: TextStyle::new(size, line_height, emphasized),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
    pub large_title: TextStylePair,
    pub title1: TextStylePair,
    pub title2: TextStylePair,
    pub title3: TextStylePair,
    pub headline: TextStylePair,
    pub body: TextStylePair,
    pub callout: TextStylePair,
    pub subheadline: TextStylePair,
    pub footnote: TextStylePair,
    pub caption1: TextStylePair,
    pub caption2: TextStylePair,
}

impl Typography {
    pub fn new() -> Self {
        Self {
            large_title: TextStylePair::new(26.0, 32.0, 400.0, 700.0),
            title1: TextStylePair::new(22.0, 26.0, 400.0, 700.0),
            title2: TextStylePair::new(17.0, 22.0, 400.0, 600.0),
            title3: TextStylePair::new(15.0, 20.0, 400.0, 590.0),
            headline: TextStylePair::new(13.0, 16.0, 700.0, 860.0),
            body: TextStylePair::new(13.0, 16.0, 400.0, 590.0),
            callout: TextStylePair::new(12.0, 15.0, 400.0, 590.0),
            subheadline: TextStylePair::new(11.0, 14.0, 400.0, 590.0),
            footnote: TextStylePair::new(10.0, 13.0, 400.0, 590.0),
            caption1: TextStylePair::new(10.0, 13.0, 400.0, 510.0),
            caption2: TextStylePair::new(10.0, 13.0, 510.0, 590.0),
        }
    }

    pub fn all(&self) -> [(&'static str, TextStylePair); 11] {
        [
            ("Large Title", self.large_title),
            ("Title 1", self.title1),
            ("Title 2", self.title2),
            ("Title 3", self.title3),
            ("Headline", self.headline),
            ("Body", self.body),
            ("Callout", self.callout),
            ("Subheadline", self.subheadline),
            ("Footnote", self.footnote),
            ("Caption 1", self.caption1),
            ("Caption 2", self.caption2),
        ]
    }
}

impl Default for Typography {
    fn default() -> Self {
        Self::new()
    }
}

pub trait CupertinoText: Styled + Sized {
    fn text_style(self, style: TextStyle) -> Self {
        self.font_family(SYSTEM_FONT)
            .font_weight(style.weight)
            .text_size(style.size)
            .line_height(style.line_height)
    }
}

impl<T: Styled> CupertinoText for T {}
