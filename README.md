# Wallie

A (planned to be) powerful wallpaper manager for the Unix Desktop. It does not render wallpapers by itself, but allows to manage automatically switching wallpapers based on different rules and events.

<span style="color: gold">**IMPORTANT:**</span> Wallie is tested to work only on Linux (tested on Void Linux) and FreeBSD. It is not tested on any other \*nix systems, but may work and any test information is welcome. I will never try to port it for Windows, due to how different the systems work, although it may become compatible "accidentally", and contributions are welcome.

## The Idea

This wallpaper manager is created for people, who like their wallpaper change automatically, but are often annoyed by a white wallpaper at night. **Wallie** will use tags and rules for the pictures to be displayed at the correct time, as well as much more, like based on system state, started applications, time of year or weather.

### Implementation caveats

Not all declared here features are implemented.
Due to how every single person has their own wallpaper gallery, you would have to define tags and rules yourself. The goal of Wallie is to be able to streamline this process to be easy and not too long.

### How does it work?

There are four important parts:

1. Wallpapers
2. Tags
3. Rules
4. Events

#### Wallpapers

Wallpapers can be sourced from one directory. Technically, any files can be used, but wallpaper managers may have problems with showing them. <span style="color: gold">**IMPORTANT:**</span> Wallie does not yet check for the renderer's suported filetypes.

#### Tags

Each wallpaper needs to get assigned one or more tags to be found. E. g. "dark", "anime", "christmas".

#### Rules

Rules are the central feature of Wallie. Each rule has a condition, that could be time of day, month, running apps, some system state, a script or any other thing. List of tags defines which pictures are activated. Weight allows to make the picture come up more often. Level decides on which rule has priority in deciding the weight or can completely disable all lower rules with opacity toggle.

#### Events

Events are rules that change the wallpaper immidiately upon becoming true.

## Installation

### Binaries
There are no binary distributions provided yet. After the first stable version (after 1.0.0) you can help by including into your distribution's/operating system's binary repositories. You also need some wallpaper renderer, supported ones are listed below, but any that support terminal control may work.

### From Source
For unsupported platforms or latest features you can compile from source directly. Make sure to have git, cargo and some shell installed.
```sh
git clone https://codeberg.org/SilverFairies/wallie --depth 1
cd wallie
cargo build --release
```
To install into $HOME/.cargo:
```sh
cp target/release/{wallie,wallie-daemon} $HOME/.cargo/bin
```
or
```sh
cp target/release/{wallie,wallie-daemon} $HOME/bin
```

#### GUI
Early iced GUI can be compiled so:
```sh
cargo build --release --package wallie-gui-iced
```
To install into $HOME/.cargo:
```sh
cp target/release/wallie-gui-iced $HOME/.cargo/bin
```
or
```sh
cp target/release/wallie-gui-iced $HOME/bin
```

## Usage

### Daemon
Start the daemon with
```sh
wallie-daemon --simple /path/to/wallpaper/directory
```
This will parse the directory recursively for **all** files, including non-picture ones, which may lead to errors on the backend side. By default wallie will change the picture every 300 seconds. The duration can be changed with the -d flag specified in integer seconds.

### Available backends:
Can be specified with the -r flag
- awww
- swaybg
- plasma
- feh
- auto (Defaults to auto, which itself defaults to feh on X or swaybg if can not determine the current wallpaper renderer.)

### CLI Interface
Help for `wallie` is available:
```sh
wallie help
```

### GUI Interface
Early iced GUI is available as `wallie-gui-iced`. It is actively under development and is not yet properly optimized, so people with big wallpaper galleries can profit from `--no-thumbnails` to skip the generation of thumbnails.

## Roadmap/Planned Features

- Rule based timed random wallpapers
- Event driven immidiate wallpaper changes
- GUI configuration

### Planned official support of wallpaper renderer backends
- [awww](https://codeberg.org/LGFae/awww) ✔
- [swaybg](https://github.com/swaywm/swaybg) ✔
- [mpvpaper](https://github.com/GhostNaN/mpvpaper)
- Whatever KDE-Plasma does ✔
- COSMIC
- WindowMaker
- feh ✔
- XDG Desktop Portal Wallpaper (for GNOME, Deepin, KDE Plasma, Phosh and Cinnamon)
- <span style="color: cornflowerblue">This list can be extended! Requests in issues or PRs are welcome</span>

## Contributing

Pull requests are welcome. For major changes, please open an issue first to discuss what you would like to change.

### AI/LLM Usage
No Generative AI/LLM was, is being and will ever be used in this project. Any pull requests written with help of generative AI/LLMs for any purposes will be rejected.

## License

All parts of this Software are licensed under the conditions of the [GNU General Public License v3 or later](https://www.gnu.org/licenses/gpl-3.0.html) as described in [COPYING](./COPYING).

Although the GNU GPLv3 or later itself is under the copyright of the Free Software Foundation, the copyright to the Software and the singular files is held by the holders as stated at the top of the applicable files.
