/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use std::{
    env,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    process::{self, Command, ExitStatus},
    str::FromStr,
    thread::sleep,
    time::Duration,
};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Clone)]
pub enum Renderer {
    ///Infers the type of renderer at launch by either finding one, that already runs, or defaulting to `Renderer::Awww`.
    Auto, //TODO: Add a configuration option
    Awww,
    Swaybg,
    ///A not yet implemented interface to cosmic-bg
    #[allow(unused)]
    Cosmic, //TODO: something like `sed -i "s|source: Path(\"[^\"]*\"|source: Path(\"/home/argentum/Pictures/Wallpapers/wallpaper.png\"|" ~/.config/cosmic/com.system76.CosmicBackground/v1/all` but in Rust. Maybe use serde ron? Once the support for multiple outputs is added to wallie, use `output.[$name]` instead of `all` and requiering same-on-all set to true.
    ///Interface to KDE Plasma's background manager
    Plasma,
    ///An interface to feh. Acts as the default for X (When DISPLAY present, but not WAYLAND_DISPLAY)
    Feh,
    ///A not yet implemented interface to wmsetbg of WindowMaker
    #[allow(unused)]
    WindowMaker, //TODO: `wmsetbg {img}`
    ///A not yet implemented interface to IceWM
    #[allow(unused)]
    IceWM, //TODO: `icewmbg -p -i {img}`
    #[allow(unused)]
    Other(PathBuf, Vec<String>),
}

impl Renderer {
    pub fn name(&self) -> String {
        match self {
            Renderer::Awww => String::from_str("awww").unwrap(),
            Renderer::Swaybg => String::from_str("swaybg").unwrap(),
            Renderer::Cosmic => String::from_str("COSMIC").unwrap(),
            Renderer::Plasma => String::from_str("KDE Plasma").unwrap(),
            Renderer::Feh => String::from_str("feh").unwrap(),
            _ => String::from_str("something is not right").unwrap(),
        }
    }

    pub fn auto(self, process_list: &mut System) -> Self {
        if let Renderer::Auto = self {
            if process_list
                .processes_by_exact_name("awww-daemon".as_ref())
                .next()
                .is_some()
            {
                Renderer::Awww
            } else if env::var("XDG_SESSION_DESKTOP").is_ok_and(|var| var == "KDE") {
                Renderer::Plasma
            } else if env::var("DISPLAY").is_ok() && env::var("WAYLAND_DISPLAY").is_err() {
                Renderer::Feh
            } else {
                Renderer::Swaybg
            }
        } else {
            self
        }
    }

    pub fn change(
        &self,
        picture: &Path,
        process_list: &mut System,
    ) -> Result<process::ExitStatus, io::Error> {
        let _ = self.spawn(picture, process_list)?;
        match self {
            Renderer::Awww => {
                spawn_detached("awww", vec!["img", picture.to_str().unwrap()])?;
                Ok(ExitStatus::default())
            }
            Renderer::Swaybg => {
                spawn_detached("swaybg", vec!["-i", picture.to_str().unwrap()])?;
                sleep(Duration::from_millis(100));
                if let Some(process) = process_list
                    .processes_by_exact_name("swaybg".as_ref())
                    .next()
                {
                    process.kill();
                }
                Ok(process::ExitStatus::default())
            }
            Renderer::Plasma => spawn(
                "plasma-apply-wallpaperimage",
                vec![picture.to_str().unwrap()],
            ),
            Renderer::Feh => {
                spawn_detached(
                    "feh",
                    vec!["--bg-fill", "--no-fehbg", picture.to_str().unwrap()],
                )?;
                Ok(process::ExitStatus::default())
            }
            Renderer::Cosmic | Renderer::WindowMaker | Renderer::IceWM => todo!(),
            Renderer::Other(path, args) => Command::new(path.to_str().unwrap())
                .args(
                    [
                        args.as_slice(),
                        vec![picture.to_str().unwrap().to_string()].as_slice(),
                    ]
                    .concat(),
                )
                .status(),
            Renderer::Auto => Err(io::Error::new(
                ErrorKind::Unsupported,
                "Renderer not initialized!",
            )),
        }
    }

    pub fn spawn(
        &self,
        picture: &Path,
        process_list: &mut System,
    ) -> Result<process::ExitStatus, io::Error> {
        process_list.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        match self {
            Renderer::Awww => {
                if process_list
                    .processes_by_exact_name("awww-daemon".as_ref())
                    .next()
                    .is_none()
                {
                    spawn_detached("awww-daemon", vec![])?;
                }
                Ok(process::ExitStatus::default())
            }
            Renderer::Swaybg => {
                if process_list
                    .processes_by_exact_name("swaybg".as_ref())
                    .next()
                    .is_none()
                {
                    spawn_detached("swaybg", vec!["-i", picture.to_str().unwrap()])?;
                }
                Ok(process::ExitStatus::default())
            }
            Renderer::Feh => {
                spawn_detached(
                    "feh",
                    vec!["--bg-fill", "--no-fehbg", picture.to_str().unwrap()],
                )?;
                Ok(process::ExitStatus::default())
            }
            Renderer::Cosmic | Renderer::WindowMaker | Renderer::IceWM => todo!(),
            Renderer::Plasma => {
                eprintln!(
                    "No need to initialize KDE Plasma. If it isn't started at this point, then I don't know."
                );
                Ok(process::ExitStatus::default())
            }
            Renderer::Other(_, _) => {
                Ok(process::ExitStatus::default())
                /*
                Command::new(path.to_str().unwrap())
                    .args(
                        [
                            args.as_slice(),
                            vec![picture.to_str().unwrap().to_string()].as_slice(),
                        ]
                        .concat(),
                    )
                    .status()
                */
            }
            Renderer::Auto => Err(io::Error::new(
                ErrorKind::Unsupported,
                "Renderer not initialized!",
            )),
        }
    }

    #[allow(unused)]
    pub fn kill(&self) -> Result<process::ExitStatus, io::Error> {
        match self {
            Renderer::Awww => Ok(process::ExitStatus::default()), //Command::new("/bin/awww").arg("kill").status(),
            Renderer::Swaybg => Ok(process::ExitStatus::default()), //Command::new("/bin/pkill").arg("swaybg").status(),
            Renderer::Cosmic => {
                eprintln!(
                    "As cosmic-bg is a part of the COSMIC Desktop Enviernment, killing it is pointless. If you do actualy need to kill it, please do that manualy with pkill cosmic-bg."
                );
                Ok(process::ExitStatus::default())
            }
            Renderer::Plasma => {
                eprintln!(
                    "As wallpapers on KDE Plasma are a part of KDE Plasma, we have no control over their runtime."
                );
                Ok(process::ExitStatus::default())
            }
            Renderer::Feh | Renderer::WindowMaker | Renderer::IceWM => todo!(),
            Renderer::Other(path, _) => Command::new("/bin/pkill")
                .arg(path.to_str().unwrap().to_string().split_off(5))
                .status(),
            Renderer::Auto => Err(io::Error::new(
                ErrorKind::Unsupported,
                "Renderer not initialized!",
            )),
        }
    }
}

fn spawn(program: &str, args: Vec<&str>) -> Result<process::ExitStatus, io::Error> {
    match Command::new(program).args(args.clone()).status() {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            match Command::new(format!("/bin/{}", program))
                .args(args.clone())
                .status()
            {
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    Command::new(format!("/usr/local/bin/{}", program))
                        .args(args)
                        .status()
                }
                smth => smth,
            }
        }
        smth => smth,
    }
}

fn spawn_detached(program: &str, args: Vec<&str>) -> Result<(), io::Error> {
    if let Err(error) = Command::new(program).args(args.clone()).spawn() {
        if error.kind() == ErrorKind::NotFound {
            if let Err(error) = Command::new(format!("/bin/{}", program))
                .args(args.clone())
                .spawn()
            {
                if error.kind() == ErrorKind::NotFound {
                    Command::new(format!("/usr/local/bin/{}", program))
                        .args(args)
                        .spawn()?;
                } else {
                    return Err(error);
                }
            }
        } else {
            return Err(error);
        }
    }
    Ok(())
}
