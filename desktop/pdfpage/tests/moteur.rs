//! Processus à part : le moteur ne doit pas avoir été chargé avant.

use std::path::Path;

use escl::Error;
use pdfpage::Renderer;

#[test]
fn moteur_introuvable() {
    let err = Renderer::load(Path::new("/nulle/part"))
        .err()
        .expect("doit échouer");
    assert!(
        matches!(&err, Error::Unsupported(m)
        if m == "Le moteur PDF de l'application est introuvable : réinstallez l'application."),
        "{err:?}"
    );
}

/// Sans dossier absolu, Windows chercherait la DLL ailleurs (dossier courant, PATH) : refusé.
#[test]
fn dossier_relatif_ou_vide_refuse() {
    for dir in ["", "pdfium", "./pdfium"] {
        let err = Renderer::load(Path::new(dir)).err().expect("doit échouer");
        assert!(
            matches!(&err, Error::Unsupported(m)
            if m == "Le moteur PDF de l'application est introuvable : réinstallez l'application."),
            "{dir}: {err:?}"
        );
    }
}
