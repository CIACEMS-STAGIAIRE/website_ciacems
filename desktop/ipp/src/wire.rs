//! Codage binaire des messages IPP (RFC 8010) : en-tête, groupes d'attributs, données.

use crate::{Error, Result};

pub const OPERATION: u8 = 0x01;
pub const JOB: u8 = 0x02;
pub const END: u8 = 0x03;
pub const PRINTER: u8 = 0x04;

pub const INTEGER: u8 = 0x21;
pub const BOOLEAN: u8 = 0x22;
pub const ENUM: u8 = 0x23;
pub const TEXT: u8 = 0x41;
pub const NAME: u8 = 0x42;
pub const KEYWORD: u8 = 0x44;
pub const URI: u8 = 0x45;
pub const CHARSET: u8 = 0x47;
pub const LANGUAGE: u8 = 0x48;
pub const MIME: u8 = 0x49;

/// Un attribut et ses valeurs (même type pour toutes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attr {
    pub tag: u8,
    pub name: String,
    pub values: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub tag: u8,
    pub attrs: Vec<Attr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub version: (u8, u8),
    /// Opération dans une requête, statut dans une réponse.
    pub code: u16,
    pub request_id: u32,
    pub groups: Vec<Group>,
    pub data: Vec<u8>,
}

impl Attr {
    pub fn text(tag: u8, name: &str, value: &str) -> Self {
        Self::texts(tag, name, &[value])
    }

    pub fn texts(tag: u8, name: &str, values: &[&str]) -> Self {
        Self {
            tag,
            name: name.into(),
            values: values.iter().map(|v| v.as_bytes().to_vec()).collect(),
        }
    }

    pub fn int(tag: u8, name: &str, value: i32) -> Self {
        Self {
            tag,
            name: name.into(),
            values: vec![value.to_be_bytes().to_vec()],
        }
    }

    /// Valeurs textuelles (mots-clés, noms, URI…).
    pub fn strings(&self) -> Vec<String> {
        self.values
            .iter()
            .map(|v| String::from_utf8_lossy(v).into_owned())
            .collect()
    }

    /// Valeurs entières (entiers, énumérations) ; les autres sont ignorées.
    pub fn ints(&self) -> Vec<i32> {
        if self.tag != INTEGER && self.tag != ENUM {
            return Vec::new();
        }
        self.values
            .iter()
            .filter_map(|v| Some(i32::from_be_bytes(v.as_slice().try_into().ok()?)))
            .collect()
    }

    pub fn boolean(&self) -> Option<bool> {
        (self.tag == BOOLEAN)
            .then(|| self.values.first()?.first().map(|b| *b != 0))
            .flatten()
    }
}

impl Message {
    pub fn encode(&self) -> Vec<u8> {
        fn field(out: &mut Vec<u8>, bytes: &[u8]) {
            out.extend((bytes.len() as u16).to_be_bytes());
            out.extend(bytes);
        }
        let mut out = vec![self.version.0, self.version.1];
        out.extend(self.code.to_be_bytes());
        out.extend(self.request_id.to_be_bytes());
        for group in &self.groups {
            out.push(group.tag);
            for attr in &group.attrs {
                for (i, value) in attr.values.iter().enumerate() {
                    out.push(attr.tag);
                    field(&mut out, if i == 0 { attr.name.as_bytes() } else { b"" });
                    field(&mut out, value);
                }
            }
        }
        out.push(END);
        out.extend(&self.data);
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Message> {
        let bad = || Error::Protocol("réponse IPP illisible".into());
        let mut i = 0;
        let mut take = |n: usize| -> Result<&[u8]> {
            let part = bytes.get(i..i + n).ok_or_else(bad)?;
            i += n;
            Ok(part)
        };
        let head = take(8)?;
        let version = (head[0], head[1]);
        let code = u16::from_be_bytes([head[2], head[3]]);
        let request_id = u32::from_be_bytes([head[4], head[5], head[6], head[7]]);
        let mut groups: Vec<Group> = Vec::new();
        loop {
            let tag = take(1)?[0];
            if tag == END {
                break;
            }
            if tag < 0x10 {
                groups.push(Group {
                    tag,
                    attrs: Vec::new(),
                });
                continue;
            }
            let len = u16::from_be_bytes(take(2)?.try_into().unwrap()) as usize;
            let name = String::from_utf8_lossy(take(len)?).into_owned();
            let len = u16::from_be_bytes(take(2)?.try_into().unwrap()) as usize;
            let value = take(len)?.to_vec();
            let group = groups.last_mut().ok_or_else(bad)?;
            if name.is_empty() {
                group.attrs.last_mut().ok_or_else(bad)?.values.push(value);
            } else {
                group.attrs.push(Attr {
                    tag,
                    name,
                    values: vec![value],
                });
            }
        }
        let data = bytes[i..].to_vec();
        Ok(Message {
            version,
            code,
            request_id,
            groups,
            data,
        })
    }

    pub fn attr(&self, group: u8, name: &str) -> Option<&Attr> {
        self.groups
            .iter()
            .filter(|g| g.tag == group)
            .flat_map(|g| &g.attrs)
            .find(|a| a.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Message {
        Message {
            version: (2, 0),
            code: 0x000B,
            request_id: 7,
            groups: vec![
                Group {
                    tag: OPERATION,
                    attrs: vec![
                        Attr::text(CHARSET, "attributes-charset", "utf-8"),
                        Attr::text(LANGUAGE, "attributes-natural-language", "fr"),
                        Attr::texts(
                            KEYWORD,
                            "requested-attributes",
                            &["printer-state", "marker-levels"],
                        ),
                    ],
                },
                Group {
                    tag: JOB,
                    attrs: vec![
                        Attr::int(INTEGER, "copies", 3),
                        Attr::text(NAME, "job-name", "Lettre n° 12"),
                    ],
                },
            ],
            data: b"%PDF-1.4".to_vec(),
        }
    }

    #[test]
    fn codage_conforme_a_la_rfc() {
        let bytes = sample().encode();
        // Version, opération, identifiant, puis le premier groupe et le premier attribut.
        assert_eq!(&bytes[..9], &[2, 0, 0, 0x0B, 0, 0, 0, 7, OPERATION]);
        assert_eq!(&bytes[9..12], &[CHARSET, 0, 18]);
        assert_eq!(&bytes[12..30], b"attributes-charset");
        assert_eq!(&bytes[30..37], &[0, 5, b'u', b't', b'f', b'-', b'8']);
        // Une valeur supplémentaire a un nom vide.
        let extra = [KEYWORD, 0, 0, 0, 13];
        assert!(bytes.windows(5).any(|w| w == extra));
        assert!(bytes.ends_with(&[END, b'%', b'P', b'D', b'F', b'-', b'1', b'.', b'4']));
    }

    #[test]
    fn aller_retour() {
        let m = sample();
        let back = Message::decode(&m.encode()).unwrap();
        assert_eq!(back, m);
        assert_eq!(
            back.attr(OPERATION, "requested-attributes")
                .unwrap()
                .strings(),
            vec!["printer-state", "marker-levels"]
        );
        assert_eq!(back.attr(JOB, "copies").unwrap().ints(), vec![3]);
        assert_eq!(
            back.attr(JOB, "job-name").unwrap().strings(),
            vec!["Lettre n° 12"]
        );
        assert!(back.attr(PRINTER, "copies").is_none());
    }

    #[test]
    fn messages_tronques() {
        let bytes = sample().encode();
        for cut in [0, 5, 8, 10, 20, 33] {
            assert!(
                matches!(Message::decode(&bytes[..cut]), Err(Error::Protocol(_))),
                "coupé à {cut}"
            );
        }
        // Valeur supplémentaire sans attribut avant elle.
        assert!(
            Message::decode(&[
                2, 0, 0, 0, 0, 0, 0, 1, OPERATION, KEYWORD, 0, 0, 0, 1, b'x', END
            ])
            .is_err()
        );
    }

    #[test]
    fn booleens() {
        let a = Attr {
            tag: BOOLEAN,
            name: "printer-is-accepting-jobs".into(),
            values: vec![vec![1]],
        };
        assert_eq!(a.boolean(), Some(true));
        assert_eq!(Attr::int(ENUM, "printer-state", 3).ints(), vec![3]);
        assert_eq!(
            Attr::text(URI, "printer-uri", "ipp://x").ints(),
            Vec::<i32>::new()
        );
    }
}
