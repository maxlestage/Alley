//! La vitrine : reconnaît l'appareil pour mettre en avant la bonne façon
//! d'installer Alley, et propose le bouton « Installer » là où le navigateur
//! le permet (Chrome, Edge, Android, Windows, ChromeOS, Linux).

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsValue;

use crate::dom::*;
use crate::i18n::{self, Lang, t};

fn detect_os() -> Option<&'static str> {
    let nav = window().navigator();
    let ua = nav.user_agent().unwrap_or_default();
    let data = get(&nav, "userAgentData");
    let platform = get(&data, "platform")
        .as_string()
        .or_else(|| nav.platform().ok())
        .unwrap_or_default();
    let touch = get(&nav, "maxTouchPoints").as_f64().unwrap_or_default() > 1.0;
    // Les iPad récents se présentent comme des Mac : on les reconnaît au tactile.
    if ["iPhone", "iPad", "iPod"].iter().any(|d| ua.contains(d))
        || (platform.contains("Mac") && touch)
    {
        Some("ios")
    } else if ua.contains("Android") {
        Some("android")
    } else if ua.contains("CrOS") {
        Some("chromeos")
    } else if platform.contains("Win") {
        Some("windows")
    } else if platform.contains("Mac") {
        Some("macos")
    } else if platform.contains("Linux") {
        Some("linux")
    } else {
        None
    }
}

const LANG_KEY: &str = "alley.lang";

/// La langue de la vitrine : celle de la page. À la première visite d'une
/// page française, un navigateur réglé en anglais ou en espagnol est envoyé
/// vers la même page dans sa langue ; un choix fait dans le sélecteur est retenu, signé
/// ([`crate::vault`]) : un choix modifié hors d'Alley est ignoré.
fn page_lang() -> Lang {
    document()
        .document_element()
        .and_then(|e| e.get_attribute("lang"))
        .and_then(|l| Lang::parse(&l))
        .unwrap_or(Lang::Fr)
}

async fn follow_saved_lang() {
    for link in query_all("[data-lang]") {
        let code = link.get_attribute("data-lang").unwrap_or_default();
        let href = link.get_attribute("href").unwrap_or_default();
        listen_forever(&link, "click", move |e| {
            // Le choix est signé avant de quitter la page.
            e.prevent_default();
            let (code, href) = (code.clone(), href.clone());
            spawn(async move {
                crate::vault::write(LANG_KEY, &code).await;
                let _ = window().location().set_href(&href);
            });
        });
    }
    let page = page_lang();
    let saved = crate::vault::read(LANG_KEY)
        .await
        .and_then(|l| Lang::parse(&l));
    let browser = window()
        .navigator()
        .language()
        .and_then(|l| Lang::parse(&l));
    let wanted = saved.or(browser).unwrap_or(page);
    // La page « hors ligne » et l'erreur 404 s'affichent à l'adresse demandée : on y reste,
    // pour pouvoir réessayer.
    let at_home = query("[data-lang=\"fr\"]").and_then(|link| link.get_attribute("href"))
        == window().location().pathname().ok();
    if page == Lang::Fr
        && wanted != Lang::Fr
        && at_home
        && let Some(same_page) = query(&format!("[data-lang=\"{}\"]", wanted.code()))
            .and_then(|link| link.get_attribute("href"))
    {
        // La partie visée (`#faq`) est la même dans les trois langues.
        let hash = window().location().hash().unwrap_or_default();
        let _ = window().location().replace(&format!("{same_page}{hash}"));
    }
}

pub fn start() {
    crate::app::register_worker();
    i18n::set_lang(page_lang());
    spawn(follow_saved_lang());
    let os = detect_os();
    if let Some(os) = os
        && let Some(card) = query(&format!(".platform[data-os=\"{os}\"]"))
    {
        let _ = card.class_list().add_1("current");
        if let Some(parent) = card.parent_element() {
            let _ = parent.prepend_with_node_1(&card);
        }
    }
    let standalone = matches_media("(display-mode: standalone)")
        || get(&window().navigator(), "standalone").as_bool() == Some(true);
    if standalone {
        say(t().installed_already);
    } else if os == Some("ios") {
        say(t().install_ios);
    }
    // Les boutons « Installer » (la partie Installer et le pied de page)
    // n'apparaissent que si le navigateur sait installer.
    let deferred: Rc<RefCell<Option<JsValue>>> = Rc::new(RefCell::new(None));
    {
        let deferred = deferred.clone();
        listen_forever(&window(), "beforeinstallprompt", move |e| {
            e.prevent_default();
            *deferred.borrow_mut() = Some(e.into());
            show_install(true);
            say(t().install_one_click);
        });
    }
    for button in query_all("[data-install]") {
        let deferred = deferred.clone();
        listen_forever(&button, "click", move |_| {
            let Some(prompt) = deferred.borrow_mut().take() else {
                return;
            };
            let _ = call(&prompt, "prompt", &[]);
            show_install(false);
        });
    }
    listen_forever(&window(), "appinstalled", move |_| {
        show_install(false);
        say(t().installed_now);
    });
}

/// La ligne d'aide de la partie « Installer » (absente des autres pages).
fn say(text: &str) {
    if let Some(hint) = by_id("install-hint") {
        hint.set_text_content(Some(text));
    }
}

fn show_install(on: bool) {
    for button in query_all("[data-install]") {
        let _ = button.toggle_attribute_with_force("hidden", !on);
    }
}
