use std::{
    collections::HashMap,
    fmt::{self, Display},
    fs::{File, read_to_string},
    io::Write,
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
}

impl Database {
    #[allow(unused)]
    pub fn from_directories(path: PathBuf) -> Result<Self, Error> {
        Err(Error::NotImplemented)
    }

    ///Returns the new wallpapers and distribution for them, but only if the active rules changed
    pub fn get_walls(
        &self,
        current_rules: &Vec<Rule>,
    ) -> Option<(Vec<Wallpaper>, Vec<u32>, Vec<Rule>)> {
        eprintln!("Getting new wallpaperset");
        let mut changed = false;
        let new_rules = self
            .rules
            .iter()
            .filter_map(|rule| {
                if rule.is_true() {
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
            let tags = self.evaluate_rules(&new_rules);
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
    pub fn load() -> Self {
        let xdg_dir = BaseDirectories::with_prefix("wallie");
        if let Some(db_path) = xdg_dir.find_data_file("database.ron") {
            if let Ok(db) = Self::load_failing(db_path) {
                db
            } else {
                Self {
                    ..Default::default()
                }
            }
        } else {
            Self {
                ..Default::default()
            }
        }
    }

    fn load_failing(path: PathBuf) -> Result<Self, Error> {
        Ok(ron::from_str(read_to_string(path)?.as_str())?)
    }

    pub fn save(&self) -> Result<(), Error> {
        let xdg_dir = BaseDirectories::with_prefix("wallie");
        let db_path = xdg_dir.place_data_file("database.ron")?;
        let mut db_file = File::create(db_path)?;
        db_file.write_all(
            ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())?.as_bytes(),
        )?;
        Ok(())
    }

    fn evaluate_rules(&self, rules: &Vec<Rule>) -> HashMap<Tag, (u32, u8)> {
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
    pub fn new(name: String) -> Self {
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
            name: path.file_name().unwrap().to_str().unwrap().to_string(),
            path,
            tags,
            r#type: WallpaperType::Picture,
        }
    }

    pub fn new_with_name(name: String, path: PathBuf, tags: Vec<Tag>) -> Self {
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
