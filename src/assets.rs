//! Les fichiers du navigateur, compilés dans le programme (aucun dossier à
//! déployer à côté), et ce qui rend Alley **installable** sur tous les
//! systèmes : le manifeste d'application web, construit avec le module `pwa`
//! d'Active.
//!
//! Le service worker ([`worker`]) garde les pages publiques et les fichiers,
//! pour qu'ils s'ouvrent sans réseau ; jamais l'API ni l'application : un salon
//! ne se vit qu'en ligne, avec ceux qui y sont connectés. Les adresses des
//! fichiers portent la version de l'application (`?v=…`) : un navigateur ne
//! garde jamais un ancien fichier après une mise à jour.

use std::borrow::Cow;
use std::sync::LazyLock;

use paquets::active::pwa::{Manifest, version};
use paquets::prelude::*;
use paquets::vitesse::{Response, header};

use crate::i18n::{LANGS, Lang};
use crate::{Site, legal, pages, style};

/// `(chemin, type, contenu)` d'un fichier servi sous `/assets/`.
pub type File = (&'static str, &'static str, Cow<'static, [u8]>);

/// Les styles, écrits en Rust (`src/style/`) et rendus une fois.
static FILES: LazyLock<Vec<File>> = LazyLock::new(|| {
    let css = "text/css; charset=utf-8";
    let mut files: Vec<File> = vec![
        (
            "/assets/site.css",
            css,
            Cow::Owned(style::site().into_bytes()),
        ),
        (
            "/assets/app.css",
            css,
            Cow::Owned(style::app().into_bytes()),
        ),
    ];
    files.extend(
        STATIC
            .iter()
            .map(|(path, kind, bytes)| (*path, *kind, Cow::Borrowed(*bytes))),
    );
    files
});

/// Chaque fichier servi sous `/assets/`.
pub fn files() -> &'static [File] {
    &FILES
}

const STATIC: &[(&str, &str, &[u8])] = &[
    // Le navigateur, en Rust compilé en WebAssembly (`client/`), et la colle
    // générée par wasm-bindgen pour le charger.
    (
        WASM_JS,
        "text/javascript; charset=utf-8",
        include_bytes!(concat!(env!("OUT_DIR"), "/alley_web.js")),
    ),
    (
        WASM,
        "application/wasm",
        include_bytes!(concat!(env!("OUT_DIR"), "/alley_web_bg.wasm")),
    ),
    (
        "/assets/favicon.svg",
        "image/svg+xml",
        include_bytes!("../web/favicon.svg"),
    ),
    (
        "/assets/icon-192.png",
        "image/png",
        include_bytes!("../web/icons/icon-192.png"),
    ),
    (
        "/assets/icon-512.png",
        "image/png",
        include_bytes!("../web/icons/icon-512.png"),
    ),
    (
        "/assets/icon-maskable-512.png",
        "image/png",
        include_bytes!("../web/icons/icon-maskable-512.png"),
    ),
    (
        "/assets/apple-touch-icon.png",
        "image/png",
        include_bytes!("../web/icons/apple-touch-icon.png"),
    ),
    // Les captures montrées à l'installation (téléphone et ordinateur).
    (
        "/assets/screenshots/narrow-fr.webp",
        "image/webp",
        include_bytes!("../web/screenshots/narrow-fr.webp"),
    ),
    (
        "/assets/screenshots/wide-fr.webp",
        "image/webp",
        include_bytes!("../web/screenshots/wide-fr.webp"),
    ),
    (
        "/assets/screenshots/narrow-en.webp",
        "image/webp",
        include_bytes!("../web/screenshots/narrow-en.webp"),
    ),
    (
        "/assets/screenshots/wide-en.webp",
        "image/webp",
        include_bytes!("../web/screenshots/wide-en.webp"),
    ),
    (
        "/assets/screenshots/narrow-es.webp",
        "image/webp",
        include_bytes!("../web/screenshots/narrow-es.webp"),
    ),
    (
        "/assets/screenshots/wide-es.webp",
        "image/webp",
        include_bytes!("../web/screenshots/wide-es.webp"),
    ),
];

/// La colle de wasm-bindgen et le module WebAssembly du navigateur.
pub const WASM_JS: &str = "/assets/alley_web.js";
pub const WASM: &str = "/assets/alley_web_bg.wasm";

/// Le navigateur a-t-il été compilé (`cargo xtask web`) ?
pub fn has_wasm() -> bool {
    files()
        .iter()
        .any(|(path, _, bytes)| *path == WASM && !bytes.is_empty())
}

/// La version de l'application : change dès qu'un fichier change.
pub fn build_version() -> &'static str {
    static VERSION: LazyLock<String> = LazyLock::new(|| {
        let mut parts: Vec<&[u8]> = files().iter().map(|(_, _, bytes)| &bytes[..]).collect();
        parts.push(env!("CARGO_PKG_VERSION").as_bytes());
        version(parts)
    });
    &VERSION
}

/// L'adresse d'un fichier de `/assets/`, avec la version de l'application.
pub fn versioned(site: &Site, path: &str) -> String {
    format!("{}?v={}", site.url(path), build_version())
}

/// Le manifeste d'une langue : `/manifest.webmanifest`,
/// `/en/manifest.webmanifest`…
pub fn manifest_url(lang: Lang) -> String {
    lang.path("/manifest.webmanifest")
}
/// La page qu'ouvre l'application installée.
pub const START_URL: &str = "/app/";
pub const THEME_COLOR: &str = "#16131f";
/// Le fond de la vitrine, clair et sombre (`--bg` de `src/style/site.rs`).
pub const SITE_COLORS: [(&str, &str); 2] = [("light", "#faf9fe"), ("dark", "#0f0d16")];

/// Le manifeste d'une langue : nom, icônes, couleurs, plein écran, captures et
/// raccourcis (que le module `pwa` d'Active ne connaît pas encore).
pub fn manifest(site: &Site, lang: Lang) -> String {
    let t = lang.texts();
    let l = legal::labels(lang);
    let base = Manifest::new(t.manifest_name)
        .short_name("Alley")
        .description(t.manifest_description)
        .id(site.url(&lang.path(START_URL)))
        .start_url(site.url(&lang.path(START_URL)))
        .scope(site.url("/"))
        .display("standalone")
        .theme_color(THEME_COLOR)
        .background_color(THEME_COLOR)
        .lang(lang.code())
        .categories(["social", "communication", "productivity"])
        .icon(site.url("/assets/icon-192.png"), "192x192", "image/png")
        .icon(site.url("/assets/icon-512.png"), "512x512", "image/png")
        .maskable_icon(
            site.url("/assets/icon-maskable-512.png"),
            "512x512",
            "image/png",
        )
        .to_json();
    let shot = |form: &str, sizes: &str, label: &str| {
        json!({
            "src": site.url(&format!("/assets/screenshots/{form}-{}.webp", lang.code())),
            "sizes": sizes,
            "type": "image/webp",
            "form_factor": form,
            "label": label,
        })
    };
    let shortcut = |name: &str, path: &str| {
        json!({
            "name": name,
            "url": site.url(&lang.path(path)),
            "icons": [{ "src": site.url("/assets/icon-192.png"), "sizes": "192x192", "type": "image/png" }],
        })
    };
    let mut manifest: serde_json::Value =
        serde_json::from_str(&base).expect("le manifeste est du JSON");
    manifest["dir"] = json!("ltr");
    manifest["screenshots"] = json!([
        shot("narrow", "780x1688", t.cta_enter),
        shot("wide", "1280x800", t.headline),
    ]);
    manifest["shortcuts"] = json!([
        shortcut(t.open_app, START_URL),
        shortcut(l.faq, "/#faq"),
        shortcut(legal::docs(lang)[2].title, "/privacy/"),
    ]);
    manifest.to_string()
}

/// Le service worker du site (`/sw.js`) : `web/sw.js`, avec la liste exacte de
/// ce qu'il a le droit de garder ([`pages::public`] et les fichiers). Sa
/// version change dès qu'une page ou un fichier change.
pub fn worker(site: &Site) -> String {
    let rendered: Vec<(String, String)> = pages::public(site)
        .into_iter()
        .map(|(path, page)| (site.url(&path), page.render()))
        .collect();
    let mut parts = vec![build_version().as_bytes()];
    for (path, html) in &rendered {
        parts.extend([path.as_bytes(), html.as_bytes()]);
    }
    let public: Vec<&String> = rendered.iter().map(|(path, _)| path).collect();
    let mut kept: Vec<String> = files()
        .iter()
        .map(|(path, _, _)| *path)
        .filter(|path| !path.starts_with("/assets/screenshots/"))
        .map(|path| site.url(path))
        .collect();
    // Gardé dès la première visite : l'accueil et la page hors ligne dans
    // chaque langue, avec leurs styles, le programme et les images.
    let mut precache: Vec<String> = [WASM_JS, WASM, "/assets/site.css"]
        .iter()
        .map(|path| versioned(site, path))
        .collect();
    precache.extend(
        [
            "/assets/favicon.svg",
            "/assets/icon-192.png",
            "/assets/apple-touch-icon.png",
        ]
        .iter()
        .map(|path| site.url(path)),
    );
    let mut offline = serde_json::Map::new();
    for lang in LANGS {
        let page = site.url(&lang.path(pages::OFFLINE));
        let manifest = site.url(&manifest_url(lang));
        precache.extend([site.url(&lang.path("/")), page.clone(), manifest.clone()]);
        kept.push(manifest);
        offline.insert(lang.code().into(), page.into());
    }
    include_str!("../web/sw.js")
        .replace("__VERSION__", &version(parts))
        .replace("__BASE__", &json!(site.url("/")).to_string())
        .replace("__PAGES__", &json!(public).to_string())
        .replace("__FILES__", &json!(kept).to_string())
        .replace("__PRECACHE__", &json!(precache).to_string())
        .replace("__OFFLINE__", &json!(offline).to_string())
}

pub fn routes(app: &mut App, site: &Site) {
    for (path, kind, bytes) in files() {
        let bytes: &'static [u8] = bytes;
        app.get(path, move |_| async move {
            Response::new()
                .header(header::CONTENT_TYPE, *kind)
                .header(header::CACHE_CONTROL, "no-cache")
                .send(bytes)
        });
    }
    for lang in LANGS {
        let manifest = manifest(site, lang);
        app.get(&manifest_url(lang), move |_| {
            let manifest = manifest.clone();
            async move {
                Response::new()
                    .header(header::CONTENT_TYPE, "application/manifest+json")
                    .header(header::CACHE_CONTROL, "no-cache")
                    .send(manifest)
            }
        });
    }
    let worker = worker(site);
    app.get("/sw.js", move |_| {
        let worker = worker.clone();
        async move {
            Response::new()
                .header(header::CONTENT_TYPE, "text/javascript; charset=utf-8")
                .header(header::CACHE_CONTROL, "no-cache")
                .send(worker)
        }
    });
    // L'icône que cherchent les navigateurs de bureau à la racine.
    app.get("/favicon.ico", |_| async {
        Redirect::permanent("/assets/favicon.svg")
    });
    app.get("/apple-touch-icon.png", |_| async {
        Redirect::permanent("/assets/apple-touch-icon.png")
    });
}
