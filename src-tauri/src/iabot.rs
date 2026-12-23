//! InternetArchiveBot starten in een eigen venster. IABot laat één pagina alleen via zijn website verwerken,
//! met aanmelding bij Wikimedia; daarom vult de app de titels in en klikt de gebruiker zelf.
use crate::{wiki::Wiki, Res, Staat};
use serde::{Deserialize, Serialize};
use tauri::{webview::PageLoadEvent, AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};
use url::Url;

const SLEUTEL: &str = "iabot_basis";

fn thuis() -> String {
    std::env::var("WIKIMANITAS_IABOT").ok().filter(|_| cfg!(debug_assertions)).unwrap_or_else(|| "https://iabot.wmcloud.org/index.php".into())
}

/// Eén pagina gaat naar het formulier voor één pagina, meer pagina's worden een opdracht in de wachtrij.
pub fn adres(basis: &str, wiki: &str, titels: &[String]) -> Res<Url> {
    let mut u = Url::parse(basis).map_err(|e| e.to_string())?;
    match titels {
        [] => return Err("Kies eerst minstens één pagina.".into()),
        [een] => { u.query_pairs_mut().append_pair("page", "runbotsingle").append_pair("wiki", wiki).append_pair("pagesearch", een); }
        _ => { u.query_pairs_mut().append_pair("page", "runbotqueue").append_pair("wiki", wiki); }
    }
    Ok(u)
}

/// Alleen IABot en Wikimedia openen in het venster; de rest gaat naar de gewone browser.
pub fn mag(u: &Url, basis: &str) -> bool {
    let thuis = Url::parse(basis).ok();
    if thuis.is_some_and(|t| t.origin() == u.origin()) || u.as_str() == "about:blank" {
        return true;
    }
    u.scheme() == "https" && u.host_str().is_some_and(|h| ["wikimedia.org", "wikipedia.org", "mediawiki.org"].iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))))
}

fn vraagt(u: &Url, sleutel: &str, waarde: &str) -> bool {
    u.query_pairs().any(|(k, v)| k == sleutel && v == waarde)
}

fn sleutel(i: &crate::db::Instellingen) -> String {
    i.ander.as_ref().map_or_else(|| SLEUTEL.to_string(), |a| format!("{SLEUTEL}:{}", a.host))
}

#[derive(Serialize, Deserialize)]
struct Basis {
    titel: String,
    rev: i64,
}
#[derive(Serialize)]
pub struct Bewerkt {
    titel: String,
    oud: i64,
    nieuw: i64,
    gebruiker: String,
    samenvatting: String,
}

#[tauri::command]
pub async fn iabot_openen(app: AppHandle, s: State<'_, Staat>, wiki: String, tekst: String, browser: bool) -> Res<String> {
    let i = s.db().instellingen()?.voor(&wiki)?;
    if i.proefmodus {
        return Err("IABot slaat zelf op bij Wikipedia, zonder voorstel vooraf. Zet eerst de proefmodus uit bij Instellingen.".into());
    }
    let mut titels = crate::werkbank::titels_uit(&tekst);
    let mut gezien = std::collections::HashSet::new();
    titels.retain(|t| gezien.insert(t.clone()));
    if titels.len() > 5000 {
        return Err("IABot aanvaardt hoogstens 5000 pagina's per opdracht, en 500 als je minder dan 1000 bewerkingen hebt.".into());
    }
    let basis = thuis();
    let u = adres(&basis, &i.site(), &titels)?;
    let revs = Wiki::nieuw(&i.api_url, &i.gebruiker)?.revisies(&titels).await?;
    let ontbreekt: Vec<&str> = titels.iter().filter(|t| !revs.contains_key(*t)).map(String::as_str).collect();
    if !ontbreekt.is_empty() {
        return Err(format!("Deze pagina's bestaan niet: {}.", ontbreekt.iter().take(10).copied().collect::<Vec<_>>().join(", ")));
    }
    let start: Vec<Basis> = titels.iter().map(|t| Basis { titel: t.clone(), rev: revs[t].0 }).collect();
    s.db().zet_waarde(&sleutel(&i), &serde_json::to_string(&start).map_err(|e| e.to_string())?)?;
    if browser {
        use tauri_plugin_opener::OpenerExt;
        app.opener().open_url(u.as_str(), None::<&str>).map_err(|e| e.to_string())?;
        return Ok(if titels.len() > 1 { "IABot staat open in je browser. Plak de titels daar in het tekstvak.".into() } else { "IABot staat open in je browser. Start de analyse daar.".into() });
    }
    *s.iabot.lock().unwrap_or_else(|e| e.into_inner()) = if titels.len() > 1 { titels } else { vec![] };
    if let Some(v) = app.get_webview_window("iabot") {
        v.navigate(u).map_err(|e| e.to_string())?;
        let _ = v.set_focus();
        return Ok("IABot staat open in een apart venster.".into());
    }
    let (app2, basis2) = (app.clone(), basis.clone());
    // Dit venster staat niet in capabilities, dus de website kan geen opdrachten van de app uitvoeren.
    WebviewWindowBuilder::new(&app, "iabot", WebviewUrl::External(u)).title("IABot").inner_size(1000.0, 760.0)
        .on_navigation(move |u| {
            // Na het indienen niet nog eens invullen, anders dien je dezelfde lijst per ongeluk twee keer in.
            if vraagt(u, "action", "submitbotjob") {
                app2.state::<Staat>().iabot.lock().unwrap_or_else(|e| e.into_inner()).clear();
            }
            if mag(u, &basis) {
                return true;
            }
            if matches!(u.scheme(), "http" | "https") {
                use tauri_plugin_opener::OpenerExt;
                let _ = app2.opener().open_url(u.as_str(), None::<&str>);
            }
            false
        })
        .on_page_load(move |v, p| {
            // Het adres in de titelbalk toont waar je je aanmeldt.
            let _ = v.set_title(&format!("IABot: {}", p.url().host_str().unwrap_or("")));
            let eigen = Url::parse(&basis2).is_ok_and(|b| b.origin() == p.url().origin());
            if matches!(p.event(), PageLoadEvent::Finished) && eigen && vraagt(p.url(), "page", "runbotqueue") && !p.url().query_pairs().any(|(k, _)| k == "action") {
                let t = v.state::<Staat>().iabot.lock().unwrap_or_else(|e| e.into_inner()).join("\n");
                if !t.is_empty() {
                    let _ = v.eval(format!("(()=>{{const t=document.querySelector('textarea[name=pagelist]');if(t&&!t.value.trim())t.value={}}})()", serde_json::json!(t)));
                }
            }
        })
        .build().map_err(|e| format!("Het venster van IABot kon niet openen: {e}"))?;
    Ok("IABot staat open in een apart venster.".into())
}

/// Welke pagina's zijn gewijzigd sinds IABot gestart werd?
#[tauri::command]
pub async fn iabot_nakijken(s: State<'_, Staat>, wiki: String) -> Res<Vec<Bewerkt>> {
    let i = s.db().instellingen()?.voor(&wiki)?;
    let start: Vec<Basis> = s.db().waarde(&sleutel(&i))?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if start.is_empty() {
        return Err("Je startte IABot nog niet vanuit deze app.".into());
    }
    let titels: Vec<String> = start.iter().map(|b| b.titel.clone()).collect();
    let nu = Wiki::nieuw(&i.api_url, &i.gebruiker)?.revisies(&titels).await?;
    Ok(start.into_iter().filter_map(|b| {
        let (rev, wie, wat) = nu.get(&b.titel)?.clone();
        (rev != b.rev).then_some(Bewerkt { titel: b.titel, oud: b.rev, nieuw: rev, gebruiker: wie, samenvatting: wat })
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    const B: &str = "https://iabot.wmcloud.org/index.php";
    #[test]
    fn adressen() {
        assert_eq!(adres(B, "nlwiki", &["A&B c".into()]).unwrap().as_str(), "https://iabot.wmcloud.org/index.php?page=runbotsingle&wiki=nlwiki&pagesearch=A%26B+c");
        assert!(adres(B, "nlwiki", &["A".into(), "B".into()]).unwrap().as_str().ends_with("?page=runbotqueue&wiki=nlwiki"));
        assert!(adres(B, "nlwiki", &[]).is_err());
    }
    #[test]
    fn navigatie() {
        let m = |u: &str| mag(&Url::parse(u).unwrap(), B);
        assert!(m("https://iabot.wmcloud.org/x") && m("https://auth.wikimedia.org/nlwiki") && m("https://nl.wikipedia.org/wiki/X"));
        assert!(!m("https://wikimedia.org.voorbeeld.be/") && !m("https://nepwikipedia.org/") && !m("http://nl.wikipedia.org/") && !m("https://web.archive.org/"));
    }
}
