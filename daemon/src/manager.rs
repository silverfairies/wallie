/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use rand::rngs::SmallRng;
use sysinfo::{ProcessRefreshKind, RefreshKind, System};
use wallie_lib::{Error, communicate::Info, dataset::Database, dprint};

use crate::{
    dataset::{Heap, Simple, WallLoader},
    renderers::Renderer,
};

use std::{
    env::args,
    io::{self, ErrorKind},
    ops::Sub,
    path::{Path, PathBuf},
    str::FromStr,
    time::{Duration, Instant},
};

pub struct Manager {
    generator: SmallRng,
    last_change: State,
    current_wallpaper: Option<PathBuf>,
    mode: Box<dyn WallLoader>,
    sleep: Duration,
    renderer: Renderer,
    process_list: System,
}

#[derive(Clone, Copy)]
enum State {
    Playing(Instant),
    Paused(Duration),
}

impl State {
    pub fn pause(self) -> Self {
        if let State::Playing(instant) = self {
            Self::Paused(instant.elapsed())
        } else {
            self
        }
    }

    pub fn resume(self) -> Self {
        if let State::Paused(duration) = self {
            Self::Playing(Instant::now().sub(duration))
        } else {
            self
        }
    }
}

impl Manager {
    pub fn new_from_args() -> Result<Self, Error> {
        eprintln!("Constructs a new manager");
        let (mode, sleep, renderer) = Self::parse_arguments()?;
        eprintln!("Renderer: {}", renderer.clone().name());
        Ok(Self {
            mode,
            sleep,
            renderer,
            ..Default::default()
        })
    }

    pub fn run(&mut self) -> Result<(), Error> {
        eprintln!("Manager initialization");
        self.renderer = self.renderer.clone().auto(&mut self.process_list);
        eprintln!("Renderer: {}", self.renderer.name());
        let picture = &self.mode.next(&mut self.generator)?;
        dprint(format!("Initializing the renderer..."));
        let _ = self.renderer.spawn(picture, &mut self.process_list)?;
        Ok(())
    }

    fn parse_arguments() -> Result<(Box<dyn WallLoader>, Duration, Renderer), Error> {
        let arguments = args().collect::<Vec<String>>();
        let timing = if arguments.contains(&"-d".to_string()) {
            Duration::from_secs(
                u64::from_str(
                    arguments[arguments
                        .iter()
                        .position(|entry| entry == &"-d".to_string())
                        .unwrap()
                        + 1]
                    .as_str(),
                )
                .expect("Invalid sleep duration!"),
            )
        } else {
            Duration::from_secs(300)
        };
        let renderer = if arguments.contains(&"-r".to_string()) {
            match arguments[arguments
                .iter()
                .position(|entry| entry == &"-r".to_string())
                .unwrap()
                + 1]
            .as_str()
            {
                "awww" => Renderer::Awww,
                "swaybg" => Renderer::Swaybg,
                "plasma" => Renderer::Plasma,
                "feh" => Renderer::Feh,
                "auto" => Renderer::Auto,
                renderer => {
                    eprintln!("Invalid renderer: {}", renderer);
                    Renderer::Auto
                }
            }
        } else {
            Renderer::Auto
        };

        let mode: Box<dyn WallLoader> = if arguments.contains(&"--simple".to_string()) {
            Box::new(Simple::from_directory(PathBuf::from(
                arguments.last().expect("No directory provided!"),
            ))?)
        } else {
            eprintln!("Heap");
            Box::new(Heap::generate(Database::load()?))
        };
        Ok((mode, timing, renderer))
    }

    fn next(&mut self) -> Result<(), Error> {
        self.mode.reload_static()?;
        let new_wallpaper = self.mode.next(&mut self.generator)?;
        let exit = self.renderer.change(&new_wallpaper, &mut self.process_list);
        if let Err(e) = exit {
            eprintln!(
                "Some error while changing background happened: {}\nExpected wallpaper: {:#?}",
                e, new_wallpaper
            );
        } else if let Ok(e) = exit {
            if !e.success() {
                eprintln!(
                    "Some error while changing background happened: {:#?}",
                    e.code()
                );
            } else {
                self.current_wallpaper = Some(new_wallpaper);
            }
        }
        if let State::Playing(_) = self.last_change {
            self.last_change = State::Playing(Instant::now());
        }
        Ok(())
    }

    pub fn set_img(&mut self, new_wallpaper: &Path) -> Result<(), Error> {
        if !new_wallpaper.is_file() {
            Err(Error::Io(io::Error::new(
                ErrorKind::NotFound,
                format!("{new_wallpaper:?}"),
            )))
        } else {
            let exit = self.renderer.change(&new_wallpaper, &mut self.process_list);
            if let Err(e) = exit {
                eprintln!(
                    "Some error while changing background happened: {}\nExpected wallpaper: {:#?}",
                    e, new_wallpaper
                );
            } else if let Ok(e) = exit {
                if !e.success() {
                    eprintln!(
                        "Some error while changing background happened: {:#?}",
                        e.code()
                    );
                } else {
                    self.current_wallpaper = Some(new_wallpaper.to_path_buf());
                }
            }
            if let State::Playing(_) = self.last_change {
                self.last_change = State::Playing(Instant::now());
            }
            Ok(())
        }
    }

    pub fn init_pictures(&mut self) -> Result<(), Error> {
        self.mode.reload()
    }

    pub fn next_picture(&mut self, instant: bool) -> Result<(), Error> {
        if instant {
            self.next()
        } else if let State::Playing(instant) = self.last_change {
            if !instant.elapsed().saturating_sub(self.sleep).is_zero() {
                self.next()
            } else {
                Ok(())
            }
        } else {
            Ok(())
        }
    }

    pub fn get_info(&self) -> Info {
        let time_elapsed = if let State::Playing(instant) = self.last_change {
            instant.elapsed()
        } else if let State::Paused(duration) = self.last_change {
            duration
        } else {
            Duration::ZERO
        };
        Info {
            current_wallpaper: self.current_wallpaper.clone(),
            duration: self.sleep,
            time_left: self.sleep.saturating_sub(time_elapsed),
            playing: matches!(self.last_change, State::Playing(_)),
        }
    }

    pub fn pause(&mut self) {
        self.last_change = self.last_change.pause();
    }

    pub fn resume(&mut self) {
        self.last_change = self.last_change.resume();
    }

    pub fn toggle(&mut self) {
        self.last_change = if let State::Playing(_) = self.last_change {
            self.last_change.pause()
        } else {
            self.last_change.resume()
        }
    }

    pub fn set_mark(&mut self, mark: String) {
        _ = self.mode.set_mark(mark);
    }

    pub fn unset_mark(&mut self, mark: String) {
        _ = self.mode.unset_mark(mark);
    }
}

impl Default for Manager {
    fn default() -> Self {
        Self {
            generator: rand::make_rng(),
            last_change: State::Playing(Instant::now()),
            current_wallpaper: None,
            mode: Box::new(Heap::default()),
            sleep: Duration::from_secs(300),
            renderer: Renderer::Auto,
            process_list: System::new_with_specifics(
                RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing()),
            ),
        }
    }
}
