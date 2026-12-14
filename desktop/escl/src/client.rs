use std::time::Duration;

use serde::Deserialize;

use crate::address::base_url;
use crate::caps::{Capabilities, Status, parse_capabilities, parse_status};
use crate::pdf::Page;
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// La vitre : une page à la fois.
    Platen,
    /// Le chargeur automatique : toutes les feuilles du bac.
    Feeder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Color,
    Gray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Settings {
    pub source: Source,
    pub color: Color,
    pub dpi: u32,
}

impl Settings {
    /// Refuse une source ou une résolution que l'imprimante ne propose pas.
    pub fn check(&self, caps: &Capabilities) -> Result<()> {
        let (source, name) = match self.source {
            Source::Platen => (caps.platen.as_ref(), "de vitre"),
            Source::Feeder => (caps.feeder.as_ref(), "de chargeur"),
        };
        let source = source
            .ok_or_else(|| Error::Unsupported(format!("Cette imprimante n'a pas {name}.")))?;
        if !source.resolutions.contains(&self.dpi) {
            return Err(Error::Unsupported(format!(
                "La résolution {} dpi n'est pas proposée pour cette source.",
                self.dpi
            )));
        }
        if !source.color_modes.iter().any(|m| m == self.mode()) {
            return Err(Error::Unsupported(
                "Ce mode de couleur n'est pas proposé pour cette source.".into(),
            ));
        }
        Ok(())
    }

    fn mode(&self) -> &'static str {
        match self.color {
            Color::Color => "RGB24",
            Color::Gray => "Grayscale8",
        }
    }

    /// Format A4, en 300es de pouce. JPEG : une image par page, assemblées ensuite en PDF.
    fn xml(&self) -> String {
        let source = match self.source {
            Source::Platen => "Platen",
            Source::Feeder => "Feeder",
        };
        let (mode, dpi) = (self.mode(), self.dpi);
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<scan:ScanSettings xmlns:scan="http://schemas.hp.com/imaging/escl/2011/05/03" xmlns:pwg="http://www.pwg.org/schemas/2010/12/sm">
  <pwg:Version>2.0</pwg:Version>
  <scan:Intent>Document</scan:Intent>
  <pwg:ScanRegions pwg:MustHonor="false">
    <pwg:ScanRegion>
      <pwg:ContentRegionUnits>escl:ThreeHundredthsOfInches</pwg:ContentRegionUnits>
      <pwg:XOffset>0</pwg:XOffset>
      <pwg:YOffset>0</pwg:YOffset>
      <pwg:Width>2480</pwg:Width>
      <pwg:Height>3508</pwg:Height>
    </pwg:ScanRegion>
  </pwg:ScanRegions>
  <pwg:InputSource>{source}</pwg:InputSource>
  <scan:ColorMode>{mode}</scan:ColorMode>
  <scan:XResolution>{dpi}</scan:XResolution>
  <scan:YResolution>{dpi}</scan:YResolution>
  <pwg:DocumentFormat>image/jpeg</pwg:DocumentFormat>
  <scan:DocumentFormatExt>image/jpeg</scan:DocumentFormatExt>
</scan:ScanSettings>
"#
        )
    }
}

pub struct Scanner {
    base: String,
    http: reqwest::Client,
    /// Attente entre deux essais quand l'imprimante répond « pas encore prête ».
    retry: Duration,
}

impl Scanner {
    /// Vérifie que l'adresse est sur le réseau du bureau ; aucune requête n'est faite.
    pub fn connect(address: &str) -> Result<Self> {
        Ok(Self::at(base_url(address)?, Duration::from_secs(1)))
    }

    fn at(base: String, retry: Duration) -> Self {
        let http = reqwest::Client::builder()
            .no_proxy()
            // Les HP lisent « Content-Length » à la casse près : en minuscules, refus ou attente sans fin.
            .http1_title_case_headers()
            .connect_timeout(Duration::from_secs(5))
            // Une page à haute résolution peut prendre une bonne minute.
            .timeout(Duration::from_secs(180))
            .build()
            .expect("client HTTP");
        Self { base, http, retry }
    }

    fn unreachable(&self, e: reqwest::Error) -> Error {
        let host = self.base.trim_start_matches("http://");
        Error::Unreachable(if e.is_timeout() {
            format!("{host}, délai dépassé")
        } else {
            host.to_string()
        })
    }

    async fn get_text(&self, path: &str) -> Result<String> {
        let r = self
            .http
            .get(format!("{}{path}", self.base))
            .send()
            .await
            .map_err(|e| self.unreachable(e))?;
        if !r.status().is_success() {
            return Err(Error::Protocol(format!(
                "{path} : HTTP {}",
                r.status().as_u16()
            )));
        }
        r.text().await.map_err(|e| self.unreachable(e))
    }

    pub async fn capabilities(&self) -> Result<Capabilities> {
        parse_capabilities(&self.get_text("/eSCL/ScannerCapabilities").await?)
    }

    pub async fn status(&self) -> Result<Status> {
        parse_status(&self.get_text("/eSCL/ScannerStatus").await?)
    }

    /// L'adresse du travail : seul le chemin rapporté par l'imprimante est repris,
    /// toujours sur l'adresse saisie (elle peut se nommer autrement, ou ajouter `:80`).
    fn job_url(&self, location: &str) -> Result<String> {
        let location = location.trim();
        let path = match location.split_once("://") {
            Some((_, rest)) => rest.find('/').map_or("", |i| &rest[i..]),
            None => location,
        };
        let path = path.trim_matches('/');
        let clean = path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c));
        if path.is_empty() || !clean || path.contains("..") {
            return Err(Error::Protocol(format!(
                "adresse de travail inattendue ({location})"
            )));
        }
        Ok(format!("{}/{path}", self.base))
    }

    async fn cancel(&self, job: &str) {
        let _ = self.http.delete(job).send().await;
    }

    /// Lance une numérisation et rapporte toutes les pages produites.
    pub async fn scan(&self, settings: &Settings) -> Result<Vec<Page>> {
        if settings.source == Source::Feeder
            && self.status().await?.adf_state.as_deref() == Some("ScannerAdfEmpty")
        {
            return Err(Error::FeederEmpty);
        }
        let r = self
            .http
            .post(format!("{}/eSCL/ScanJobs", self.base))
            .header(reqwest::header::CONTENT_TYPE, "text/xml")
            .body(settings.xml())
            .send()
            .await
            .map_err(|e| self.unreachable(e))?;
        match r.status().as_u16() {
            201 => {}
            409 | 503 => return Err(Error::Busy),
            code => return Err(Error::Protocol(format!("travail refusé (HTTP {code})"))),
        }
        let location = r
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        let job = self.job_url(location)?;
        match self.pages(&job, settings).await {
            Ok(pages) if !pages.is_empty() => Ok(pages),
            other => {
                self.cancel(&job).await;
                match other {
                    Err(e) => Err(e),
                    Ok(_) if settings.source == Source::Feeder => Err(Error::FeederEmpty),
                    Ok(_) => Err(Error::Protocol("aucune page reçue".into())),
                }
            }
        }
    }

    async fn pages(&self, job: &str, settings: &Settings) -> Result<Vec<Page>> {
        const MAX_WAITS: u32 = 120;
        const MAX_PAGES: usize = 100;
        let mut pages = Vec::new();
        let mut waits = 0;
        loop {
            let r = self
                .http
                .get(format!("{job}/NextDocument"))
                .send()
                .await
                .map_err(|e| self.unreachable(e))?;
            match r.status().as_u16() {
                200 => {
                    let jpeg = r.bytes().await.map_err(|e| self.unreachable(e))?.to_vec();
                    crate::pdf::jpeg_info(&jpeg)?;
                    pages.push(Page {
                        jpeg,
                        dpi: settings.dpi,
                    });
                    waits = 0;
                    if pages.len() > MAX_PAGES {
                        return Err(Error::Protocol("trop de pages".into()));
                    }
                }
                404 => return Ok(pages),
                503 if waits < MAX_WAITS => {
                    waits += 1;
                    tokio::time::sleep(self.retry).await;
                }
                503 => return Err(Error::Busy),
                code => return Err(Error::Protocol(format!("page refusée (HTTP {code})"))),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use axum::Router;
    use axum::extract::State;
    use axum::http::{HeaderMap, StatusCode, header};
    use axum::response::{IntoResponse, Response};
    use axum::routing::{get, post};

    use super::*;

    const JPEG: &[u8] = include_bytes!("../tests/fixtures/rgb-40x60.jpg");

    #[derive(Default)]
    struct Printer {
        adf_state: Option<&'static str>,
        /// Réponse au POST : un statut d'erreur, ou 201 avec cet en-tête Location.
        post_status: Option<StatusCode>,
        location: String,
        /// Réponses « 503 » avant chaque page.
        not_ready: u32,
        pages: u32,
        posted: Vec<String>,
        deleted: u32,
        next_calls: u32,
    }

    type Shared = Arc<Mutex<Printer>>;

    async fn serve(printer: Printer) -> (Scanner, Shared) {
        let shared = Arc::new(Mutex::new(printer));
        let app = Router::new()
            .route(
                "/eSCL/ScannerCapabilities",
                get(|| async { include_str!("../tests/fixtures/caps-4200.xml") }),
            )
            .route("/eSCL/ScannerStatus", get(status))
            .route("/eSCL/ScanJobs", post(create))
            .route("/eSCL/ScanJobs/job1/NextDocument", get(next))
            .route("/eSCL/ScanJobs/job1", axum::routing::delete(cancel))
            .with_state(shared.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let base = format!("http://{addr}");
        {
            let mut p = shared.lock().unwrap();
            p.location = p.location.replace("{base}", &base);
        }
        (Scanner::at(base, Duration::from_millis(5)), shared)
    }

    async fn status(State(s): State<Shared>) -> String {
        let p = s.lock().unwrap();
        let adf = p
            .adf_state
            .map(|a| format!("<scan:AdfState>{a}</scan:AdfState>"))
            .unwrap_or_default();
        format!(
            r#"<scan:ScannerStatus xmlns:scan="http://schemas.hp.com/imaging/escl/2011/05/03" xmlns:pwg="http://www.pwg.org/schemas/2010/12/sm"><pwg:State>Idle</pwg:State>{adf}</scan:ScannerStatus>"#
        )
    }

    async fn create(State(s): State<Shared>, body: String) -> Response {
        let mut p = s.lock().unwrap();
        p.posted.push(body);
        if let Some(code) = p.post_status {
            return code.into_response();
        }
        (
            StatusCode::CREATED,
            [(header::LOCATION, p.location.clone())],
        )
            .into_response()
    }

    async fn next(State(s): State<Shared>) -> Response {
        let mut p = s.lock().unwrap();
        p.next_calls += 1;
        if p.pages == 0 {
            return StatusCode::NOT_FOUND.into_response();
        }
        if p.not_ready > 0 {
            p.not_ready -= 1;
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        p.pages -= 1;
        let mut h = HeaderMap::new();
        h.insert(header::CONTENT_TYPE, "image/jpeg".parse().unwrap());
        (h, JPEG).into_response()
    }

    async fn cancel(State(s): State<Shared>) -> StatusCode {
        s.lock().unwrap().deleted += 1;
        StatusCode::OK
    }

    const PLATEN: Settings = Settings {
        source: Source::Platen,
        color: Color::Color,
        dpi: 300,
    };
    const FEEDER: Settings = Settings {
        source: Source::Feeder,
        color: Color::Gray,
        dpi: 200,
    };

    #[tokio::test]
    async fn capacites_et_etat() {
        let (scanner, _) = serve(Printer {
            adf_state: Some("ScannerAdfLoaded"),
            ..Default::default()
        })
        .await;
        assert_eq!(
            scanner
                .capabilities()
                .await
                .unwrap()
                .feeder
                .unwrap()
                .resolutions,
            vec![75, 200, 300]
        );
        assert_eq!(
            scanner.status().await.unwrap().adf_state.as_deref(),
            Some("ScannerAdfLoaded")
        );
    }

    #[tokio::test]
    async fn vitre_une_page_apres_une_attente() {
        let printer = Printer {
            location: "/eSCL/ScanJobs/job1".into(),
            pages: 1,
            not_ready: 2,
            ..Default::default()
        };
        let (scanner, shared) = serve(printer).await;
        let pages = scanner.scan(&PLATEN).await.unwrap();
        assert_eq!(pages.len(), 1);
        assert_eq!((pages[0].jpeg.as_slice(), pages[0].dpi), (JPEG, 300));
        let p = shared.lock().unwrap();
        let body = &p.posted[0];
        for part in [
            "<pwg:InputSource>Platen</pwg:InputSource>",
            "<scan:ColorMode>RGB24</scan:ColorMode>",
            "<scan:XResolution>300</scan:XResolution>",
            "<scan:YResolution>300</scan:YResolution>",
            "<pwg:DocumentFormat>image/jpeg</pwg:DocumentFormat>",
            "<pwg:Width>2480</pwg:Width>",
            "<pwg:Height>3508</pwg:Height>",
        ] {
            assert!(body.contains(part), "{part} absent de {body}");
        }
    }

    #[tokio::test]
    async fn chargeur_toutes_les_feuilles() {
        let printer = Printer {
            adf_state: Some("ScannerAdfLoaded"),
            location: "{base}/eSCL/ScanJobs/job1/".into(),
            pages: 3,
            ..Default::default()
        };
        let (scanner, shared) = serve(printer).await;
        assert_eq!(scanner.scan(&FEEDER).await.unwrap().len(), 3);
        let p = shared.lock().unwrap();
        assert!(p.posted[0].contains("<pwg:InputSource>Feeder</pwg:InputSource>"));
        assert!(p.posted[0].contains("<scan:ColorMode>Grayscale8</scan:ColorMode>"));
    }

    #[tokio::test]
    async fn chargeur_vide_sans_lancer_de_travail() {
        let (scanner, shared) = serve(Printer {
            adf_state: Some("ScannerAdfEmpty"),
            ..Default::default()
        })
        .await;
        assert!(matches!(
            scanner.scan(&FEEDER).await,
            Err(Error::FeederEmpty)
        ));
        assert!(shared.lock().unwrap().posted.is_empty());
    }

    #[tokio::test]
    async fn imprimante_occupee() {
        for code in [StatusCode::CONFLICT, StatusCode::SERVICE_UNAVAILABLE] {
            let (scanner, _) = serve(Printer {
                post_status: Some(code),
                ..Default::default()
            })
            .await;
            assert!(
                matches!(scanner.scan(&PLATEN).await, Err(Error::Busy)),
                "{code}"
            );
        }
    }

    #[tokio::test]
    async fn reste_sur_l_adresse_saisie() {
        // L'imprimante peut se nommer autrement (nom Bonjour, :80, autre adresse) :
        // seul le chemin est repris, toujours sur l'adresse saisie.
        for location in [
            "http://192.168.1.99/eSCL/ScanJobs/job1",
            "http://HP24FBE3972786.local:80/eSCL/ScanJobs/job1/",
            "eSCL/ScanJobs/job1",
        ] {
            let printer = Printer {
                location: location.into(),
                pages: 1,
                ..Default::default()
            };
            let (scanner, shared) = serve(printer).await;
            assert_eq!(scanner.scan(&PLATEN).await.unwrap().len(), 1, "{location}");
            assert_eq!(shared.lock().unwrap().next_calls, 2, "{location}");
        }
        let (scanner, _) = serve(Printer {
            location: "".into(),
            ..Default::default()
        })
        .await;
        assert!(matches!(
            scanner.scan(&PLATEN).await,
            Err(Error::Protocol(_))
        ));
    }

    #[tokio::test]
    async fn aucune_page_annule_le_travail() {
        let (scanner, shared) = serve(Printer {
            location: "/eSCL/ScanJobs/job1".into(),
            ..Default::default()
        })
        .await;
        assert!(matches!(
            scanner.scan(&PLATEN).await,
            Err(Error::Protocol(_))
        ));
        assert_eq!(shared.lock().unwrap().deleted, 1);
    }

    #[tokio::test]
    async fn imprimante_injoignable() {
        let scanner = Scanner::at("http://127.0.0.1:9".into(), Duration::from_millis(5));
        assert!(matches!(
            scanner.capabilities().await,
            Err(Error::Unreachable(_))
        ));
    }

    #[test]
    fn resolution_non_proposee() {
        let caps = parse_capabilities(include_str!("../tests/fixtures/caps-4200.xml")).unwrap();
        assert!(Settings { dpi: 600, ..FEEDER }.check(&caps).is_err());
        assert!(Settings { dpi: 600, ..PLATEN }.check(&caps).is_ok());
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

    /// Les imprimantes HP lisent les en-têtes à la casse près : en minuscules,
    /// elles ne voient pas la longueur du corps et refusent le travail (HTTP 400).
    #[tokio::test]
    async fn en_tetes_a_la_casse_attendue_par_hp() {
        let (base, task) = raw_capture().await;
        let _ = Scanner::at(base, Duration::from_millis(1))
            .scan(&PLATEN)
            .await;
        let raw = task.await.unwrap();
        assert!(raw.contains("\r\nContent-Length: "), "{raw}");
        assert!(raw.contains("\r\nContent-Type: text/xml"), "{raw}");
        assert!(raw.contains("\r\nHost: "), "{raw}");
    }
}
