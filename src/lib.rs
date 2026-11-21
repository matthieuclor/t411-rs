#![doc = include_str!("../README.md")]

mod categories;
mod client;
mod error;
mod profile;
mod torrents;

pub use categories::{CategoriesApi, Category, OptionType, OptionValue, Subcategory};
pub use client::Client;
pub use error::Error;
pub use profile::{
    Class, ClassProgress, Download, Freeleech, Grade, Level, Profile, ProfileApi, Team, Transfer,
    TransferVolume, Voie, Voies, Zen,
};
pub use torrents::{Release, Releases, TmdbType, TorrentsApi, Upload};
