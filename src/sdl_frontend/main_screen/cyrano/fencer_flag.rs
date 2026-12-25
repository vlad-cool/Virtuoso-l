use std::rc::Rc;

use include_dir::{Dir, include_dir};
use rust_iso3166;
use sdl2::ttf::Font;

use crate::match_info::MatchInfo;
use crate::sdl_frontend::colors::INACTIVE;
use crate::sdl_frontend::widgets::{Image, Label};
use crate::sdl_frontend::{VirtuosoWidget, WidgetContext};

static FLAGS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/flags");

pub struct Drawer<'a> {
    left_nation_widget: Image<'a>,
    right_nation_widget: Image<'a>,
    left_nation_empty: Label<'a>,
    right_nation_empty: Label<'a>,
    left_country: Option<rust_iso3166::CountryCode>,
    left_country_present: bool,
    left_country_updated: bool,
    right_country: Option<rust_iso3166::CountryCode>,
    right_country_present: bool,
    right_country_updated: bool,
}

impl<'a> Drawer<'a> {
    pub fn new(context: WidgetContext<'a>) -> Option<Self> {
        if let Some(layout) = &context.layout.cyrano_layout {
            let font: Rc<Font<'_, '_>> = context.get_font(layout.left_nation.font_size);

            let mut left_nation_empty: Label<'_> = Label::new(
                context.canvas.clone(),
                context.texture_creator,
                font.clone(),
                layout.left_flag.to_text_properties(0),
                context.logger,
            );
            let mut right_nation_empty: Label<'_> = Label::new(
                context.canvas.clone(),
                context.texture_creator,
                font.clone(),
                layout.right_flag.to_text_properties(0),
                context.logger,
            );

            left_nation_empty.render("FLAG".to_string(), INACTIVE, None);
            right_nation_empty.render("FLAG".to_string(), INACTIVE, None);

            Some(Self {
                left_nation_widget: Image::new(
                    context.canvas.clone(),
                    context.texture_creator,
                    layout.left_flag,
                    context.logger,
                ),
                right_nation_widget: Image::new(
                    context.canvas.clone(),
                    context.texture_creator,
                    layout.right_flag,
                    context.logger,
                ),
                left_nation_empty,
                right_nation_empty,

                left_country: None,
                left_country_present: false,
                left_country_updated: true,
                right_country: None,
                right_country_present: false,
                right_country_updated: true,
            })
        } else {
            None
        }
    }
}

impl<'a> VirtuosoWidget for Drawer<'a> {
    fn update(&mut self, data: &MatchInfo) {
        let left_country: Option<rust_iso3166::CountryCode> =
            match (&data.left_fencer.nation, data.left_fencer.nation.len()) {
                (s, 2) => rust_iso3166::from_alpha2(s.as_str()),
                (s, 3) => rust_iso3166::from_alpha3(s.as_str()),
                _ => None,
            };
        let right_country: Option<rust_iso3166::CountryCode> =
            match (&data.right_fencer.nation, data.right_fencer.nation.len()) {
                (s, 2) => rust_iso3166::from_alpha2(s.as_str()),
                (s, 3) => rust_iso3166::from_alpha3(s.as_str()),
                _ => None,
            };

        if self.left_country != left_country {
            self.left_country = left_country;
            self.left_country_updated = true;
        }
        if self.right_country != right_country {
            self.right_country = right_country;
            self.right_country_updated = true;
        }
    }

    fn render(&mut self) {
        if self.left_country_updated {
            self.left_country_present = false;
            if let Some(country) = self.left_country {
                let left_flag =
                    FLAGS.get_file(format!("{}.png", country.alpha2.to_lowercase()).as_str());

                if let Some(left_flag) = left_flag {
                    self.left_nation_widget.render_bytes(left_flag.contents());
                    self.left_country_present = true;
                }
            }
            self.left_country_updated = false;
        }
        if self.right_country_updated {
            self.right_country_present = false;
            if let Some(country) = self.right_country {
                let right_flag =
                    FLAGS.get_file(format!("{}.png", country.alpha2.to_lowercase()).as_str());

                if let Some(right_flag) = right_flag {
                    self.right_nation_widget.render_bytes(right_flag.contents());
                    self.right_country_present = true;
                }
            }
            self.left_country_updated = false;
        }

        if self.left_country_present {
            self.left_nation_widget.draw();
        } else {
            self.left_nation_empty.draw();
        }
        if self.right_country_present {
            self.right_nation_widget.draw();
        } else {
            self.right_nation_empty.draw();
        }
    }
}
