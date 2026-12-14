use roxmltree::{Document, Node};
use serde::Serialize;

use crate::{Error, Result};

/// Ce que sait faire une source (vitre ou chargeur).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceCaps {
    /// Résolutions en dpi, croissantes.
    pub resolutions: Vec<u32>,
    /// Modes eSCL : `RGB24`, `Grayscale8`, `BlackAndWhite1`.
    pub color_modes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Capabilities {
    pub make_and_model: String,
    pub platen: Option<SourceCaps>,
    pub feeder: Option<SourceCaps>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// `Idle`, `Processing`, `Testing`, `Stopped` ou `Down`.
    pub state: String,
    /// `ScannerAdfLoaded`, `ScannerAdfEmpty`… absent sans chargeur.
    pub adf_state: Option<String>,
}

/// Les éléments eSCL sont repérés par leur nom local : les préfixes varient d'un fabricant à l'autre.
fn named<'a, 'i>(node: Node<'a, 'i>, name: &'a str) -> impl Iterator<Item = Node<'a, 'i>> + 'a {
    node.descendants()
        .filter(move |n| n.is_element() && n.tag_name().name() == name)
}

fn text(node: Node, name: &str) -> Option<String> {
    named(node, name)
        .next()
        .and_then(|n| n.text())
        .map(|t| t.trim().to_string())
}

fn root<'i>(doc: &'i Document<'i>, name: &str) -> Result<Node<'i, 'i>> {
    let root = doc.root_element();
    if root.tag_name().name() == name {
        Ok(root)
    } else {
        Err(Error::Protocol(format!("{name} attendu")))
    }
}

fn parse(xml: &str) -> Result<Document<'_>> {
    Document::parse(xml).map_err(|e| Error::Protocol(format!("XML illisible ({e})")))
}

fn source(node: Option<Node>) -> Option<SourceCaps> {
    let node = node?;
    let mut resolutions: Vec<u32> = named(node, "DiscreteResolution")
        .filter_map(|r| text(r, "XResolution")?.parse().ok())
        .collect();
    resolutions.sort_unstable();
    resolutions.dedup();
    let mut color_modes: Vec<String> = Vec::new();
    for mode in named(node, "ColorMode").filter_map(|n| n.text()) {
        if !color_modes.iter().any(|m| m == mode.trim()) {
            color_modes.push(mode.trim().to_string());
        }
    }
    Some(SourceCaps {
        resolutions,
        color_modes,
    })
}

pub fn parse_capabilities(xml: &str) -> Result<Capabilities> {
    let doc = parse(xml)?;
    let root = root(&doc, "ScannerCapabilities")?;
    Ok(Capabilities {
        make_and_model: text(root, "MakeAndModel").unwrap_or_default(),
        platen: source(named(root, "PlatenInputCaps").next()),
        feeder: source(named(root, "AdfSimplexInputCaps").next()),
    })
}

pub fn parse_status(xml: &str) -> Result<Status> {
    let doc = parse(xml)?;
    let root = root(&doc, "ScannerStatus")?;
    let state = text(root, "State").ok_or_else(|| Error::Protocol("état absent".into()))?;
    Ok(Status {
        state,
        adf_state: text(root, "AdfState"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_capacites_de_la_4200() {
        let c = parse_capabilities(include_str!("../tests/fixtures/caps-4200.xml")).unwrap();
        assert_eq!(c.make_and_model, "HP DeskJet Ink Advantage 4200 series");
        let platen = c.platen.unwrap();
        assert_eq!(platen.resolutions, vec![75, 100, 200, 300, 600, 1200]);
        assert_eq!(
            platen.color_modes,
            vec!["BlackAndWhite1", "Grayscale8", "RGB24"]
        );
        let feeder = c.feeder.unwrap();
        assert_eq!(feeder.resolutions, vec![75, 200, 300]);
        assert_eq!(feeder.color_modes, vec!["Grayscale8", "RGB24"]);
    }

    #[test]
    fn sans_chargeur_et_xml_invalide() {
        let xml = r#"<scan:ScannerCapabilities xmlns:scan="http://schemas.hp.com/imaging/escl/2011/05/03"
            xmlns:pwg="http://www.pwg.org/schemas/2010/12/sm"><pwg:MakeAndModel>X</pwg:MakeAndModel></scan:ScannerCapabilities>"#;
        let c = parse_capabilities(xml).unwrap();
        assert_eq!((c.platen, c.feeder), (None, None));
        assert!(matches!(
            parse_capabilities("<html>"),
            Err(Error::Protocol(_))
        ));
    }

    #[test]
    fn lit_l_etat() {
        let xml = r#"<?xml version="1.0"?><scan:ScannerStatus xmlns:scan="http://schemas.hp.com/imaging/escl/2011/05/03"
            xmlns:pwg="http://www.pwg.org/schemas/2010/12/sm"><pwg:Version>2.63</pwg:Version><pwg:State>Idle</pwg:State>
            <scan:AdfState>ScannerAdfEmpty</scan:AdfState></scan:ScannerStatus>"#;
        assert_eq!(
            parse_status(xml).unwrap(),
            Status {
                state: "Idle".into(),
                adf_state: Some("ScannerAdfEmpty".into())
            }
        );
    }
}
