/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use std::{
    collections::HashSet,
    io::{self, ErrorKind},
    path::PathBuf,
};

use rand::{
    distr::{Distribution, weighted::WeightedIndex},
    rngs::SmallRng,
};
use wallie_lib::{
    Error,
    dataset::{Database, Wallpaper},
    dprint,
    rules::Rule,
};

#[derive(Clone)]
pub struct Heap {
    wallpapers: Vec<Wallpaper>,
    distribution: Option<WeightedIndex<u32>>,
    database: Database,
    current_rules: Vec<Rule>,
    marks: HashSet<String>,
}

impl WallLoader for Heap {
    fn next(&mut self, generator: &mut SmallRng) -> Result<PathBuf, Error> {
        dprint("Fetching a new wallpaper".to_string());
        if let Some((wallpapers, distr, current_rules)) = self.database.get_walls(
            &self.current_rules,
            &self.marks.iter().cloned().collect::<Vec<String>>(),
        ) {
            eprintln!("reloaded!");
            self.wallpapers = wallpapers;
            self.current_rules = current_rules;
            self.distribution = WeightedIndex::new(distr).ok();
            dprint(format!(
                "Current state:\n{:#?}\n{:#?}",
                self.wallpapers, self.current_rules
            ));
        } else {
            dprint(format!(
                "No reload happened! Current state:\n{:#?}\n{:#?}",
                self.wallpapers, self.current_rules
            ));
        }
        if let Some(distribution) = self.distribution.to_owned() {
            let mut new_wallpaper = self.wallpapers[distribution.sample(generator)].to_owned();
            for _ in 0..24 {
                if new_wallpaper.get_path().is_file() {
                    break;
                } else {
                    eprintln!(
                        "Some files were deleted or moved. Not found: {}. Please regenerate the dabase for this warning to go away.",
                        new_wallpaper.get_path().to_str().unwrap()
                    );
                    new_wallpaper = self.wallpapers[distribution.sample(generator)].to_owned();
                }
            }
            Ok(new_wallpaper.get_path().to_path_buf())
        } else {
            Ok(self
                .wallpapers
                .first()
                .ok_or(io::Error::new(
                    ErrorKind::NotFound,
                    "No valid picture found.",
                ))?
                .get_path()
                .to_path_buf())
        }
    }

    fn reload(&mut self) -> Result<(), Error> {
        let database = Database::load()?;
        if !database.wallpapers.is_empty() {
            self.database = database;
        }
        Ok(())
    }

    fn reload_static(&mut self) -> Result<(), Error> {
        self.reload()
    }

    fn set_mark(&mut self, mark: String) -> Result<(), Error> {
        if self.database.marks.contains(&mark) {
            self.marks.insert(mark);
            Ok(())
        } else {
            Err(Error::Io(io::Error::new(
                ErrorKind::NotFound,
                format!("Not a mark contained in the database: {mark}"),
            )))
        }
    }

    fn unset_mark(&mut self, mark: String) -> Result<(), Error> {
        if self.marks.remove(&mark) {
            Ok(())
        } else {
            Err(Error::Io(io::Error::new(
                ErrorKind::NotFound,
                format!("Not a currently applied mark: {mark}"),
            )))
        }
    }
}

impl Heap {
    pub fn generate(database: Database) -> Self {
        Self {
            database,
            ..Default::default()
        }
    }
}

#[allow(clippy::derivable_impls)]
impl Default for Heap {
    fn default() -> Self {
        Self {
            wallpapers: Vec::new(),
            distribution: None,
            database: Database::default(),
            current_rules: Vec::new(),
            marks: HashSet::new(),
        }
    }
}

pub trait WallLoader {
    ///Get next wallpaper
    fn next(&mut self, generator: &mut SmallRng) -> Result<PathBuf, Error>;
    ///Reload the database
    fn reload(&mut self) -> Result<(), Error>;
    ///No clue what this one means
    fn reload_static(&mut self) -> Result<(), Error>;
    fn set_mark(&mut self, mark: String) -> Result<(), Error>;
    fn unset_mark(&mut self, mark: String) -> Result<(), Error>;
}

pub struct Simple {
    wallpaper_directories: Vec<PathBuf>,
    wallpapers: Vec<PathBuf>,
    distribution: WeightedIndex<u32>,
}

impl WallLoader for Simple {
    fn next(&mut self, generator: &mut SmallRng) -> Result<PathBuf, Error> {
        let new_wallpaper = self.wallpapers[self.distribution.sample(generator)].to_owned();
        if !new_wallpaper.is_file() {
            eprintln!(
                "Some files were deleted or moved. Not found: {}",
                new_wallpaper.to_str().unwrap()
            );
            self.reload()?;
            self.next(generator)
        } else {
            Ok(new_wallpaper)
        }
    }

    fn reload(&mut self) -> Result<(), Error> {
        self.wallpapers.clear();
        let mut distr = Vec::new();
        for directory in self.wallpaper_directories.clone() {
            let (mut picbuf, mut distbuf) = Self::parse_directory_recursive(directory)?;
            self.wallpapers.append(&mut picbuf);
            distr.append(&mut distbuf);
        }
        self.distribution = WeightedIndex::new(distr.iter()).unwrap();
        Ok(())
    }

    fn reload_static(&mut self) -> Result<(), Error> {
        Ok(())
    }

    fn set_mark(&mut self, _mark: String) -> Result<(), Error> {
        Ok(())
    }
    fn unset_mark(&mut self, _mark: String) -> Result<(), Error> {
        Ok(())
    }
}

impl Simple {
    pub fn from_directory(path: PathBuf) -> Result<Self, Error> {
        let mut output = Self {
            wallpaper_directories: vec![path],
            wallpapers: Vec::new(),
            distribution: WeightedIndex::new([1_u32].iter()).unwrap(),
        };
        output.reload()?;
        Ok(output)
    }

    fn parse_directory_recursive(directory: PathBuf) -> Result<(Vec<PathBuf>, Vec<u32>), Error> {
        let entries = directory.read_dir()?;
        let mut pictures = Vec::<PathBuf>::new();
        let mut distribution = Vec::<u32>::new();
        for entry in entries {
            let picture = entry?.path();
            if picture.is_file() {
                pictures.push(picture);
                distribution.push(1);
            } else {
                let (mut picbuf, mut distbuf) = Self::parse_directory_recursive(picture)?;
                pictures.append(&mut picbuf);
                distribution.append(&mut distbuf);
            }
        }
        Ok((pictures, distribution))
    }
}
