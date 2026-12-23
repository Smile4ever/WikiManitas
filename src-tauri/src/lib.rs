pub mod beoordeling;
pub mod ai;
pub mod artikel;
pub mod bron;
pub mod claude_code;
pub mod bz2;
pub mod db;
pub mod iabot;
pub mod links;
pub mod doorverwijs;
pub mod dump;
pub mod probleemlijst;
pub mod regels;
pub mod sjabloonhulp;
pub mod sjablonen;
pub mod scan;
pub mod vandaal;
pub mod vertaal;
pub mod voorstel;
pub mod werkbank;
pub mod wiki;
pub mod wdschrijf;
pub mod wikidata;

use db::{Db, Instellingen, Item};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager, State};
use wiki::{Opslag, Wiki};

type Res<T> = Result<T, String>;

pub struct Staat {
    db: Mutex<Db>,
    bezig: AtomicBool,
    stop: AtomicBool,
    opslaan: tokio::sync::Mutex<()>,
    werkmap: std::path::PathBuf,
    /// Aangemelde sessie, met de gegevens waarvoor ze geldt. Alleen in het geheugen.
    sessie: tokio::sync::Mutex<HashMap<String, Arc<Wiki>>>,
    /// Titels die nog in het venster van IABot ingevuld moeten worden.
    iabot: Mutex<Vec<String>>,
    laatste: Mutex<Option<std::time::Instant>>,
    noodrem: Mutex<Option<Noodrem>>,
}
impl Staat {
    fn db(&self) -> MutexGuard<'_, Db> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
    async fn aangemeld(&self, i: &Instellingen) -> Res<Arc<Wiki>> {
        let ww = geheim(if i.hoofd { "wikipedia_hoofd" } else { "wikipedia" });
        let sleutel = format!("{}\n{}\n{ww}", i.api_url, i.gebruiker);
        let mut s = self.sessie.lock().await;
        if let Some(w) = s.get(&sleutel) {
            return Ok(w.clone());
        }
        let w = Arc::new(Wiki::nieuw(&i.api_url, &i.gebruiker)?);
        w.aanmelden(&i.gebruiker, &ww).await?;
        s.insert(sleutel, w.clone());
        Ok(w)
    }
    /// Houdt de ingestelde pauze tussen twee bewerkingen aan.
    async fn wacht_beurt(&self, i: &Instellingen) {
        let pauze = std::time::Duration::from_secs(i.pauze);
        let over = { let l = self.laatste.lock().unwrap_or_else(|e| e.into_inner()); l.map_or(Default::default(), |t| pauze.saturating_sub(t.elapsed())) };
        tokio::time::sleep(over).await;
        *self.laatste.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now());
    }
    /// Weigert op te slaan zolang er een ongelezen bericht op de overlegpagina staat.
    async fn controleer_noodrem(&self, i: &Instellingen, w: &Wiki) -> Res<()> {
        if !i.noodrem {
            return Ok(());
        }
        let huidig = || self.noodrem.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(n) = huidig() {
            return Err(n.tekst);
        }
        let account = account(i);
        let sleutel = format!("overleg:{}:{account}", i.api_url);
        let (rev, wie, wat) = w.laatste_revisie(&format!("User talk:{account}")).await?;
        let gezien = self.db().waarde(&sleutel)?.and_then(|s| s.parse::<i64>().ok());
        // De eerste keer is de huidige toestand het vertrekpunt.
        if gezien.is_none() || wie == account {
            return self.db().zet_waarde(&sleutel, &rev.to_string());
        }
        if gezien == Some(rev) {
            return Ok(());
        }
        let tekst = format!("Gestopt: {} schreef op je overlegpagina{}{}.", if wie.is_empty() { "iemand" } else { &wie }, i.ander.as_ref().map_or(String::new(), |a| format!(" op {}", a.host)), if wat.is_empty() { String::new() } else { format!(" ({wat})") });
        *self.noodrem.lock().unwrap_or_else(|e| e.into_inner()) = Some(Noodrem { sleutel, revisie: rev, tekst: tekst.clone(), wiki: i.host() });
        Err(tekst)
    }
    fn start(&self) -> Res<Bezig<'_>> {
        if self.bezig.swap(true, SeqCst) {
            return Err("Er loopt al een taak.".into());
        }
        self.stop.store(false, SeqCst);
        Ok(Bezig(self))
    }
}
#[derive(Clone, Serialize)]
pub struct Noodrem {
    sleutel: String,
    revisie: i64,
    tekst: String,
    wiki: String,
}
pub struct Bezig<'a>(&'a Staat);
impl Drop for Bezig<'_> {
    fn drop(&mut self) {
        self.0.bezig.store(false, SeqCst);
    }
}

#[derive(Clone, Serialize)]
struct Voortgang {
    tekst: String,
    klaar: usize,
    totaal: usize,
}
fn meld(app: &AppHandle, tekst: String, klaar: usize, totaal: usize) {
    let _ = app.emit("voortgang", Voortgang { tekst, klaar, totaal });
}

/// Accountnaam zonder het deel na @ van een botwachtwoord.
pub fn account(i: &Instellingen) -> String {
    sjablonen::naam_van(i.gebruiker.split('@').next().unwrap_or(""))
}

/// Open tabbladen, als JSON van het venster. Alleen plaatsen, geen paginateksten.
#[tauri::command]
fn tabs(s: State<Staat>) -> Res<Option<String>> {
    s.db().waarde("tabs")
}
#[tauri::command]
fn tabs_bewaar(s: State<Staat>, tabs: String) -> Res<()> {
    s.db().zet_waarde("tabs", &tabs)
}
#[tauri::command]
fn noodrem(s: State<Staat>) -> Option<Noodrem> {
    s.noodrem.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
#[tauri::command]
fn noodrem_vrij(s: State<Staat>) -> Res<()> {
    if let Some(n) = s.noodrem.lock().unwrap_or_else(|e| e.into_inner()).take() {
        s.db().zet_waarde(&n.sleutel, &n.revisie.to_string())?;
    }
    Ok(())
}
#[tauri::command]
fn open_adres(app: AppHandle, s: State<Staat>, wat: String, wiki: Option<String>) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let van = s.noodrem.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|n| n.wiki.clone()).filter(|_| wat == "overleg").unwrap_or_default();
    let i = s.db().instellingen()?.voor(if wat == "dumps" { wiki.as_deref().unwrap_or("") } else { &van })?;
    let mut u = url::Url::parse(&i.api_url.replace("api.php", "index.php")).map_err(|_| "Ongeldig API-adres")?;
    match wat.as_str() {
        "overleg" => { u.query_pairs_mut().append_pair("title", &format!("User talk:{}", account(&i))); }
        "dumps" => u = url::Url::parse(&format!("https://dumps.wikimedia.org/{}/", i.site())).map_err(|_| "Onbekend adres")?,
        _ => return Err("Onbekend adres".into()),
    }
    app.opener().open_url(u.as_str(), None::<&str>).map_err(|e| e.to_string())
}

/// Opent een pagina, geschiedenis of verschil van Wikipedia in de browser.
#[tauri::command]
fn open_wiki(app: AppHandle, s: State<Staat>, wiki: Option<String>, titel: String, diff: Option<i64>, oud: Option<i64>) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let mut u = url::Url::parse(&s.db().instellingen()?.voor(wiki.as_deref().unwrap_or(""))?.api_url.replace("api.php", "index.php")).map_err(|_| "Ongeldig API-adres")?;
    {
        let mut q = u.query_pairs_mut();
        match (diff, oud) {
            (Some(d), Some(o)) => { q.append_pair("diff", &d.to_string()).append_pair("oldid", &o.to_string()); }
            (Some(d), None) => { q.append_pair("diff", &d.to_string()); }
            _ => { q.append_pair("title", &titel).append_pair("action", "history"); }
        }
    }
    app.opener().open_url(u.as_str(), None::<&str>).map_err(|e| e.to_string())
}

/// Opent de vertaalde bronversie of het Wikidata-item in de browser.
#[tauri::command]
fn open_bron(app: AppHandle, taal: String, rev: i64, wikidata: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let u = if ok(&wikidata) { format!("https://www.wikidata.org/wiki/{wikidata}") } else if ok(&taal) { format!("https://{taal}.wikipedia.org/w/index.php?oldid={rev}") } else { return Err("Ongeldige link".into()) };
    app.opener().open_url(u, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
async fn kies_dump(app: AppHandle, s: State<'_, Staat>) -> Res<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    let (stuur, ontvang) = tokio::sync::oneshot::channel();
    app.dialog().file().add_filter("Databasedump", &["bz2", "xml"]).pick_file(move |p| { let _ = stuur.send(p); });
    let Some(p) = ontvang.await.ok().flatten().and_then(|p| p.into_path().ok()) else { return Ok(None) };
    let p = p.display().to_string();
    let db = s.db();
    let mut i = db.instellingen()?;
    i.dump_pad = p.clone();
    db.bewaar_instellingen(&i)?;
    Ok(Some(p))
}

/// Doorzoekt een dump. Met `taak` komen de titels in die taak, anders worden het kandidaat-zinnen.
#[tauri::command]
async fn dump_zoeken(app: AppHandle, s: State<'_, Staat>, taak: Option<i64>, vraag: dump::Vraag) -> Res<String> {
    let _bezig = s.start()?;
    let mut i = s.db().instellingen()?;
    if i.dump_pad != vraag.pad {
        i.dump_pad = vraag.pad.clone();
        s.db().bewaar_instellingen(&i)?;
    }
    meld(&app, "Dump openen".into(), 0, 0);
    let jaar = chrono::Datelike::year(&chrono::Local::now());
    let (woorden, app2) = (i.woorden.clone(), app.clone());
    let (treffers, n, gestopt) = tauri::async_runtime::spawn_blocking(move || {
        let s = app2.state::<Staat>();
        let laatste = std::cell::Cell::new(std::time::Instant::now());
        dump::doorzoek(&vraag, taak.is_none().then_some(&woorden[..]), jaar, |gelezen, totaal, n, t| {
            if laatste.get().elapsed().as_millis() > 300 {
                laatste.set(std::time::Instant::now());
                meld(&app2, format!("{n} pagina's gelezen, {t} gevonden, {}%", gelezen * 100 / totaal.max(1)), (gelezen * 100 / totaal.max(1)) as usize, 100);
            }
            !s.stop.load(SeqCst)
        })
    }).await.map_err(|e| e.to_string())??;
    let voor = if gestopt { "Gestopt. " } else { "" };
    if let Some(id) = taak {
        let titels: Vec<String> = treffers.into_iter().map(|t| t.titel).collect();
        let k = werkbank::voeg_titels_toe(&s, id, &titels)?;
        return Ok(format!("{voor}{n} pagina's gelezen, {} gevonden, {k} nieuw in de lijst.", titels.len()));
    }
    let mut k = 0;
    for t in &treffers {
        for v in &t.zinnen {
            k += s.db().voeg_toe(t.id, &t.titel, "Databasedump", v)? as usize;
        }
    }
    Ok(format!("{voor}{n} pagina's gelezen, {k} nieuwe kandidaten."))
}

// Geheimen staan in de sleutelbos van het besturingssysteem, nooit in de database.
const GEHEIMEN: [(&str, &str); 3] = [("wikipedia_hoofd", "WIKIMANITAS_WIKI_HOOFD"), ("anthropic", "WIKIMANITAS_API_KEY"), ("wikipedia", "WIKIMANITAS_WIKI_PASS")];
fn geheim(naam: &str) -> String {
    let env = GEHEIMEN.iter().find(|g| g.0 == naam).and_then(|g| std::env::var(g.1).ok());
    env.or_else(|| keyring::Entry::new("wikimanitas", naam).ok()?.get_password().ok()).unwrap_or_default()
}

#[tauri::command(async)]
fn geheim_status() -> HashMap<&'static str, bool> {
    GEHEIMEN.iter().map(|g| (g.0, !geheim(g.0).is_empty())).collect()
}
#[tauri::command(async)]
fn geheim_zet(naam: String, waarde: String) -> Res<()> {
    if !GEHEIMEN.iter().any(|g| g.0 == naam) {
        return Err("Onbekend geheim".into());
    }
    let e = keyring::Entry::new("wikimanitas", &naam).map_err(|e| format!("Sleutelbos: {e}"))?;
    let waarde = waarde.trim();
    if waarde.is_empty() {
        return match e.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("Sleutelbos: {e}")),
        };
    }
    e.set_password(waarde).map_err(|e| format!("Sleutelbos: {e}"))
}

#[tauri::command]
fn instellingen(s: State<Staat>) -> Res<Instellingen> {
    s.db().instellingen()
}
#[tauri::command]
fn bewaar_instellingen(s: State<Staat>, mut nieuw: Instellingen) -> Res<()> {
    let u = url::Url::parse(&nieuw.api_url).map_err(|_| "Ongeldig API-adres")?;
    if u.scheme() != "https" && !cfg!(debug_assertions) {
        return Err("Het API-adres moet met https beginnen.".into());
    }
    nieuw.categorieen.retain(|c| !c.trim().is_empty());
    nieuw.woorden.retain(|c| !c.trim().is_empty());
    if nieuw.ai_route != "api" {
        nieuw.ai_route = "claude_code".into();
    }
    let standaard = nieuw.host();
    nieuw.wikis.retain(|w| w.host != standaard && db::wikihost(&w.host).as_ref() == Some(&w.host));
    nieuw.diepte = nieuw.diepte.min(5);
    nieuw.per_ronde = nieuw.per_ronde.clamp(1, 100);
    nieuw.zoekopdrachten = nieuw.zoekopdrachten.min(10);
    nieuw.pauze = nieuw.pauze.min(300);
    for g in [&mut nieuw.prijs_in, &mut nieuw.prijs_uit, &mut nieuw.max_kosten] {
        *g = if g.is_finite() { g.clamp(0.0, 10_000.0) } else { 0.0 };
    }
    nieuw.max_artikelen = nieuw.max_artikelen.clamp(1, 50_000);
    s.db().bewaar_instellingen(&nieuw)
}
#[tauri::command]
fn lijst(s: State<Staat>, status: String) -> Res<Vec<Item>> {
    s.db().lijst(&status, 500)
}
#[tauri::command]
fn tellingen(s: State<Staat>) -> Res<HashMap<String, i64>> {
    s.db().tellingen()
}
#[tauri::command]
fn stop(s: State<Staat>) {
    s.stop.store(true, SeqCst);
}

#[tauri::command]
async fn test_wiki(s: State<'_, Staat>) -> Res<String> {
    let i = s.db().instellingen()?;
    let naam = Wiki::nieuw(&i.api_url, &i.gebruiker)?.aanmelden(&i.gebruiker, &geheim("wikipedia")).await?;
    Ok(format!("Aangemeld als {naam}."))
}

#[tauri::command]
async fn zoek(app: AppHandle, s: State<'_, Staat>) -> Res<String> {
    let _bezig = s.start()?;
    let i = s.db().instellingen()?;
    let w = Wiki::nieuw(&i.api_url, &i.gebruiker)?;
    let jaar = chrono::Datelike::year(&chrono::Local::now());
    let (mut gezien, mut nieuw, mut fouten) = (HashSet::new(), 0, vec![]);
    let n = i.categorieen.len().max(1);
    // Elke startcategorie krijgt een eigen deel, zodat de eerste niet alles opslokt.
    for (k, start) in i.categorieen.iter().enumerate() {
        let grens = i.max_artikelen * (k + 1) / n;
        meld(&app, format!("Subcategorieën van {start} ophalen"), gezien.len(), i.max_artikelen);
        let cats = match w.categorieen(start, i.diepte, 1000).await {
            Ok(c) => c,
            Err(e) => { fouten.push(e); continue }
        };
        'cats: for cat in cats {
            let mut verder = vec![];
            loop {
                if s.stop.load(SeqCst) {
                    return Ok(format!("Gestopt. {nieuw} nieuwe kandidaten in {} artikelen.", gezien.len()));
                }
                if gezien.len() >= grens {
                    break 'cats;
                }
                let ps = w.artikelen(&cat, &mut verder).await?;
                for p in ps {
                    if gezien.len() < grens && gezien.insert(p.id) {
                        for v in scan::zoek(&p.tekst, &i.woorden, jaar) {
                            nieuw += s.db().voeg_toe(p.id, &p.titel, start, &v)? as usize;
                        }
                    }
                }
                meld(&app, format!("{cat}: {nieuw} nieuwe kandidaten"), gezien.len(), i.max_artikelen);
                if verder.is_empty() {
                    break;
                }
            }
        }
    }
    let basis = format!("{nieuw} nieuwe kandidaten in {} artikelen.", gezien.len());
    match (fouten.is_empty(), gezien.is_empty()) {
        (true, _) => Ok(basis),
        (_, true) => Err(fouten.join(" ")),
        _ => Ok(format!("{basis} {}", fouten.join(" "))),
    }
}

#[tauri::command]
async fn claude_status(s: State<'_, Staat>, pad: String) -> Res<claude_code::Status> {
    claude_code::status(&claude_code::vind(&pad)?, &s.werkmap).await
}

/// De taal van de schermen. De AI schrijft haar uitleg voor de redacteur daarin; alles voor Wikipedia blijft Nederlands.
static SCHERMTAAL: Mutex<String> = Mutex::new(String::new());

/// Voegt een wiki van Wikimedia toe, na controle dat ze bestaat. Geeft haar naam terug.
#[tauri::command]
async fn wiki_toevoegen(s: State<'_, Staat>, wiki: String) -> Res<String> {
    let mut i = s.db().instellingen()?;
    let host = db::wikihost(&wiki).ok_or("Dit is geen wiki van Wikimedia. Geef een taalcode zoals en, of een adres zoals commons.wikimedia.org.")?;
    if host == i.host() || i.wikis.iter().any(|w| w.host == host) {
        return Ok(host);
    }
    let info = Wiki::nieuw(&i.api_van(&host), &i.gebruiker)?.wikigegevens().await.map_err(|e| format!("{host} is niet bereikbaar. {e}"))?;
    i.wikis.push(db::WikiKeuze { host: host.clone(), ..info });
    s.db().bewaar_instellingen(&i)?;
    Ok(host)
}

#[tauri::command]
fn schermtaal(taal: String) {
    *SCHERMTAAL.lock().unwrap_or_else(|e| e.into_inner()) = taal;
}

fn taalregel(taal: &str, ander: Option<&db::WikiKeuze>) -> String {
    let naam = match taal {
        "en" => "Engels", "zh" => "Chinees (vereenvoudigd)", "hi" => "Hindi", "es" => "Spaans", "ar" => "Arabisch", "fr" => "Frans",
        "bn" => "Bengaals", "pt" => "Portugees", "id" => "Indonesisch", "ur" => "Urdu", _ => "Nederlands",
    };
    if let Some(a) = ander {
        return format!("\n\nDeze opdracht gaat over {}, niet over de Nederlandstalige Wikipedia. Volg de opmaak en de gebruiken van die wiki. De redacteur leest {naam}: schrijf antwoord, uitleg, toelichting, twijfels en waarom in het {naam}. Alles wat op de wiki kan komen, zoals wikitekst, nieuwe zinnen, reden en bericht, schrijf je in de taal van die wiki (taalcode {}).", a.host, a.taal);
    }
    if naam == "Nederlands" {
        return String::new();
    }
    format!("\n\nDe redacteur leest {naam}. Schrijf deze velden in het {naam}: antwoord, uitleg, toelichting, twijfels en waarom. Alle andere velden kunnen op Wikipedia terechtkomen en blijven Nederlands, zoals wikitekst, vertaling, nieuwe zinnen, reden, bericht en beschrijving.")
}

/// De gekozen AI-route, met optioneel de API als vervolg wanneer Claude Code zijn limiet bereikt.
pub struct Assistent {
    claude: Option<claude_code::ClaudeCode>,
    api: Option<ai::Ai>,
    limiet: AtomicBool,
    model: String,
    max_tokens: u64,
    max_kosten: f64,
    ronde: Mutex<ai::Verbruik>,
    ander: Option<db::WikiKeuze>,
    /// Verbruik dat nog in de database moet.
    open: Mutex<Vec<(&'static str, ai::Verbruik)>>,
}
impl Assistent {
    fn tel(&self, route: &'static str, v: ai::Verbruik) {
        self.ronde.lock().unwrap_or_else(|e| e.into_inner()).erbij(&v);
        self.open.lock().unwrap_or_else(|e| e.into_inner()).push((route, v));
    }
    fn stand(&self) -> String {
        self.ronde.lock().unwrap_or_else(|e| e.into_inner()).tekst()
    }
    /// Schrijft het verbruik weg en zegt of de ronde moet stoppen.
    fn boek(&self, s: &Staat) -> Option<String> {
        let rijen = std::mem::take(&mut *self.open.lock().unwrap_or_else(|e| e.into_inner()));
        for (route, v) in rijen.iter().filter(|r| r.1.tokens() > 0) {
            let _ = s.db().0.execute("INSERT INTO verbruik(route,model,invoer,uitvoer,zoek,kosten) VALUES(?1,?2,?3,?4,?5,?6)",
                rusqlite::params![route, self.model, v.invoer as i64, v.uitvoer as i64, v.zoek as i64, v.kosten]);
        }
        let r = *self.ronde.lock().unwrap_or_else(|e| e.into_inner());
        if (self.max_tokens > 0 && r.tokens() >= self.max_tokens) || (self.max_kosten > 0.0 && r.kosten >= self.max_kosten) {
            return Some(format!("Je grens per ronde is bereikt ({}).", r.tekst()));
        }
        None
    }
    fn nieuw(i: &Instellingen, werkmap: &std::path::Path) -> Res<Self> {
        let via_claude = i.ai_route != "api";
        if i.max_kosten > 0.0 && (!via_claude || i.terugval_api) && (i.prijs_in <= 0.0 || i.prijs_uit <= 0.0) {
            return Err("Vul bij Instellingen de prijs per miljoen tokens in; zonder prijs kan de kostengrens niet werken.".into());
        }
        let claude = via_claude.then(|| claude_code::vind(&i.claude_pad)).transpose()?.map(|pad| claude_code::ClaudeCode {
            pad, werkmap: werkmap.into(), model: i.model.clone(), zoekopdrachten: i.zoekopdrachten,
        });
        let api = (!via_claude || i.terugval_api).then(|| ai::Ai {
            basis: std::env::var("ANTHROPIC_BASE_URL").unwrap_or_else(|_| "https://api.anthropic.com".into()),
            sleutel: geheim("anthropic"), model: i.model.clone(), zoekopdrachten: i.zoekopdrachten, prijs_in: i.prijs_in, prijs_uit: i.prijs_uit,
        });
        Ok(Self { ander: i.ander.clone(), claude, api, limiet: false.into(), model: i.model.clone(), max_tokens: i.max_tokens, max_kosten: i.max_kosten, ronde: Default::default(), open: Default::default() })
    }
    async fn vraag(&self, systeem: &str, tekst: &str, schema: &serde_json::Value) -> Res<(serde_json::Value, &'static str)> {
        let systeem = &format!("{systeem}{}", taalregel(&SCHERMTAAL.lock().unwrap_or_else(|e| e.into_inner()), self.ander.as_ref()));
        if let (Some(c), false) = (&self.claude, self.limiet.load(SeqCst)) {
            match c.vraag(systeem, tekst, schema).await {
                Ok((o, t)) => {
                    self.tel("Claude Code", t);
                    return Ok((o, "Claude Code"));
                }
                Err(ai::Fout::Limiet(_)) if self.api.is_some() => self.limiet.store(true, SeqCst),
                Err(ai::Fout::Limiet(m) | ai::Fout::Anders(m)) => return Err(m),
            }
        }
        let mut t = ai::Verbruik::default();
        let o = self.api.as_ref().ok_or("Geen AI-route ingesteld")?.vraag(systeem, tekst, schema, &mut t).await;
        self.tel("Anthropic API", t);
        Ok((o?, "Anthropic API"))
    }
}

async fn maak_voorstel(w: &Wiki, ai: &Assistent, mut it: Item, eerder: &[serde_json::Value]) -> Res<Item> {
    let vandaag = chrono::Local::now().date_naive();
    // De zin kan intussen verdwenen zijn, zeker als hij uit een oudere dump komt. Dat scheelt een AI-vraag.
    let nog = w.paginas(std::slice::from_ref(&it.titel)).await?.first().is_some_and(|(_, p)| p.tekst.matches(&it.zin).count() == 1);
    if !nog {
        it.status = "conflict".into();
        it.melding = "Deze zin staat niet meer zo in het artikel.".into();
        return Ok(it);
    }
    if it.toegevoegd.is_none() {
        it.toegevoegd = w.dateer(&it.titel, &it.anker).await.unwrap_or(None);
    }
    let vraag = ai::vraagtekst(&ai::Zin {
        titel: &it.titel, alinea: &it.alinea, zin: &it.zin, signaal: &it.signaal,
        toegevoegd: it.toegevoegd.as_deref().and_then(|t| t.get(..10)), vandaag: &vandaag.to_string(),
    }, eerder);
    let (o, herkomst) = ai.vraag(ai::SYSTEEM, &vraag, &ai::schema()).await?;
    let o: ai::Oordeel = serde_json::from_value(o).map_err(|_| "De AI gaf een onleesbaar antwoord")?;
    it.herkomst = herkomst.into();
    it.concept.clear();
    it.ai_nieuw.clear();
    it.afkeurreden.clear();
    it.reden = o.reden.clone();
    it.soort = o.soort.clone();
    it.melding.clear();
    it.nieuw = o.nieuwe_zin.trim().to_string();
    it.bron_url = o.bron_url.trim().into();
    it.bron_titel = o.bron_titel.clone();
    it.bron_citaat = o.bron_citaat.clone();
    it.bron_fout = None;
    it.samenvatting = if o.soort == "dateren" { "Verouderde formulering tijdvast gemaakt" } else { "Verouderde informatie bijgewerkt" }.to_string() + " (AI-voorstel, nagekeken door mens)";
    let bruikbaar = !it.nieuw.is_empty() && it.nieuw != it.zin;
    it.status = match o.oordeel.as_str() {
        "tijdloos" => "tijdloos",
        "verouderd" if bruikbaar => "voorstel",
        _ => "twijfel",
    }.into();
    if it.status != "tijdloos" && bruikbaar && o.soort == "actualiseren" {
        let lokaal = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
        match bron::controleer(&it.bron_url, &it.bron_citaat, lokaal).await {
            Ok(()) => it.nieuw.push_str(&voorstel::voetnoot(&o, vandaag)),
            Err(e) => {
                it.bron_fout = Some(e);
                it.status = "twijfel".into();
            }
        }
    }
    Ok(it)
}

#[tauri::command]
async fn maak_voorstellen(app: AppHandle, s: State<'_, Staat>) -> Res<String> {
    let _bezig = s.start()?;
    let i = s.db().instellingen()?;
    let ai = Assistent::nieuw(&i, &s.werkmap)?;
    let w = Wiki::nieuw(&i.api_url, &i.gebruiker)?;
    let rij = s.db().lijst("kandidaat", i.per_ronde)?;
    let (totaal, mut goed) = (rij.len(), 0);
    let eerder = if i.ai_leren { s.db().zinvoorbeelden()? } else { vec![] };
    if totaal == 0 {
        return Err("Er zijn geen kandidaten. Zoek eerst in de categorieën.".into());
    }
    for (k, it) in rij.into_iter().enumerate() {
        if s.stop.load(SeqCst) {
            return Ok(format!("Gestopt na {k} zinnen; {goed} klaar om te beoordelen."));
        }
        meld(&app, format!("AI beoordeelt {}, {}", it.titel, ai.stand()), k, totaal);
        let r = tokio::select! {
            r = maak_voorstel(&w, &ai, it, &eerder) => r,
            // Stoppen breekt ook een lopend verzoek of subprocess af.
            _ = async { while !s.stop.load(SeqCst) { tokio::time::sleep(std::time::Duration::from_millis(150)).await } } => continue,
        };
        let vol = ai.boek(&s);
        let it = r.map_err(|e| format!("Gestopt na {k} zinnen. {e}"))?;
        goed += (it.status == "voorstel") as usize;
        s.db().bewaar(&it)?;
        let _ = app.emit("bijgewerkt", ());
        if let Some(m) = vol.filter(|_| k + 1 < totaal) {
            return Ok(format!("{} zinnen beoordeeld, {goed} voorstellen klaar. {m}", k + 1));
        }
    }
    if s.stop.load(SeqCst) {
        return Ok(format!("Gestopt; {goed} voorstellen klaar."));
    }
    let limiet = if ai.limiet.load(SeqCst) { " De limiet van Claude Code werd bereikt; de rest ging via de API." } else { "" };
    Ok(format!("{totaal} zinnen beoordeeld, {goed} voorstellen klaar ({}).{limiet}", ai.stand()))
}

#[tauri::command]
fn controleer(s: State<Staat>, id: i64, tekst: String) -> Res<Vec<String>> {
    let it = s.db().haal(id)?;
    Ok(voorstel::controles(&it.zin, &tekst, &it.bron_citaat, it.toegevoegd.as_deref(), it.soort == "actualiseren"))
}

/// De enige plek waar iets op Wikipedia wordt opgeslagen: één item, na een klik.
#[tauri::command]
async fn goedkeur(s: State<'_, Staat>, id: i64, tekst: String, samenvatting: String) -> Res<Item> {
    let _slot = s.opslaan.lock().await;
    let i = s.db().instellingen()?;
    let mut it = s.db().haal(id)?;
    if !matches!(it.status.as_str(), "voorstel" | "twijfel" | "proef" | "conflict") {
        return Err("Dit voorstel is al afgehandeld.".into());
    }
    let tekst = tekst.trim();
    if tekst.is_empty() || tekst == it.zin {
        return Err("De nieuwe zin is leeg of gelijk aan de oude.".into());
    }
    if samenvatting.trim().is_empty() {
        return Err("Vul een bewerkingssamenvatting in.".into());
    }
    if it.ai_nieuw.is_empty() && !it.nieuw.is_empty() && tekst != it.nieuw {
        it.ai_nieuw = it.nieuw.clone();
    }
    it.concept.clear();
    it.nieuw = tekst.into();
    it.samenvatting = samenvatting.trim().into();
    it.melding.clear();
    if i.proefmodus {
        it.status = "proef".into();
    } else {
        s.controleer_noodrem(&i, s.aangemeld(&i).await?.as_ref()).await?;
        s.wacht_beurt(&i).await;
        let mut r = s.aangemeld(&i).await?.bewerk(it.page_id, &it.zin, &it.nieuw, &it.samenvatting, i.botvlag).await;
        if matches!(&r, Err(e) if e == wiki::SESSIE_VERLOPEN) {
            s.sessie.lock().await.clear();
            r = s.aangemeld(&i).await?.bewerk(it.page_id, &it.zin, &it.nieuw, &it.samenvatting, i.botvlag).await;
        }
        match r? {
            Opslag::Gelukt(r) => {
                it.status = "gepubliceerd".into();
                it.revisie = Some(r);
            }
            Opslag::Conflict(m) => {
                it.status = "conflict".into();
                it.melding = m;
            }
        }
    }
    s.db().bewaar(&it)?;
    Ok(it)
}

#[tauri::command]
fn keur_af(s: State<Staat>, id: i64, reden: String) -> Res<()> {
    let db = s.db();
    let mut it = db.haal(id)?;
    if matches!(it.status.as_str(), "gepubliceerd" | "teruggedraaid") {
        return Err("Dit is al gepubliceerd; draai het terug op Wikipedia.".into());
    }
    it.status = "afgekeurd".into();
    it.afkeurreden = reden.trim().chars().take(300).collect();
    db.bewaar(&it)
}
/// Zet een afgehandeld item terug in de wachtrij.
#[tauri::command]
fn zet_terug(s: State<Staat>, id: i64) -> Res<()> {
    let db = s.db();
    let mut it = db.haal(id)?;
    if matches!(it.status.as_str(), "gepubliceerd" | "teruggedraaid") {
        return Err("Dit is al gepubliceerd.".into());
    }
    it.status = if it.nieuw.is_empty() { "kandidaat" } else if it.bron_fout.is_some() { "twijfel" } else { "voorstel" }.into();
    it.melding.clear();
    db.bewaar(&it)
}

/// Draait een eigen bewerking terug, met één nieuwe poging als de sessie verlopen is.
async fn terugdraaien(s: &Staat, mut i: Instellingen, page_id: i64, revisie: i64, samenvatting: &str, hoofd: bool) -> Res<Opslag> {
    if hoofd {
        i = i.als_hoofd();
    }
    if i.proefmodus {
        return Err("Zet eerst de proefmodus uit om een bewerking terug te draaien.".into());
    }
    let _slot = s.opslaan.lock().await;
    s.wacht_beurt(&i).await;
    // Geen noodrem hier: na een klacht wil je juist kunnen terugdraaien.
    let kort: String = format!("{}: {samenvatting}", if i.ander.is_some() { "Reverted own edit" } else { "Eigen bewerking teruggedraaid" }).chars().take(480).collect();
    let r = s.aangemeld(&i).await?.draai_terug(page_id, revisie, &kort, i.botvlag).await;
    if matches!(&r, Err(e) if e == wiki::SESSIE_VERLOPEN) {
        s.sessie.lock().await.clear();
        return s.aangemeld(&i).await?.draai_terug(page_id, revisie, &kort, i.botvlag).await;
    }
    r
}

#[tauri::command]
async fn zin_terugdraaien(s: State<'_, Staat>, id: i64) -> Res<String> {
    let mut it = s.db().haal(id)?;
    let (Some(rev), true) = (it.revisie.filter(|r| *r > 0), it.status == "gepubliceerd") else {
        return Err("Alleen een gepubliceerde bewerking kan teruggedraaid worden.".into());
    };
    let i = s.db().instellingen()?;
    match terugdraaien(&s, i, it.page_id, rev, &it.samenvatting, false).await? {
        Opslag::Gelukt(r) => {
            it.status = "teruggedraaid".into();
            it.revisie = Some(r);
            s.db().bewaar(&it)?;
            Ok(format!("{}: teruggedraaid.", it.titel))
        }
        Opslag::Conflict(m) => Err(format!("{}: {m}", it.titel)),
    }
}

#[tauri::command]
fn zin_concept(s: State<Staat>, id: i64, concept: String) -> Res<()> {
    s.db().0.execute("UPDATE item SET concept=?2 WHERE id=?1 AND status IN ('voorstel','twijfel','proef','conflict')", rusqlite::params![id, concept]).map(|_| ()).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct VerbruikRij {
    route: String,
    tokens: i64,
    zoek: i64,
    kosten: f64,
}
/// Verbruik van deze maand per AI-route.
#[tauri::command]
fn verbruik(s: State<Staat>) -> Res<Vec<VerbruikRij>> {
    let db = s.db();
    let mut q = db.0.prepare("SELECT route,sum(invoer+uitvoer),sum(zoek),sum(kosten) FROM verbruik WHERE dag>=date('now','localtime','start of month') GROUP BY route ORDER BY route").map_err(|e| e.to_string())?;
    let r = q.query_map([], |r| Ok(VerbruikRij { route: r.get(0)?, tokens: r.get(1)?, zoek: r.get(2)?, kosten: r.get(3)? })).map_err(|e| e.to_string())?.collect::<Result<_, _>>().map_err(|e| e.to_string());
    r
}

#[tauri::command]
fn zinnen_inzicht(s: State<Staat>) -> Res<werkbank::Inzicht> {
    let db = s.db();
    let mut q = db.0.prepare("SELECT signaal,status,ai_nieuw<>'',titel,afkeurreden FROM item WHERE status IN ('proef','gepubliceerd','afgekeurd','teruggedraaid') ORDER BY gewijzigd DESC").map_err(|e| e.to_string())?;
    let rijen = q.query_map([], |r| Ok((vec![r.get::<_, String>(0)?], r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    // "zal in 2009" en "zal in 2011" horen bij hetzelfde signaal.
    let cijfers = regex::Regex::new(r"\b(?:19|20)\d\d\b").unwrap();
    Ok(werkbank::Inzicht::uit(rijen.into_iter().map(|(v, a, b, c, d)| (v.iter().map(|x| regels::kort(&cijfers.replace_all(&x.to_lowercase(), "[jaar]"), 50)).collect(), a, b, c, d))))
}

#[tauri::command]
fn open_link(app: AppHandle, s: State<Staat>, id: i64, wat: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    let (it, i) = { let db = s.db(); (db.haal(id)?, db.instellingen()?) };
    let basis = i.api_url.replace("api.php", "index.php");
    let u = match (wat.as_str(), it.revisie) {
        ("bron", _) => it.bron_url,
        ("wijziging", Some(r)) => format!("{basis}?diff={r}"),
        ("geschiedenis", _) => format!("{basis}?curid={}&action=history", it.page_id),
        _ => format!("{basis}?curid={}", it.page_id),
    };
    if !matches!(url::Url::parse(&u).map_err(|_| "Ongeldige link")?.scheme(), "http" | "https") {
        return Err("Ongeldige link".into());
    }
    app.opener().open_url(u, None::<&str>).map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let map = match std::env::var_os("WIKIMANITAS_DATA") {
                Some(p) => p.into(),
                None => app.path().app_data_dir()?,
            };
            std::fs::create_dir_all(&map)?;
            let werkmap = map.join("claude-werkmap");
            std::fs::create_dir_all(&werkmap)?;
            let db = Db::open(&map.join("wikimanitas.db"))?;
            app.manage(Staat { db: Mutex::new(db), bezig: false.into(), stop: false.into(), opslaan: Default::default(), werkmap, sessie: Default::default(), laatste: Default::default(), noodrem: Default::default(), iabot: Default::default() });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            geheim_status, geheim_zet, claude_status, schermtaal, beoordeling::beoordeel, beoordeling::beoordeel_bron, beoordeling::beoordeel_ai, wiki_toevoegen, vandaal::vandaal_samenvatting, instellingen, bewaar_instellingen, lijst, tellingen, stop, test_wiki, zoek, maak_voorstellen,
            controleer, goedkeur, keur_af, zet_terug, open_link,
            zin_terugdraaien, zin_concept, zinnen_inzicht, verbruik, werkbank::pagina_terugdraaien, werkbank::pagina_concept, werkbank::taak_inzicht,
            noodrem, noodrem_vrij, open_adres, kies_dump, dump_zoeken,
            werkbank::probleemlijst_laden, werkbank::probleemlijst_afwerken,
            vandaal::vandaal_ophalen, vandaal::vandaal_bekijken, vandaal::vandaal_bijdragen, wikidata::wd_item, wikidata::wd_zoek, wikidata::wd_nalopen, wdschrijf::wd_zet, wdschrijf::wd_nieuw, wdschrijf::wd_toevoegen, wdschrijf::wd_terug, wdschrijf::wd_kandidaten, wdschrijf::wd_eigenschap, wdschrijf::wd_vergelijk, wikidata::wd_ai,
            sjabloonhulp::sjabloon_zoek, sjabloonhulp::sjabloon_info, sjabloonhulp::sjabloon_plek, sjabloonhulp::sjabloon_bouw,
            artikel::artikelen, artikel::artikel_nieuw, artikel::artikel, artikel::artikel_bewaar, artikel::artikel_weg, artikel::artikel_controle, artikel::artikel_opzet, artikel::artikel_bron, artikel::artikel_bron_zet, artikel::artikel_bron_weg, artikel::artikel_voetnoot,
            artikel::artikel_chat, artikel::artikel_voorstel, artikel::artikel_vertaling, artikel::artikel_voorbeeld, artikel::artikel_plaatsen,
            vertaal::vertaal_nieuw, vertaal::vertalingen, vertaal::vertaling, vertaal::vertaal_bewaar, vertaal::vertaal_titel, vertaal::vertaal_weg, vertaal::vertaal_controle, vertaal::vertaal_ai, vertaal::vertaal_voorbeeld, vertaal::vertaal_plaatsen, open_bron,
            werkbank::los_hulp, werkbank::samenvattingen, werkbank::taak_terugdraaien, werkbank::opslag, werkbank::opslag_opruimen, werkbank::logboek, vandaal::vandaal_ai, vandaal::vandaal_gezien, vandaal::vandaal_terugdraaien, vandaal::vandaal_bericht, vandaal::test_hoofd,
            iabot::iabot_openen, iabot::iabot_nakijken, werkbank::los_openen, werkbank::overzicht, open_wiki, tabs, tabs_bewaar,
            werkbank::typo_laden, werkbank::typo_info, werkbank::lijst_combineren, werkbank::lijst_sorteren, werkbank::lijst_splitsen,
            werkbank::taken, werkbank::taak_nieuw, werkbank::taak_bewaar, werkbank::taak_weg, werkbank::fixes, werkbank::importeer,
            werkbank::lijst_maken, werkbank::lijst_plakken, werkbank::lijst_filteren, werkbank::voorbereiden, werkbank::proef,
            werkbank::paginas, werkbank::pagina, werkbank::pagina_meldingen, werkbank::pagina_goedkeur, werkbank::pagina_status,
            werkbank::voorbeeld, werkbank::open_pagina, werkbank::exporteer
        ])
        .run(tauri::generate_context!())
        .expect("WikiManitas kon niet starten");
}

#[cfg(test)]
mod taaltests {
    #[test]
    fn taal_voor_ai() {
        assert_eq!(super::taalregel("nl", None), "");
        assert!(super::taalregel("ur", None).contains("in het Urdu") && super::taalregel("ur", None).contains("blijven Nederlands"));
        let a = super::db::WikiKeuze { host: "fr.wikipedia.org".into(), taal: "fr".into(), ..Default::default() };
        let r = super::taalregel("nl", Some(&a));
        assert!(r.contains("fr.wikipedia.org") && r.contains("in het Nederlands") && r.contains("taalcode fr"));
    }
}
