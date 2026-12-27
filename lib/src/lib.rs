/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

/*!
A library to build gui or other interfaces to wallie-daemon.
*/
//#![warn(missing_docs)]
use std::io;

use thiserror::Error;

pub mod communicate;
pub mod dataset;
pub mod renderer;
pub mod rules;

#[doc(hidden)]
#[cfg(debug_assertions)]
#[inline]
pub fn dprint(print: String) {
    eprintln!("{}", print);
}

#[allow(dead_code)]
#[doc(hidden)]
#[cfg(not(debug_assertions))]
#[inline]
pub fn dprint(_print: String) {
    ()
}

/**Error enum for all posible errors from the library*/
#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Ron(#[from] ron::Error),
    #[error(transparent)]
    RonSpanned(#[from] ron::error::SpannedError),
    #[error("Action not allowed. {0}")]
    NotAllowed(String),
    #[error("Not yet implemented!")]
    NotImplemented,
    #[error("Unknown error encountered!")]
    Unknown,
    #[error("{0}")]
    Other(String),
}
