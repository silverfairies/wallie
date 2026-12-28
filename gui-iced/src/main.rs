/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use std::{
    collections::HashMap,
    env::args,
    path::{Path, PathBuf},
};

use iced::{
    Length, Result, run,
    widget::{
        Column, Container, Image, Row, button, column, grid, image::Handle, pick_list, row,
        scrollable, text, text_input, tooltip,
    },
};
use native_dialog::DialogBuilder;
use wallie_lib::{
    communicate::{Info, Message, send_message, send_message_await},
    dataset::{Database, Tag, Wallpaper},
    dprint,
    rules::Rule,
};

use crate::{
    rule_editor::{RuleEditor, RuleEditorActions},
    thumbnail::{generate_img_handles, get_thumbnail},
};

mod rule_editor;
mod thumbnail;

fn main() -> Result {
    run(Enviornment::update, Enviornment::view)
}

#[derive(Clone)]
enum Interaction {
    #[allow(unused)]
    LoadDatabase,
    SaveDatabase,
    UpdateInfo,
    NextPicture,
    AddWallpapers,
    NewTag,
    DeleteTag(String),
    UpdateTagDialog(String),
    RemoveTag(PathBuf, Tag),
    #[allow(unused)]
    RemoveWallpaper(PathBuf),
    ChooseTag(PathBuf, String),
    AppendTag(PathBuf),
    RuleEditor(RuleEditorActions),
}

struct Enviornment {
    current_info: Option<Info>,
    database: Database,
    load_thumbnails: bool,
    picture_handles: HashMap<PathBuf, Handle>,
    tag_editor_name: String,
    img_tag_choice: HashMap<PathBuf, Tag>,
    rule_editor: RuleEditor,
}

impl Default for Enviornment {
    fn default() -> Self {
        let database = Database::load().expect("Database failed to load!");
        let load_thumbnails = !args().any(|arg| arg.as_str() == "--no-thumbnail");
        Self {
            current_info: None,
            picture_handles: if load_thumbnails {
                generate_img_handles(&database.wallpapers)
            } else {
                HashMap::new()
            },
            load_thumbnails,
            database,
            tag_editor_name: String::new(),
            img_tag_choice: HashMap::new(),
            rule_editor: RuleEditor::default(),
        }
    }
}

impl Enviornment {
    fn update(&mut self, interaction: Interaction) {
        match interaction {
            Interaction::LoadDatabase => self.load_database(),
            Interaction::SaveDatabase => self.save_database(),
            Interaction::UpdateInfo => self.update_info(),
            Interaction::NextPicture => self.next_picture(),
            Interaction::AddWallpapers => self.add_wallpapers(),
            Interaction::UpdateTagDialog(input) => self.update_tag_dialog(input),
            Interaction::NewTag => self.new_tag(self.tag_editor_name.clone()),
            Interaction::DeleteTag(tag) => self.delete_tag(tag),
            Interaction::RemoveTag(path, tag) => self.remove_tag(path, tag),
            Interaction::RemoveWallpaper(path) => self.remove_wallpaper(path),
            Interaction::ChooseTag(path, tag) => self.choose_tag(path, tag),
            Interaction::AppendTag(path) => self.append_tag(path),
            Interaction::RuleEditor(action) => self.rule_editor.update(action),
        }
    }

    fn view(&self) -> Column<'_, Interaction> {
        column![
            text!("{:?}", self.current_info),
            button("reload info").on_press(Interaction::UpdateInfo),
            button("next").on_press(Interaction::NextPicture),
            button("Save Database").on_press(Interaction::SaveDatabase),
            self.rule_editor.view(),
            scrollable(display_database(
                &self.database,
                &self.picture_handles,
                &self.tag_editor_name,
                &self.img_tag_choice,
            )),
        ]
    }

    fn next_picture(&mut self) {
        eprintln!(
            "{:?}",
            send_message(Message::Next).inspect_err(|err| eprintln!("{err}"))
        );
        self.update_info();
    }

    fn update_info(&mut self) {
        self.current_info = send_message_await(Message::InfoRequest).map_or_else(
            |err| {
                eprintln!("{err:?}");
                None
            },
            |message| {
                dprint(format!("{message:?}"));
                if let Message::InfoAnswer(info) = message {
                    Some(info)
                } else {
                    dprint(format!(
                        "Not an info response: {message:?}\nFalling back to None."
                    ));
                    None
                }
            },
        );
    }

    fn load_database(&mut self) {
        self.database = Database::load().expect("Database loading failed!");
    }

    fn save_database(&mut self) {
        if let Err(err) = self.database.save() {
            eprintln!("{err:?}");
        }
    }

    fn add_wallpapers(&mut self) {
        if let Some(mut imgs) = open_filepicker()
            && !imgs.is_empty()
        {
            imgs.retain(|img| {
                img.is_file()
                    && self
                        .database
                        .wallpapers
                        .iter()
                        .all(|wallpaper| wallpaper.get_path() != img)
            });
            for img in imgs {
                self.database
                    .wallpapers
                    .push(Wallpaper::new(img.clone(), Vec::new()));
                if self.load_thumbnails {
                    self.picture_handles
                        .insert(img.clone(), get_thumbnail(&img));
                }
            }
        }
    }

    fn new_tag(&mut self, tag: String) {
        if !tag.is_empty() && self.database.tags.iter().all(|db_tag| *db_tag != tag) {
            self.database.tags.push(Tag::new(tag));
            self.update_tag_dialog(String::new());
        }
    }

    fn delete_tag(&mut self, tag: String) {
        if self.database.tags.iter().any(|db_tag| *db_tag == tag) {
            self.database.tags.retain(|db_tag| *db_tag != tag);
            for img in &mut self.database.wallpapers {
                img.tags.retain(|img_tag| *img_tag != tag);
            }
        }
    }

    fn update_tag_dialog(&mut self, input: String) {
        self.tag_editor_name = input;
    }

    fn remove_tag(&mut self, wallpaper: PathBuf, tag: Tag) {
        for img in &mut self.database.wallpapers {
            if *img == *wallpaper {
                img.tags.retain(|img_tag| *img_tag != tag);
            }
        }
    }

    fn remove_wallpaper(&mut self, path: PathBuf) {
        self.database.wallpapers.retain(|img| *img != *path);
    }

    fn choose_tag(&mut self, path: PathBuf, tag: String) {
        self.img_tag_choice.insert(path, Tag::new(tag));
    }

    fn append_tag(&mut self, path: PathBuf) {
        if let Some(tag) = self.img_tag_choice.remove(&path) {
            for wallpaper in &mut self.database.wallpapers {
                if *wallpaper == *path {
                    if !wallpaper.tags.contains(&tag) {
                        wallpaper.tags.push(tag);
                    }
                    break;
                }
            }
        }
    }
}

fn display_database<'frame>(
    database: &'frame Database,
    picture_handles: &'frame HashMap<PathBuf, Handle>,
    tag_editor_name: &str,
    img_tags_choices: &'frame HashMap<PathBuf, Tag>,
) -> Column<'frame, Interaction> {
    //let all_tags = database.tags.iter().collect::<Rc<[&Tag]>>();

    let mut pictures: iced::widget::Grid<'_, Interaction> = grid![].columns(5).spacing(10);
    for img in &database.wallpapers {
        pictures = pictures.push(display_image(
            img,
            picture_handles,
            &database.tags,
            img_tags_choices,
        ));
    }

    column![
        display_rules(&database.rules),
        row![text!("Tags: "), display_all_tags(&database.tags)],
        row![
            button("New Tag").on_press(Interaction::NewTag),
            text_input("Tag name...", &tag_editor_name)
                .on_input(Interaction::UpdateTagDialog)
                .on_submit(Interaction::NewTag),
        ],
        button("Add wallpapers").on_press(Interaction::AddWallpapers),
        pictures,
    ]
}

fn display_rules<'frame>(rules: &'frame [Rule]) -> Column<'frame, Interaction> {
    let mut result = Column::new().push(text("Rules:"));
    for rule in rules {
        result = result.push(display_rule(rule));
    }
    result
}

fn display_rule<'frame>(rule: &Rule) -> Row<'frame, Interaction> {
    row![text!(
        "{}: lvl: {}, weight: {},{} tags: {}, condition: {}",
        rule.name,
        rule.level,
        rule.weight,
        if rule.transparent {
            " transparent,"
        } else {
            ""
        },
        rule.tags
            .iter()
            .map(|tag| tag.get_name())
            .collect::<Vec<&str>>()
            .join(", "),
        rule.condition
    )]
}

fn display_image<'frame>(
    img: &'frame Wallpaper,
    picture_handles: &'frame HashMap<PathBuf, Handle>,
    available_tags: &'frame [Tag],
    img_tags_choices: &'frame HashMap<PathBuf, Tag>,
) -> Column<'frame, Interaction> {
    column![
        tooltip(
            if let Some(thumbnail) = picture_handles.get(img.get_path()) {
                Container::new(Image::new(thumbnail).width(Length::Fill)).width(Length::Fill)
            } else {
                Container::new(text!("Not loaded!"))
            },
            Container::new(text(format!("{:?}", img.get_path()))),
            tooltip::Position::Bottom
        ),
        row![
            text!("Tags: "),
            display_img_tags(
                img.get_path(),
                &img.tags,
                available_tags,
                img_tags_choices.get(img.get_path())
            )
        ],
    ]
}

fn display_all_tags<'frame>(tags: &'frame [Tag]) -> Row<'frame, Interaction> {
    let mut tag_row = row![];
    for tag in tags {
        tag_row =
            tag_row.push(button(tag.get_name()).on_press(Interaction::DeleteTag(tag.to_string())));
    }
    tag_row
}

fn display_img_tags<'frame>(
    img: &'frame Path,
    tags: &'frame [Tag],
    all_tags: &'frame [Tag],
    img_tags_choice: Option<&'frame Tag>,
) -> Column<'frame, Interaction> {
    let mut tag_row = row![];
    for tag in tags {
        tag_row = tag_row.push(
            button(tag.get_name()).on_press(Interaction::RemoveTag(img.to_path_buf(), tag.clone())),
        );
    }
    column![
        row![
            button("+").on_press(Interaction::AppendTag(img.to_path_buf())),
            pick_list(all_tags, img_tags_choice, |tag| Interaction::ChooseTag(
                img.to_path_buf(),
                tag.to_string()
            ))
        ],
        tag_row
    ]
}

fn open_filepicker() -> Option<Vec<PathBuf>> {
    DialogBuilder::file()
        .open_multiple_file()
        .show()
        .map_or_else(
            |err| {
                eprintln!("{err:?}");
                None
            },
            |paths| Some(paths),
        )
}
