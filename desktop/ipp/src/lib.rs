//! Impression sur l'imprimante du bureau par IPP (le protocole d'AirPrint et Mopria).
//! Mêmes règles d'adresse que le scanner : réseau local seulement.

mod client;
pub mod raster;
pub mod wire;

pub use client::{Ink, PrintOptions, Printer, PrinterInfo};
pub use escl::{Error, Result};
pub use wire::{Attr, Group, Message};
