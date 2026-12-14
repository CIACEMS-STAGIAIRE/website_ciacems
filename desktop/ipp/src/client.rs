use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use bytes::Bytes;
use futures_util::{StreamExt, stream};
use serde::{Deserialize, Serialize};
use tokio_util::io::ReaderStream;

use crate::wire::{self, Attr, Group, Message};
use crate::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ink {
    pub name: String,
    /// En pourcentage ; négatif si l'imprimante ne le sait pas.
    pub level: i32,
    /// `#000000`, `#00FFFF#FF00FF#FFFF00` pour une cartouche trois couleurs…
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PrinterInfo {
    pub make_and_model: String,
    /// `idle`, `processing` ou `stopped`.
    pub state: String,
    /// Raisons d'état (`media-empty`, `marker-supply-low-warning`…), sans `none`.
    pub reasons: Vec<String>,
    pub accepting: bool,
    pub formats: Vec<String>,
    /// `print-color-mode-supported` : la HP du bureau dit `auto` pour la couleur, pas `color`.
    pub color_modes: Vec<String>,
    pub color: bool,
    pub duplex: bool,
    pub inks: Vec<Ink>,
}

impl PrinterInfo {
    pub fn accepts(&self, mime: &str) -> bool {
        self.formats.iter().any(|f| f == mime)
    }

    /// Le mot à envoyer dans `print-color-mode`, parmi ceux que l'imprimante annonce.
    pub fn color_keyword(&self, color: bool) -> &'static str {
        if !color {
            "monochrome"
        } else if self.color_modes.iter().any(|m| m == "color") {
            "color"
        } else {
            "auto"
        }
    }

    /// Ne lit pas le PDF mais accepte des pages en images PWG : il faut convertir.
    pub fn needs_raster(&self) -> bool {
        !self.accepts("application/pdf") && self.accepts("image/pwg-raster")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PrintOptions {
    pub copies: u32,
    pub color: bool,
    pub duplex: bool,
    pub title: String,
}

pub struct Printer {
    url: String,
    uri: String,
    /// État et petits envois : délai total.
    http: reqwest::Client,
    /// Envoi des pages converties : pas de délai total (la HP reçoit au rythme où elle imprime),
    /// seulement un délai de lecture de la réponse.
    upload: reqwest::Client,
    next_id: AtomicU32,
}

fn client(total: Option<Duration>) -> reqwest::Client {
    let builder = reqwest::Client::builder()
        .no_proxy()
        // Les HP lisent « Content-Length » à la casse près : en minuscules, refus ou attente sans fin.
        .http1_title_case_headers()
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(Duration::from_secs(120));
    match total {
        Some(t) => builder.timeout(t),
        None => builder,
    }
    .build()
    .expect("client HTTP")
}

impl Printer {
    /// Vérifie que l'adresse est sur le réseau du bureau ; aucune requête n'est faite.
    pub fn connect(address: &str) -> Result<Self> {
        Ok(Self::at(format!("{}:631", escl::base_url(address)?)))
    }

    /// Sans contrôle d'adresse : seulement pour les imprimantes simulées des tests.
    #[doc(hidden)]
    pub fn unchecked(origin: String) -> Self {
        Self::at(origin)
    }

    fn at(origin: String) -> Self {
        let uri = format!("ipp://{}/ipp/print", origin.trim_start_matches("http://"));
        Self {
            url: format!("{origin}/ipp/print"),
            uri,
            http: client(Some(Duration::from_secs(120))),
            upload: client(None),
            next_id: AtomicU32::new(1),
        }
    }

    /// Délai total des requêtes d'état (tests).
    #[doc(hidden)]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.http = client(Some(timeout));
        self
    }

    fn request(&self, operation: u16, extra: Vec<Attr>) -> Message {
        let mut attrs = vec![
            Attr::text(wire::CHARSET, "attributes-charset", "utf-8"),
            Attr::text(wire::LANGUAGE, "attributes-natural-language", "fr"),
            Attr::text(wire::URI, "printer-uri", &self.uri),
            Attr::text(wire::NAME, "requesting-user-name", "CIACEMS ERP"),
        ];
        attrs.extend(extra);
        Message {
            version: (2, 0),
            code: operation,
            request_id: self.next_id.fetch_add(1, Ordering::Relaxed),
            groups: vec![Group {
                tag: wire::OPERATION,
                attrs,
            }],
            data: Vec::new(),
        }
    }

    async fn send(&self, message: Message) -> Result<Message> {
        let body = message.encode();
        let len = body.len() as u64;
        self.exchange(&self.http, reqwest::Body::from(body), len)
            .await
    }

    /// Envoie un corps (éventuellement lu au fil de l'eau) de longueur connue, décode la réponse IPP.
    async fn exchange(
        &self,
        client: &reqwest::Client,
        body: reqwest::Body,
        len: u64,
    ) -> Result<Message> {
        let unreachable = |e: reqwest::Error| {
            let host = self
                .url
                .trim_start_matches("http://")
                .split('/')
                .next()
                .unwrap_or_default()
                .to_string();
            Error::Unreachable(if e.is_timeout() {
                format!("{host}, délai dépassé")
            } else {
                host
            })
        };
        let r = client
            .post(&self.url)
            .header(reqwest::header::CONTENT_TYPE, "application/ipp")
            // Toujours une longueur : la HP n'accepte pas l'envoi par morceaux sans longueur.
            .header(reqwest::header::CONTENT_LENGTH, len)
            .body(body)
            .send()
            .await
            .map_err(unreachable)?;
        if !r.status().is_success() {
            return Err(Error::Protocol(format!("HTTP {}", r.status().as_u16())));
        }
        let reply = Message::decode(&r.bytes().await.map_err(unreachable)?)?;
        match reply.code {
            0x0000..=0x00FF => Ok(reply),
            0x040A => Err(Error::Unsupported(
                "L'imprimante n'accepte pas ce format de document.".into(),
            )),
            0x0506 | 0x0507 => Err(Error::Busy),
            code => {
                let detail = reply
                    .attr(wire::OPERATION, "status-message")
                    .map(|a| a.strings().join(" "))
                    .unwrap_or_default();
                Err(Error::Protocol(
                    format!("travail refusé (IPP 0x{code:04x}) {detail}")
                        .trim()
                        .to_string(),
                ))
            }
        }
    }

    pub async fn info(&self) -> Result<PrinterInfo> {
        let wanted = [
            "printer-make-and-model",
            "printer-state",
            "printer-state-reasons",
            "printer-is-accepting-jobs",
            "document-format-supported",
            "print-color-mode-supported",
            "color-supported",
            "sides-supported",
            "marker-names",
            "marker-levels",
            "marker-colors",
        ];
        let reply = self
            .send(self.request(
                0x000B,
                vec![Attr::texts(wire::KEYWORD, "requested-attributes", &wanted)],
            ))
            .await?;
        let get = |name: &str| reply.attr(wire::PRINTER, name);
        let strings = |name: &str| get(name).map(Attr::strings).unwrap_or_default();
        let state = match get("printer-state").and_then(|a| a.ints().first().copied()) {
            Some(3) => "idle",
            Some(4) => "processing",
            Some(5) => "stopped",
            _ => "",
        };
        let modes = strings("print-color-mode-supported");
        let color = modes.iter().any(|m| m == "color")
            || get("color-supported")
                .and_then(Attr::boolean)
                .unwrap_or(false);
        let levels = get("marker-levels").map(Attr::ints).unwrap_or_default();
        let colors = strings("marker-colors");
        let inks = strings("marker-names")
            .into_iter()
            .enumerate()
            .map(|(i, name)| Ink {
                name,
                level: levels.get(i).copied().unwrap_or(-1),
                color: colors.get(i).cloned().unwrap_or_default(),
            })
            .collect();
        Ok(PrinterInfo {
            make_and_model: strings("printer-make-and-model")
                .into_iter()
                .next()
                .unwrap_or_default(),
            state: state.into(),
            reasons: strings("printer-state-reasons")
                .into_iter()
                .filter(|r| r != "none")
                .collect(),
            accepting: get("printer-is-accepting-jobs")
                .and_then(Attr::boolean)
                .unwrap_or(true),
            formats: strings("document-format-supported"),
            color_modes: modes.clone(),
            color,
            duplex: strings("sides-supported")
                .iter()
                .any(|s| s.starts_with("two-sided")),
            inks,
        })
    }

    /// Envoie un PDF ou un JPEG ; rapporte le numéro du travail.
    pub async fn print(&self, document: &[u8], options: &PrintOptions) -> Result<i32> {
        let format = if document.starts_with(b"%PDF-") {
            "application/pdf"
        } else if document.starts_with(&[0xFF, 0xD8, 0xFF]) {
            "image/jpeg"
        } else {
            return Err(Error::Unsupported(
                "Seuls les PDF et les images JPEG s'impriment depuis l'ERP.".into(),
            ));
        };
        if !(1..=99).contains(&options.copies) {
            return Err(Error::Unsupported(
                "Le nombre de copies va de 1 à 99.".into(),
            ));
        }
        let info = self.info().await?;
        if !info.accepts(format) {
            return Err(Error::Unsupported(
                "Cette imprimante n'accepte pas ce document directement : ouvrez-le et imprimez avec Ctrl+P.".into(),
            ));
        }
        self.job(&info, format, document, Some(options.copies), options)
            .await
    }

    /// Imprime des pages PWG Raster déjà encodées dans le fichier `pages` (sans l'en-tête `RaS2`),
    /// relues `copies` fois pour des exemplaires assemblés. Rien n'est gardé en mémoire en entier.
    pub async fn print_raster(
        &self,
        pages: &Path,
        copies: u32,
        options: &PrintOptions,
    ) -> Result<i32> {
        let info = self.info().await?;
        self.raster_job(&info, pages, copies, options).await
    }

    async fn raster_job(
        &self,
        info: &PrinterInfo,
        pages: &Path,
        copies: u32,
        options: &PrintOptions,
    ) -> Result<i32> {
        let message = self.job_message(info, "image/pwg-raster", None, options)?;
        let mut head = message.encode();
        head.extend_from_slice(crate::raster::SYNC);
        let size = std::fs::metadata(pages)
            .map_err(|_| Error::Protocol("pages converties introuvables".into()))?
            .len();
        let len = head.len() as u64 + size * u64::from(copies);
        let path = pages.to_path_buf();
        let copies_stream = stream::iter(0..copies)
            .then(move |_| tokio::fs::File::open(path.clone()))
            .map(|file| match file {
                Ok(f) => ReaderStream::new(f).left_stream(),
                Err(e) => stream::once(async { Err(e) }).right_stream(),
            })
            .flatten();
        let body =
            stream::once(async { Ok::<_, std::io::Error>(Bytes::from(head)) }).chain(copies_stream);
        let reply = self
            .exchange(&self.upload, reqwest::Body::wrap_stream(body), len)
            .await?;
        Ok(job_id(&reply))
    }

    fn job_message(
        &self,
        info: &PrinterInfo,
        format: &str,
        copies: Option<u32>,
        options: &PrintOptions,
    ) -> Result<Message> {
        if options.duplex && !info.duplex {
            return Err(Error::Unsupported(
                "Cette imprimante n'imprime pas en recto verso.".into(),
            ));
        }
        if !info.accepting {
            return Err(Error::Busy);
        }
        let title: String = options.title.chars().take(120).collect();
        let mut message = self.request(
            0x0002,
            vec![
                Attr::text(
                    wire::NAME,
                    "job-name",
                    if title.trim().is_empty() {
                        "Document CIACEMS"
                    } else {
                        &title
                    },
                ),
                Attr::text(wire::MIME, "document-format", format),
            ],
        );
        let mut job: Vec<Attr> = copies
            .map(|n| Attr::int(wire::INTEGER, "copies", n as i32))
            .into_iter()
            .collect();
        // Envoyé dès que l'imprimante connaît le mot : sans lui, la HP imprime en « auto », donc en couleur.
        let mode = info.color_keyword(options.color);
        if info.color_modes.iter().any(|m| m == mode) || (info.color_modes.is_empty() && info.color)
        {
            job.push(Attr::text(wire::KEYWORD, "print-color-mode", mode));
        }
        if options.duplex {
            job.push(Attr::text(wire::KEYWORD, "sides", "two-sided-long-edge"));
        }
        message.groups.push(Group {
            tag: wire::JOB,
            attrs: job,
        });
        Ok(message)
    }

    async fn job(
        &self,
        info: &PrinterInfo,
        format: &str,
        document: &[u8],
        copies: Option<u32>,
        options: &PrintOptions,
    ) -> Result<i32> {
        let mut message = self.job_message(info, format, copies, options)?;
        message.data = document.to_vec();
        Ok(job_id(&self.send(message).await?))
    }
}

fn job_id(reply: &Message) -> i32 {
    reply
        .attr(wire::JOB, "job-id")
        .and_then(|a| a.ints().first().copied())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use axum::Router;
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::routing::post;

    use super::*;
    use crate::wire::*;

    struct Mock {
        formats: Vec<&'static str>,
        duplex: bool,
        /// Statut renvoyé à Print-Job.
        print_status: u16,
        received: Vec<Message>,
        color_modes: Vec<&'static str>,
        /// Attente avant de répondre à Print-Job (imprimante qui reçoit lentement).
        print_delay_ms: u64,
    }

    impl Default for Mock {
        fn default() -> Self {
            Self {
                formats: vec!["application/pdf", "image/jpeg", "image/urf"],
                duplex: false,
                print_status: 0,
                received: vec![],
                color_modes: vec!["auto", "monochrome", "color"],
                print_delay_ms: 0,
            }
        }
    }

    type Shared = Arc<Mutex<Mock>>;

    async fn ipp(
        State(s): State<Shared>,
        body: Bytes,
    ) -> ([(&'static str, &'static str); 1], Vec<u8>) {
        let req = Message::decode(&body).unwrap();
        let delay = s.lock().unwrap().print_delay_ms;
        if req.code == 0x0002 && delay > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
        }
        let mut m = s.lock().unwrap();
        let (code, groups) = match req.code {
            0x000B => {
                let mut attrs = vec![
                    Attr::text(
                        TEXT,
                        "printer-make-and-model",
                        "HP DeskJet Ink Advantage 4200 series",
                    ),
                    Attr::int(ENUM, "printer-state", 3),
                    Attr::texts(KEYWORD, "printer-state-reasons", &["none"]),
                    Attr {
                        tag: BOOLEAN,
                        name: "printer-is-accepting-jobs".into(),
                        values: vec![vec![1]],
                    },
                    Attr::texts(MIME, "document-format-supported", &m.formats),
                    Attr::texts(KEYWORD, "print-color-mode-supported", &m.color_modes),
                    Attr::texts(NAME, "marker-names", &["black ink", "tri-color ink"]),
                    Attr {
                        tag: INTEGER,
                        name: "marker-levels".into(),
                        values: vec![60i32.to_be_bytes().to_vec(), 15i32.to_be_bytes().to_vec()],
                    },
                    Attr::texts(NAME, "marker-colors", &["#000000", "#00FFFF#FF00FF#FFFF00"]),
                ];
                let sides: &[&str] = if m.duplex {
                    &["one-sided", "two-sided-long-edge"]
                } else {
                    &["one-sided"]
                };
                attrs.push(Attr::texts(KEYWORD, "sides-supported", sides));
                (
                    0,
                    vec![Group {
                        tag: PRINTER,
                        attrs,
                    }],
                )
            }
            0x0002 => (
                m.print_status,
                vec![Group {
                    tag: JOB,
                    attrs: vec![
                        Attr::int(INTEGER, "job-id", 42),
                        Attr::int(ENUM, "job-state", 3),
                    ],
                }],
            ),
            _ => (0x0501, vec![]),
        };
        m.received.push(req.clone());
        let mut all = vec![Group {
            tag: OPERATION,
            attrs: vec![
                Attr::text(CHARSET, "attributes-charset", "utf-8"),
                Attr::text(LANGUAGE, "attributes-natural-language", "en"),
            ],
        }];
        all.extend(groups);
        let res = Message {
            version: (2, 0),
            code,
            request_id: req.request_id,
            groups: all,
            data: vec![],
        };
        ([("content-type", "application/ipp")], res.encode())
    }

    async fn serve(mock: Mock) -> (Printer, Shared) {
        let shared = Arc::new(Mutex::new(mock));
        let app = Router::new()
            .route("/ipp/print", post(ipp))
            .with_state(shared.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (Printer::at(format!("http://{addr}")), shared)
    }

    const PDF: &[u8] = b"%PDF-1.5\n1 0 obj\n<<>>\nendobj\n%%EOF";
    fn options() -> PrintOptions {
        PrintOptions {
            copies: 2,
            color: false,
            duplex: false,
            title: "Facture FA-2026-0012".into(),
        }
    }

    #[tokio::test]
    async fn etat_et_encres() {
        let (printer, shared) = serve(Mock::default()).await;
        let info = printer.info().await.unwrap();
        assert_eq!(info.make_and_model, "HP DeskJet Ink Advantage 4200 series");
        assert_eq!(
            (info.state.as_str(), info.accepting, info.color, info.duplex),
            ("idle", true, true, false)
        );
        assert!(info.reasons.is_empty());
        assert!(info.formats.contains(&"application/pdf".to_string()));
        assert_eq!(
            info.inks[1],
            Ink {
                name: "tri-color ink".into(),
                level: 15,
                color: "#00FFFF#FF00FF#FFFF00".into()
            }
        );
        let req = &shared.lock().unwrap().received[0];
        let uri = req.attr(OPERATION, "printer-uri").unwrap().strings();
        assert!(
            uri[0].starts_with("ipp://127.0.0.1:") && uri[0].ends_with("/ipp/print"),
            "{uri:?}"
        );
        assert_eq!(
            req.attr(OPERATION, "attributes-charset").unwrap().strings(),
            vec!["utf-8"]
        );
    }

    #[tokio::test]
    async fn imprime_un_pdf() {
        let (printer, shared) = serve(Mock::default()).await;
        assert_eq!(printer.print(PDF, &options()).await.unwrap(), 42);
        let m = shared.lock().unwrap();
        let job = m.received.iter().find(|r| r.code == 0x0002).unwrap();
        assert_eq!(job.data, PDF);
        assert_eq!(
            job.attr(OPERATION, "document-format").unwrap().strings(),
            vec!["application/pdf"]
        );
        assert_eq!(
            job.attr(OPERATION, "job-name").unwrap().strings(),
            vec!["Facture FA-2026-0012"]
        );
        assert_eq!(job.attr(JOB, "copies").unwrap().ints(), vec![2]);
        assert_eq!(
            job.attr(JOB, "print-color-mode").unwrap().strings(),
            vec!["monochrome"]
        );
        assert!(job.attr(JOB, "sides").is_none());
    }

    #[tokio::test]
    async fn recto_verso_si_l_imprimante_sait_le_faire() {
        let (printer, shared) = serve(Mock {
            duplex: true,
            ..Default::default()
        })
        .await;
        let opts = PrintOptions {
            duplex: true,
            color: true,
            ..options()
        };
        printer.print(PDF, &opts).await.unwrap();
        {
            let m = shared.lock().unwrap();
            let job = m.received.iter().find(|r| r.code == 0x0002).unwrap();
            assert_eq!(
                job.attr(JOB, "sides").unwrap().strings(),
                vec!["two-sided-long-edge"]
            );
            assert_eq!(
                job.attr(JOB, "print-color-mode").unwrap().strings(),
                vec!["color"]
            );
        }
        let (printer, _) = serve(Mock::default()).await;
        assert!(matches!(
            printer.print(PDF, &opts).await,
            Err(Error::Unsupported(_))
        ));
    }

    #[tokio::test]
    async fn format_refuse_sans_envoyer() {
        let (printer, shared) = serve(Mock {
            formats: vec!["image/urf", "image/pwg-raster"],
            ..Default::default()
        })
        .await;
        assert!(matches!(
            printer.print(PDF, &options()).await,
            Err(Error::Unsupported(_))
        ));
        assert!(
            shared
                .lock()
                .unwrap()
                .received
                .iter()
                .all(|r| r.code != 0x0002)
        );
        // Ni PDF ni JPEG : refusé avant toute requête.
        let (printer, shared) = serve(Mock::default()).await;
        assert!(matches!(
            printer.print(b"PK\x03\x04docx", &options()).await,
            Err(Error::Unsupported(_))
        ));
        assert!(shared.lock().unwrap().received.is_empty());
    }

    #[tokio::test]
    async fn copies_bornees_et_imprimante_occupee() {
        let (printer, _) = serve(Mock::default()).await;
        for copies in [0, 100] {
            assert!(matches!(
                printer
                    .print(
                        PDF,
                        &PrintOptions {
                            copies,
                            ..options()
                        }
                    )
                    .await,
                Err(Error::Unsupported(_))
            ));
        }
        let (printer, _) = serve(Mock {
            print_status: 0x0507,
            ..Default::default()
        })
        .await;
        assert!(matches!(
            printer.print(PDF, &options()).await,
            Err(Error::Busy)
        ));
        let (printer, _) = serve(Mock {
            print_status: 0x0400,
            ..Default::default()
        })
        .await;
        assert!(matches!(
            printer.print(PDF, &options()).await,
            Err(Error::Protocol(_))
        ));
    }

    #[tokio::test]
    async fn imprimante_injoignable() {
        let printer = Printer::at("http://127.0.0.1:9".into());
        assert!(matches!(printer.info().await, Err(Error::Unreachable(_))));
    }

    /// Un serveur minimal qui garde la requête brute, en-têtes compris, puis répond 400.
    async fn raw_capture() -> (String, tokio::task::JoinHandle<String>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let (mut s, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 8192];
            let n = s.read(&mut buf).await.unwrap();
            let _ = s
                .write_all(
                    b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            String::from_utf8_lossy(&buf[..n]).into_owned()
        });
        (base, task)
    }

    /// Même exigence des HP sur le port IPP : sans « Content-Length » lisible,
    /// l'imprimante attend un corps qui ne vient jamais.
    #[tokio::test]
    async fn en_tetes_a_la_casse_attendue_par_hp() {
        let (base, task) = raw_capture().await;
        let _ = Printer::at(base).info().await;
        let raw = task.await.unwrap();
        assert!(raw.contains("\r\nContent-Length: "), "{raw}");
        assert!(raw.contains("\r\nContent-Type: application/ipp"), "{raw}");
        assert!(raw.contains("\r\nHost: "), "{raw}");
    }

    const HP_FORMATS: [&str; 6] = [
        "application/vnd.hp-PCL",
        "image/jpeg",
        "application/PCLm",
        "image/urf",
        "image/pwg-raster",
        "application/octet-stream",
    ];

    fn info_with(formats: &[&str], modes: &[&str]) -> PrinterInfo {
        PrinterInfo {
            make_and_model: String::new(),
            state: "idle".into(),
            reasons: vec![],
            accepting: true,
            formats: formats.iter().map(|f| f.to_string()).collect(),
            color_modes: modes.iter().map(|f| f.to_string()).collect(),
            color: true,
            duplex: false,
            inks: vec![],
        }
    }

    #[test]
    fn mot_de_couleur() {
        let hp = info_with(&HP_FORMATS, &["auto", "auto-monochrome", "monochrome"]);
        assert_eq!(hp.color_keyword(true), "auto");
        assert_eq!(hp.color_keyword(false), "monochrome");
        let other = info_with(&HP_FORMATS, &["auto", "monochrome", "color"]);
        assert_eq!(other.color_keyword(true), "color");
    }

    #[test]
    fn conversion_si_pas_de_pdf() {
        assert!(info_with(&HP_FORMATS, &[]).needs_raster());
        let mut with_pdf = HP_FORMATS.to_vec();
        with_pdf.push("application/pdf");
        assert!(!info_with(&with_pdf, &[]).needs_raster());
        assert!(!info_with(&["image/jpeg", "image/urf"], &[]).needs_raster());
        assert!(info_with(&HP_FORMATS, &[]).accepts("image/jpeg"));
    }

    #[tokio::test]
    async fn couleur_auto_sur_la_hp() {
        let (printer, shared) = serve(Mock {
            color_modes: vec!["auto", "auto-monochrome", "monochrome"],
            ..Default::default()
        })
        .await;
        let info = printer.info().await.unwrap();
        assert_eq!(
            info.color_modes,
            vec!["auto", "auto-monochrome", "monochrome"]
        );
        let opts = PrintOptions {
            color: true,
            ..options()
        };
        printer.print(PDF, &opts).await.unwrap();
        let m = shared.lock().unwrap();
        let job = m.received.iter().find(|r| r.code == 0x0002).unwrap();
        assert_eq!(
            job.attr(JOB, "print-color-mode").unwrap().strings(),
            vec!["auto"]
        );
    }

    #[tokio::test]
    async fn envoi_pwg_raster() {
        let (printer, shared) = serve(Mock {
            formats: HP_FORMATS.to_vec(),
            color_modes: vec!["auto", "auto-monochrome", "monochrome"],
            ..Default::default()
        })
        .await;
        let pages = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(pages.path(), b"PAGE1PAGE2").unwrap();
        let opts = PrintOptions {
            color: true,
            ..options()
        };
        assert_eq!(
            printer.print_raster(pages.path(), 2, &opts).await.unwrap(),
            42
        );
        let m = shared.lock().unwrap();
        let job = m.received.iter().find(|r| r.code == 0x0002).unwrap();
        // Le flux : en-tête de flux, puis les pages relues du fichier pour chaque exemplaire.
        assert_eq!(job.data, b"RaS2PAGE1PAGE2PAGE1PAGE2");
        assert_eq!(
            job.attr(OPERATION, "document-format").unwrap().strings(),
            vec!["image/pwg-raster"]
        );
        assert!(job.attr(JOB, "copies").is_none());
        assert_eq!(
            job.attr(JOB, "print-color-mode").unwrap().strings(),
            vec!["auto"]
        );
    }

    /// Le flux est envoyé au fil de l'eau, mais avec sa longueur : la HP exige « Content-Length ».
    #[tokio::test]
    async fn flux_avec_sa_longueur() {
        let pages = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(pages.path(), vec![7u8; 100_000]).unwrap();
        let (base, task) =
            raw_capture_all(|raw| raw.windows(4).filter(|w| *w == [7, 7, 7, 7]).count() > 0).await;
        // Pas d'imprimante simulée complète ici : on n'observe que la requête Print-Job.
        let printer = Printer::at(base);
        let info = info_with(&HP_FORMATS, &["auto", "monochrome"]);
        let _ = printer.raster_job(&info, pages.path(), 3, &options()).await;
        let raw = task.await.unwrap();
        let text = String::from_utf8_lossy(&raw);
        let head_end = raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        let len: usize = text
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "))
            .expect("Content-Length")
            .trim()
            .parse()
            .unwrap();
        assert!(
            !text.to_lowercase().contains("transfer-encoding"),
            "{}",
            &text[..head_end]
        );
        assert_eq!(raw.len() - head_end, len);
        assert!(raw.ends_with(&[7u8; 100]));
    }

    /// Une imprimante qui reçoit lentement (elle imprime pendant qu'elle reçoit) ne doit pas
    /// couper l'envoi : seul l'état de l'imprimante a un délai total.
    #[tokio::test]
    async fn envoi_lent_non_coupe() {
        let (printer, _) = serve(Mock {
            formats: HP_FORMATS.to_vec(),
            print_delay_ms: 800,
            ..Default::default()
        })
        .await;
        let printer = printer.with_timeout(Duration::from_millis(300));
        let pages = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(pages.path(), b"PAGE").unwrap();
        assert_eq!(
            printer
                .print_raster(pages.path(), 1, &options())
                .await
                .unwrap(),
            42
        );
    }

    /// Lit toute la requête (en-têtes et corps annoncé), puis répond 400.
    async fn raw_capture_all(
        _hint: impl Fn(&[u8]) -> bool,
    ) -> (String, tokio::task::JoinHandle<Vec<u8>>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let (mut s, _) = listener.accept().await.unwrap();
            let mut raw = vec![];
            let mut buf = vec![0u8; 65536];
            loop {
                let n = tokio::time::timeout(Duration::from_secs(2), s.read(&mut buf))
                    .await
                    .unwrap_or(Ok(0))
                    .unwrap_or(0);
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&buf[..n]);
                if let Some(end) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&raw[..end]).to_string();
                    let len = head
                        .lines()
                        .find_map(|l| l.strip_prefix("Content-Length: "))
                        .and_then(|v| v.trim().parse::<usize>().ok());
                    if len.is_some_and(|len| raw.len() >= end + 4 + len) {
                        break;
                    }
                }
            }
            let _ = s
                .write_all(
                    b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            raw
        });
        (base, task)
    }
}
