/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use std::{
    collections::HashMap,
    fmt::{self, Display},
    fs::File,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use xdg::BaseDirectories;

use crate::{Error, rules::Rule};

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct Database {
    pub tags: Vec<Tag>,
    pub wallpapers: Vec<Wallpaper>,
    pub rules: Vec<Rule>,
    pub marks: Vec<String>,
}

impl Database {
    #[allow(unused)]
    pub fn from_directories(path: &Path) -> Result<Self, Error> {
        Err(Error::NotImplemented)
    }

    ///Returns the new wallpapers and distribution for them, but only if the active rules changed
    pub fn get_walls(
        &self,
        current_rules: &[Rule],
        applied_marks: &[String],
    ) -> Option<(Vec<Wallpaper>, Vec<u32>, Vec<Rule>)> {
        eprintln!("Getting new wallpaperset");
        let mut changed = false;
        let new_rules = self
            .rules
            .iter()
            .filter_map(|rule| {
                if rule.is_true(applied_marks) {
                    Some(rule.to_owned())
                } else {
                    None
                }
            })
            .collect::<Vec<Rule>>();
        for rule in &new_rules {
            if !current_rules.contains(rule) {
                changed = true;
                break;
            }
        }
        if !changed {
            for rule in current_rules {
                if !new_rules.contains(rule) {
                    changed = true;
                    break;
                }
            }
        }
        if changed {
            let tags = Self::evaluate_rules(&new_rules);
            let mut wallpapermap: HashMap<Wallpaper, (u32, u8)> = HashMap::new();
            for wallpaper in self.wallpapers.clone() {
                for tag in &wallpaper.tags {
                    if tags.contains_key(tag) {
                        if wallpapermap.contains_key(&wallpaper) {
                            if wallpapermap.get(&wallpaper).unwrap().1 <= tags.get(tag).unwrap().1 {
                                wallpapermap.get_mut(&wallpaper).unwrap().0 +=
                                    tags.get(tag).unwrap().0;
                            } else {
                                wallpapermap
                                    .insert(wallpaper.clone(), tags.get(tag).unwrap().to_owned());
                            }
                        } else {
                            wallpapermap
                                .insert(wallpaper.clone(), tags.get(tag).unwrap().to_owned());
                        }
                    }
                }
            }
            let mut wallpapers = Vec::new();
            let mut distribution = Vec::new();
            for wallpaper in wallpapermap {
                wallpapers.push(wallpaper.0);
                distribution.push(wallpaper.1.0);
            }

            Some((wallpapers, distribution, new_rules))
        } else {
            None
        }
    }

    ///Load Database. If no database is found, returns an empty one.
    #[must_use]
    pub fn load() -> Result<Self, Error> {
        let xdg_dir = BaseDirectories::with_prefix("wallie");
        xdg_dir.find_data_file("database.ron").map_or_else(
            || Ok(Self::default()),
            |db_path| Self::load_failing(&db_path),
        )
    }

    const DB_VER: &str = "v1";

    fn load_failing(path: &Path) -> Result<Self, Error> {
        let mut serdb = BufReader::new(File::open(path)?);
        let mut ver = String::new();
        serdb.read_line(&mut ver)?;
        if ver.trim() != Self::DB_VER {
            Err(Error::Other(format!(
                "Not expected version for the database file: {ver}\nCheck the documentation on information how to migrate."
            )))
        } else {
            Ok(ron::de::from_reader(serdb)?)
        }
    }

    pub fn save(&self) -> Result<(), Error> {
        let xdg_dir = BaseDirectories::with_prefix("wallie");
        let db_path = xdg_dir.place_data_file("database.ron")?;
        let mut db_file = File::create(db_path)?;
        db_file.write_all(
            format!(
                "{}\n{}",
                Self::DB_VER,
                ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())?
            )
            .as_bytes(),
        )?;
        Ok(())
    }

    fn evaluate_rules(rules: &[Rule]) -> HashMap<Tag, (u32, u8)> {
        let mut min_level: u8 = 0;
        for rule in rules {
            if !rule.transparent && rule.level > min_level {
                min_level = rule.level;
            }
        }
        let applying_rules = rules.iter().filter(|rule| rule.level >= min_level);
        let mut tags: HashMap<Tag, (u32, u8)> = HashMap::new();
        for rule in applying_rules {
            let (tags_list, weight, level) = rule.load();
            for tag in tags_list {
                if tags.contains_key(&tag) {
                    if tags.get(&tag).unwrap().1 == level {
                        tags.get_mut(&tag).unwrap().0 += weight;
                    } else {
                        tags.insert(tag, (weight, level));
                    }
                } else {
                    tags.insert(tag, (weight, level));
                }
            }
        }

        tags
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Clone, Hash)]
pub struct Tag {
    pub name: String,
}

impl Tag {
    pub const fn new(name: String) -> Self {
        Self { name }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}

impl PartialEq<String> for Tag {
    fn eq(&self, other: &String) -> bool {
        self.name == *other
    }
}

impl PartialEq<Tag> for String {
    fn eq(&self, other: &Tag) -> bool {
        *self == other.name
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Hash, PartialEq, Eq)]
pub struct Wallpaper {
    name: String,
    path: PathBuf,
    pub tags: Vec<Tag>,
    r#type: WallpaperType,
}

impl Wallpaper {
    pub fn get_path(&self) -> &Path {
        &self.path
    }

    pub fn new(path: PathBuf, tags: Vec<Tag>) -> Self {
        Self {
            #[allow(clippy::unwrap_used)]
            name: path.file_name().unwrap().to_str().unwrap().to_string(),
            path,
            tags,
            r#type: WallpaperType::Picture,
        }
    }

    pub const fn new_with_name(name: String, path: PathBuf, tags: Vec<Tag>) -> Self {
        Self {
            name,
            path,
            tags,
            r#type: WallpaperType::Picture,
        }
    }
}

impl PartialEq<Path> for Wallpaper {
    fn eq(&self, other: &Path) -> bool {
        self.path == *other
    }
}

impl PartialEq<Wallpaper> for Path {
    fn eq(&self, other: &Wallpaper) -> bool {
        *self == other.path
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Hash, PartialEq, Eq)]
enum WallpaperType {
    Picture,
    Animation,
    Video,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Directory {
    pub tag: Tag,
    pub wallpapers: Vec<Wallpaper>,
}
