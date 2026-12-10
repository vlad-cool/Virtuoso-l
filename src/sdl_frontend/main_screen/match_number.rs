use sdl2;
use sdl2::ttf::Font;
use std::rc::Rc;

use crate::match_info::MatchInfo;
use crate::sdl_frontend::colors;
use crate::sdl_frontend::widgets::{Label, LabelTextureCache};
use crate::sdl_frontend::{VirtuosoWidget, WidgetContext};

pub struct Drawer<'a> {
    match_number_widget: Label<'a>,
    texture_cache: LabelTextureCache<'a>,

    match_number: u32,
    updated: bool,
}

impl<'a> Drawer<'a> {
    pub fn new(context: WidgetContext<'a>) -> Self {
        let font: Rc<Font<'_, '_>> = context.get_font(context.layout.match_number.font_size);

        Self {
            match_number_widget: Label::new(
                context.canvas.clone(),
                context.texture_creator,
                font.clone(),
                context.layout.match_number,
                context.logger,
            ),
            texture_cache: LabelTextureCache::new(),

            match_number: 0,
            updated: true,
        }
    }
}

impl<'a> VirtuosoWidget for Drawer<'a> {
    fn update(&mut self, data: &MatchInfo) {
        if self.match_number != data.match_number {
            self.match_number = data.match_number;
            self.updated = true;
        }
    }

    fn render(&mut self) {
        if self.updated {
            let period_text: String = format!("{}", self.match_number % 10);
            self.match_number_widget
                .render(period_text, colors::PERIOD, Some(&mut self.texture_cache));
            self.updated = false;
        }
        self.match_number_widget.draw();
    }
}
