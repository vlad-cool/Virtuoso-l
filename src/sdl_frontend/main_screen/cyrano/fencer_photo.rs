use std::rc::Rc;

use include_dir::{Dir, include_dir};
use sdl2::ttf::Font;

use crate::match_info::MatchInfo;
use crate::sdl_frontend::colors::INACTIVE;
use crate::sdl_frontend::widgets::{Image, Label};
use crate::sdl_frontend::{VirtuosoWidget, WidgetContext};

static PHOTOS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/assets/photos");

pub struct Drawer<'a> {
    left_photo_widget: Image<'a>,
    right_photo_widget: Image<'a>,
    left_photo_empty: Label<'a>,
    right_photo_empty: Label<'a>,
    left_photo: u32,
    left_photo_present: bool,
    left_photo_updated: bool,
    right_photo: u32,
    right_photo_present: bool,
    right_photo_updated: bool,
}

impl<'a> Drawer<'a> {
    pub fn new(context: WidgetContext<'a>) -> Option<Self> {
        if let Some(layout) = &context.layout.cyrano_layout {
            let font: Rc<Font<'_, '_>> = context.get_font(layout.left_nation.font_size);

            let mut left_photo_empty: Label<'_> = Label::new(
                context.canvas.clone(),
                context.texture_creator,
                font.clone(),
                layout.left_photo.to_text_properties(0),
                context.logger,
            );
            let mut right_photo_empty: Label<'_> = Label::new(
                context.canvas.clone(),
                context.texture_creator,
                font.clone(),
                layout.right_photo.to_text_properties(0),
                context.logger,
            );

            left_photo_empty.render("Fencer's\nphoto".to_string(), INACTIVE, None);
            right_photo_empty.render("Fencer's\nphoto".to_string(), INACTIVE, None);

            Some(Self {
                left_photo_widget: Image::new(
                    context.canvas.clone(),
                    context.texture_creator,
                    layout.left_photo,
                    context.logger,
                ),
                right_photo_widget: Image::new(
                    context.canvas.clone(),
                    context.texture_creator,
                    layout.right_photo,
                    context.logger,
                ),
                left_photo_empty,
                right_photo_empty,

                left_photo: 0,
                left_photo_present: false,
                left_photo_updated: true,
                right_photo: 0,
                right_photo_present: false,
                right_photo_updated: true,
            })
        } else {
            None
        }
    }
}

impl<'a> VirtuosoWidget for Drawer<'a> {
    fn update(&mut self, data: &MatchInfo) {
        let left_photo: u32 = data.left_fencer.id;

        let right_photo: u32 = data.right_fencer.id;

        if self.left_photo != left_photo {
            self.left_photo = left_photo;
            self.left_photo_updated = true;
        }
        if self.right_photo != right_photo {
            self.right_photo = right_photo;
            self.right_photo_updated = true;
        }
    }

    fn render(&mut self) {
        if self.left_photo_updated {
            self.left_photo_present = false;

            let left_photo: Option<&include_dir::File<'_>> =
                PHOTOS.get_file(format!("{}.png", self.left_photo));

            if let Some(left_photo) = left_photo {
                self.left_photo_widget.render_bytes(left_photo.contents());
                self.left_photo_present = true;
            }
            self.left_photo_updated = false;
        }
        if self.right_photo_updated {
            self.right_photo_present = false;

            let right_photo: Option<&include_dir::File<'_>> =
                PHOTOS.get_file(format!("{}.png", self.right_photo));

            if let Some(right_photo) = right_photo {
                self.right_photo_widget.render_bytes(right_photo.contents());
                self.right_photo_present = true;
            }
            self.left_photo_updated = false;
        }

        if self.left_photo_present {
            self.left_photo_widget.draw();
        } else {
            self.left_photo_empty.draw();
        }
        if self.right_photo_present {
            self.right_photo_widget.draw();
        } else {
            self.right_photo_empty.draw();
        }
    }
}
