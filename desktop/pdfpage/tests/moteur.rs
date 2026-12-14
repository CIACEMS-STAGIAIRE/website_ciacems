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
