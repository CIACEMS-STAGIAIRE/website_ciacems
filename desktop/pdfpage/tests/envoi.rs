//! Bout en bout contre une imprimante simulée qui se décrit comme la HP du bureau.

use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::routing::post;
use escl::{Page, to_pdf};
use ipp::wire::*;
use ipp::{Message, PrintOptions, Printer};
use pdfpage::{Progress, Renderer, Step};

const HP_FORMATS: [&str; 6] = [
    "application/vnd.hp-PCL",
    "image/jpeg",
    "application/PCLm",
    "image/urf",
    "image/pwg-raster",
    "application/octet-stream",
];

#[derive(Default)]
struct Mock {
    pdf: bool,
    received: Vec<Message>,
}
type Shared = Arc<Mutex<Mock>>;

async fn ipp_handler(
    State(s): State<Shared>,
    body: Bytes,
) -> ([(&'static str, &'static str); 1], Vec<u8>) {
    let req = Message::decode(&body).unwrap();
    let mut m = s.lock().unwrap();
    let mut formats = HP_FORMATS.to_vec();
    if m.pdf {
        formats.push("application/pdf");
    }
    let group = match req.code {
        0x000B => Group {
            tag: PRINTER,
            attrs: vec![
                Attr::int(ENUM, "printer-state", 3),
                Attr {
                    tag: BOOLEAN,
                    name: "printer-is-accepting-jobs".into(),
                    values: vec![vec![1]],
                },
                Attr::texts(MIME, "document-format-supported", &formats),
                Attr::texts(
                    KEYWORD,
                    "print-color-mode-supported",
                    &["auto", "auto-monochrome", "monochrome"],
                ),
                Attr::texts(KEYWORD, "sides-supported", &["one-sided"]),
            ],
        },
        _ => Group {
            tag: JOB,
            attrs: vec![Attr::int(INTEGER, "job-id", 7)],
        },
    };
    m.received.push(req.clone());
    let res = Message {
        version: (2, 0),
        code: 0,
        request_id: req.request_id,
        groups: vec![
            Group {
                tag: OPERATION,
                attrs: vec![
                    Attr::text(CHARSET, "attributes-charset", "utf-8"),
                    Attr::text(LANGUAGE, "attributes-natural-language", "fr"),
                ],
            },
            group,
        ],
        data: vec![],
    };
    ([("content-type", "application/ipp")], res.encode())
}

async fn serve(pdf: bool) -> (Printer, Shared) {
    let shared = Arc::new(Mutex::new(Mock {
        pdf,
        ..Default::default()
    }));
    let app = Router::new()
        .route("/ipp/print", post(ipp_handler))
        .with_state(shared.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (Printer::unchecked(format!("http://{addr}")), shared)
}

fn renderer() -> escl::Result<Arc<Renderer>> {
    let dir = std::env::var("PDFIUM_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../pdfium/lib")));
    Renderer::load(&dir).map(Arc::new)
}

const RGB: &[u8] = include_bytes!("../../escl/tests/fixtures/rgb-40x60.jpg");
const GRAY: &[u8] = include_bytes!("../../escl/tests/fixtures/gray-30x20.jpg");

static NO_CANCEL: AtomicBool = AtomicBool::new(false);
static QUIET: LazyLock<Progress<'static>> = LazyLock::new(|| Progress {
    cancel: &NO_CANCEL,
    on_step: &|_| {},
});

fn options(copies: u32, color: bool) -> PrintOptions {
    PrintOptions {
        copies,
        color,
        duplex: false,
        title: "Facture".into(),
    }
}

fn job(shared: &Shared) -> Message {
    let m = shared.lock().unwrap();
    let jobs: Vec<_> = m
        .received
        .iter()
        .filter(|r| r.code == 0x0002)
        .cloned()
        .collect();
    assert_eq!(jobs.len(), 1, "un seul travail");
    jobs[0].clone()
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}

/// Découpe un flux PWG en pages (octets de chaque page), en parcourant les lignes compressées.
fn pages(stream: &[u8]) -> Vec<&[u8]> {
    assert!(stream.starts_with(b"RaS2"));
    let mut out = vec![];
    let mut i = 4;
    while i < stream.len() {
        let start = i;
        let (w, h, bpp) = (
            u32_at(stream, i + 372) as usize,
            u32_at(stream, i + 376) as usize,
            u32_at(stream, i + 388) as usize / 8,
        );
        i += 1796;
        let mut rows = 0;
        while rows < h {
            rows += stream[i] as usize + 1;
            i += 1;
            let mut n = 0;
            while n < w {
                let c = stream[i] as usize;
                i += 1;
                if c <= 127 {
                    n += c + 1;
                    i += bpp;
                } else {
                    n += 257 - c;
                    i += (257 - c) * bpp;
                }
            }
        }
        out.push(&stream[start..i]);
    }
    out
}

#[tokio::test(flavor = "multi_thread")]
async fn pdf_converti_en_pwg() {
    let (printer, shared) = serve(false).await;
    let pdf = to_pdf(&[Page {
        jpeg: RGB.to_vec(),
        dpi: 10,
    }])
    .unwrap();
    assert_eq!(
        pdfpage::print(&printer, renderer, &pdf, &options(1, true), &QUIET)
            .await
            .unwrap(),
        7
    );
    let job = job(&shared);
    assert_eq!(
        job.attr(OPERATION, "document-format").unwrap().strings(),
        vec!["image/pwg-raster"]
    );
    assert_eq!(
        job.attr(JOB, "print-color-mode").unwrap().strings(),
        vec!["auto"]
    );
    let p = pages(&job.data);
    assert_eq!(p.len(), 1);
    assert_eq!(
        (u32_at(p[0], 372), u32_at(p[0], 376), u32_at(p[0], 400)),
        (2480, 3508, 19)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn exemplaires_assembles() {
    let (printer, shared) = serve(false).await;
    let pdf = to_pdf(&[
        Page {
            jpeg: RGB.to_vec(),
            dpi: 10,
        },
        Page {
            jpeg: GRAY.to_vec(),
            dpi: 10,
        },
    ])
    .unwrap();
    pdfpage::print(&printer, renderer, &pdf, &options(2, false), &QUIET)
        .await
        .unwrap();
    let job = job(&shared);
    assert!(job.attr(JOB, "copies").is_none());
    assert_eq!(
        job.attr(JOB, "print-color-mode").unwrap().strings(),
        vec!["monochrome"]
    );
    let p = pages(&job.data);
    assert_eq!(p.len(), 4);
    assert_ne!(p[0], p[1]);
    assert_eq!((p[0], p[1]), (p[2], p[3]), "ordre 1-2-1-2");
    for page in &p {
        assert_eq!((u32_at(page, 452), u32_at(page, 400)), (4, 18));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn pdf_accepte_envoye_tel_quel() {
    let (printer, shared) = serve(true).await;
    let pdf = to_pdf(&[Page {
        jpeg: RGB.to_vec(),
        dpi: 10,
    }])
    .unwrap();
    let called = AtomicBool::new(false);
    let r = || {
        called.store(true, Ordering::SeqCst);
        renderer()
    };
    pdfpage::print(&printer, r, &pdf, &options(2, false), &QUIET)
        .await
        .unwrap();
    assert!(!called.load(Ordering::SeqCst), "moteur chargé pour rien");
    let job = job(&shared);
    assert_eq!(job.data, pdf);
    assert_eq!(
        job.attr(OPERATION, "document-format").unwrap().strings(),
        vec!["application/pdf"]
    );
    assert_eq!(job.attr(JOB, "copies").unwrap().ints(), vec![2]);
}

#[tokio::test(flavor = "multi_thread")]
async fn jpeg_inchange() {
    let (printer, shared) = serve(false).await;
    let called = AtomicBool::new(false);
    let r = || {
        called.store(true, Ordering::SeqCst);
        renderer()
    };
    pdfpage::print(&printer, r, RGB, &options(1, true), &QUIET)
        .await
        .unwrap();
    assert!(!called.load(Ordering::SeqCst));
    assert_eq!(
        job(&shared)
            .attr(OPERATION, "document-format")
            .unwrap()
            .strings(),
        vec!["image/jpeg"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn progression_par_page() {
    let (printer, _) = serve(false).await;
    let pdf = to_pdf(&[
        Page {
            jpeg: RGB.to_vec(),
            dpi: 10,
        },
        Page {
            jpeg: GRAY.to_vec(),
            dpi: 10,
        },
    ])
    .unwrap();
    let steps = Mutex::new(vec![]);
    let cancel = AtomicBool::new(false);
    let record = |s: Step| steps.lock().unwrap().push(s);
    let progress = Progress {
        cancel: &cancel,
        on_step: &record,
    };
    pdfpage::print(&printer, renderer, &pdf, &options(1, false), &progress)
        .await
        .unwrap();
    assert_eq!(
        *steps.lock().unwrap(),
        vec![
            Step::Pages { fait: 1, total: 2 },
            Step::Pages { fait: 2, total: 2 },
            Step::Envoi
        ]
    );
    // Sans conversion : seulement l'envoi.
    let steps = Mutex::new(vec![]);
    let record = |s: Step| steps.lock().unwrap().push(s);
    let progress = Progress {
        cancel: &cancel,
        on_step: &record,
    };
    pdfpage::print(&printer, renderer, RGB, &options(1, false), &progress)
        .await
        .unwrap();
    assert_eq!(*steps.lock().unwrap(), vec![Step::Envoi]);
}

#[tokio::test(flavor = "multi_thread")]
async fn annulation_avant_envoi() {
    let (printer, shared) = serve(false).await;
    let pdf = to_pdf(&[
        Page {
            jpeg: RGB.to_vec(),
            dpi: 10,
        },
        Page {
            jpeg: GRAY.to_vec(),
            dpi: 10,
        },
    ])
    .unwrap();
    let cancel = AtomicBool::new(false);
    // L'utilisateur annule pendant la préparation de la première page.
    let on_step = |s: Step| {
        if s == (Step::Pages { fait: 1, total: 2 }) {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let progress = Progress {
        cancel: &cancel,
        on_step: &on_step,
    };
    let err = pdfpage::print(&printer, renderer, &pdf, &options(1, false), &progress)
        .await
        .unwrap_err();
    assert!(matches!(err, escl::Error::Cancelled), "{err:?}");
    assert!(
        shared
            .lock()
            .unwrap()
            .received
            .iter()
            .all(|r| r.code != 0x0002),
        "rien d'envoyé"
    );
}
