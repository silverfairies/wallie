/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/
//!Different wallpaper renderer interfaces.
use std::{
    env, fmt,
    path::Path,
    process::{Child, Command},
    str::FromStr,
    thread::sleep,
    time::Duration,
};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

use crate::Error;

///A passthrough Wallpaper renderer interface, which automaticaly tries to detect an applicable wallpaper renderer interface on `Auto::initialize()`.
///Constructed with Auto::default()
pub struct Auto(Option<Box<dyn Renderer>>);
///Wallpaper renderer inerface for AWWW
pub struct Awww;
///Wallpaper renderer interface for swaybg. Used as a fallback for non-X11 enviornments.
///Constructed with Swaybg::new()
pub struct Swaybg(Option<Child>);
///Wallpaper renderer interface for KDE Plasma.
pub struct Plasma;
///Wallpaper renderer interface for feh. Used as a fallback for X11 enviornments.
pub struct Feh;

///General trait for all the wallpaper renderer interfaces
///# Possible future additions
/**```rust
fn is_initialized(&self) -> bool {}; //Whether the renderer interface was initialized
fn probe(&self, process_list: &mut System) -> bool {}; //Whether the renderer is still properly running
```
 */
pub trait Renderer: fmt::Display {
    /**Function to change the current wallpaper.
     *
     * # Errors
     * May error on abscence of a requiered executable binary
     */
    fn change(&mut self, picture: &Path) -> Result<(), Error>;
    /**Initializes the wallpaper renderer.
     *
     * This Function does not check for whether the renderer got initialized successfuly as well as some of implementations may just display a message to stderr because they represent some larger enviornment like a full desktop enviornment.
     *
     * # Errors
     * May error on abscence of a requiered executable binary
     */
    #[must_use]
    fn initialize(&mut self, picture: &Path, process_list: &mut System) -> Result<(), Error>;
    /**Returns a `Box` reference to a constructed but not initialized instance of the interface, but only if the conditions for it are met.
     */
    #[rustfmt::skip]
    fn detect(process_list: &mut System) -> Option<Box<dyn Renderer>> where Self: Sized;
    #[rustfmt::skip]
    fn new() -> Self where Self: Sized;
}

impl fmt::Display for Auto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(renderer) = &self.0 {
            renderer.fmt(f)
        } else {
            write!(f, "Auto")
        }
    }
}

impl Renderer for Auto {
    fn change(&mut self, picture: &Path) -> Result<(), Error> {
        self.0.as_mut().map_or(
            Err(Error::Other(
                String::from_str("Failed to initialize renderer.").unwrap(),
            )),
            |renderer| renderer.change(picture),
        )
    }

    fn initialize(&mut self, picture: &Path, process_list: &mut System) -> Result<(), Error> {
        /*
        let possible_renderers = vec![
            LazyCell::new(|| Awww::detect(process_list)),
            LazyCell::new(|| Swaybg::detect(process_list)),
        ];
        self.0 = iter
            .iter()
            .find(|renderer| renderer.is_some())
            .map_or_default(|renderer_celled| renderer_celled.take());
        */
        self.0 = if process_list
            .processes_by_exact_name("awww-daemon".as_ref())
            .next()
            .is_some()
        {
            Some(Box::new(Awww))
        } else if env::var("XDG_SESSION_DESKTOP").is_ok_and(|var| var == "KDE") {
            Some(Box::new(Plasma))
        } else if env::var("DISPLAY").is_ok() && env::var("WAYLAND_DISPLAY").is_err() {
            Some(Box::new(Feh))
        } else {
            Swaybg::detect(process_list)
        };
        self.0
            .as_mut()
            .expect("Auto initialization failed.")
            .initialize(picture, process_list)?;
        Ok(())
    }

    fn detect(_process_list: &mut System) -> Option<Box<dyn Renderer>> {
        None
    }

    fn new() -> Self
    where
        Self: Sized,
    {
        Auto(None)
    }
}

impl fmt::Display for Awww {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "awww")
    }
}

impl Renderer for Awww {
    fn change(&mut self, picture: &Path) -> Result<(), Error> {
        Command::new("awww").arg("img").arg(picture).status()?;
        Ok(())
    }

    fn initialize(&mut self, _picture: &Path, process_list: &mut System) -> Result<(), Error> {
        if process_list
            .processes_by_exact_name("awww-daemon".as_ref())
            .next()
            .is_none()
        {
            Command::new("awww-daemon").spawn()?;
        }
        Ok(())
    }

    fn detect(process_list: &mut System) -> Option<Box<dyn Renderer>>
    where
        Self: Sized,
    {
        if process_list
            .processes_by_exact_name("awww-daemon".as_ref())
            .next()
            .is_some()
        {
            Some(Box::new(Awww))
        } else {
            None
        }
    }

    fn new() -> Self
    where
        Self: Sized,
    {
        Awww
    }
}

impl fmt::Display for Swaybg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "swaybg")
    }
}

impl Renderer for Swaybg {
    fn change(&mut self, picture: &Path) -> Result<(), Error> {
        let child = Command::new("swaybg").arg("-i").arg(picture).spawn()?;
        sleep(Duration::from_millis(200));
        self.0
            .as_mut()
            .map_or(Ok(()), |old_swaybg| old_swaybg.kill())?;
        self.0 = Some(child);
        Ok(())
    }

    fn initialize(&mut self, picture: &Path, process_list: &mut System) -> Result<(), Error> {
        process_list.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        if let Some(process) = process_list
            .processes_by_exact_name("swaybg".as_ref())
            .next()
        {
            process.kill();
        }
        self.0 = Some(Command::new("swaybg").arg("-i").arg(picture).spawn()?);
        Ok(())
    }

    fn detect(_process_list: &mut System) -> Option<Box<dyn Renderer>>
    where
        Self: Sized,
    {
        Some(Box::new(Swaybg(None)))
    }

    fn new() -> Self
    where
        Self: Sized,
    {
        Swaybg(None)
    }
}

impl fmt::Display for Plasma {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KDE Plasma")
    }
}

impl Renderer for Plasma {
    fn change(&mut self, picture: &Path) -> Result<(), Error> {
        Command::new("plasma-apply-wallpaperimage")
            .arg(picture)
            .status()?;
        Ok(())
    }

    fn initialize(&mut self, _picture: &Path, _process_list: &mut System) -> Result<(), Error> {
        eprintln!(
            "No need to initialize KDE Plasma. If it isn't started at this point, then I don't know."
        );
        Ok(())
    }

    fn detect(_process_list: &mut System) -> Option<Box<dyn Renderer>>
    where
        Self: Sized,
    {
        if env::var("XDG_SESSION_DESKTOP").is_ok_and(|var| var == "KDE") {
            Some(Box::new(Plasma))
        } else {
            None
        }
    }

    fn new() -> Self
    where
        Self: Sized,
    {
        Plasma
    }
}

impl fmt::Display for Feh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "feh")
    }
}

impl Renderer for Feh {
    fn change(&mut self, picture: &Path) -> Result<(), Error> {
        Command::new("feh")
            .args(["--bg-fill", "--no-fehbg"])
            .arg(picture)
            .status()?;
        Ok(())
    }

    fn initialize(&mut self, picture: &Path, _process_list: &mut System) -> Result<(), Error> {
        self.change(picture)
    }

    fn detect(_process_list: &mut System) -> Option<Box<dyn Renderer>>
    where
        Self: Sized,
    {
        if env::var("DISPLAY").is_ok() && env::var("WAYLAND_DISPLAY").is_err() {
            Some(Box::new(Feh))
        } else {
            None
        }
    }

    fn new() -> Self
    where
        Self: Sized,
    {
        Feh
    }
}
