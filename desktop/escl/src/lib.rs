//! Client eSCL (AirScan, Mopria) pour numériser depuis l'imprimante du bureau,
//! et assemblage des pages JPEG reçues en un seul PDF.
//!
//! Seules les adresses du réseau local sont acceptées : l'application de bureau
//! n'expose ce client qu'à l'ERP, et il ne doit pas servir à joindre autre chose.

mod address;
mod caps;
mod client;
mod pdf;

pub use address::base_url;
pub use caps::{Capabilities, SourceCaps, Status, parse_capabilities, parse_status};
pub use client::{Color, Scanner, Settings, Source};
pub use pdf::{Page, jpeg_info, to_pdf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "Adresse refusée : « {0} ». Indiquez l'adresse de l'imprimante sur le réseau du bureau, par exemple 192.168.1.4."
    )]
    Address(String),
    #[error(
        "L'imprimante ne répond pas ({0}). Vérifiez qu'elle est allumée et connectée au même Wi-Fi que ce poste."
    )]
    Unreachable(String),
    #[error("Le chargeur est vide : placez les feuilles dans le bac, face imprimée vers le haut.")]
    FeederEmpty,
    #[error("L'imprimante est occupée. Réessayez dans un instant.")]
    Busy,
    #[error("{0}")]
    Unsupported(String),
    #[error("Réponse inattendue de l'imprimante : {0}")]
    Protocol(String),
    #[error("Impression annulée.")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, Error>;
