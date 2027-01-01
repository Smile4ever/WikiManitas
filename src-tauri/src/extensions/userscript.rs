//! User scripts, such as those of Greasemonkey: one file, with what it needs in the comment at the top.
//! It becomes the files of an extension for pages, so that everything after this treats it as one.
use super::manifest::plain;
use super::package::{self, Files};
use crate::Res;
use base64::Engine;
use serde_json::{json, Map};
use sha2::{Digest, Sha256, Sha384, Sha512};
use url::Url;

const SCRIPT: &str = "script.user.js";
const MOST_FILES: usize = 40;
/// What a script may ask for with `@grant`, and the permission of an extension that belongs to it. The functions are in `web.js`.
/// `GM_getValue` answers right away: what is stored is already in the script when it starts.
const GRANTS: [(&str, &str); 33] = [
    ("GM_getResourceText", ""),
    ("GM.getResourceText", ""),
    ("GM_getResourceURL", ""),
    ("GM.getResourceUrl", ""),
    ("GM_xmlhttpRequest", ""),
    ("GM.xmlHttpRequest", ""),
    ("none", ""),
    ("window.close", "tabs"),
    ("GM_info", ""),
    ("GM.info", ""),
    ("GM_notification", "notifications"),
    ("GM.notification", "notifications"),
    ("GM_addStyle", ""),
    ("GM.addStyle", ""),
    ("GM_openInTab", "tabs"),
    ("GM.openInTab", "tabs"),
    ("GM.getValue", "storage"),
    ("GM.setValue", "storage"),
    ("GM.deleteValue", "storage"),
    ("GM.listValues", "storage"),
    ("GM_getValue", "storage"),
    ("GM_setValue", "storage"),
    ("GM_deleteValue", "storage"),
    ("GM_listValues", "storage"),
    ("GM_log", ""),
    ("GM.log", ""),
    ("GM_setClipboard", "clipboardWrite"),
    ("GM.setClipboard", "clipboardWrite"),
    ("GM_registerMenuCommand", "contextMenus"),
    ("GM.registerMenuCommand", "contextMenus"),
    ("GM_unregisterMenuCommand", "contextMenus"),
    ("GM.unregisterMenuCommand", "contextMenus"),
    ("unsafeWindow", ""),
];

/// The lines `// @key value` at the top, or nothing if this is not a user script.
pub fn header(bytes: &[u8]) -> Option<Vec<(String, String)>> {
    let text = std::str::from_utf8(plain(bytes)).ok()?;
    let mut lines = text
        .lines()
        .map(|l| l.trim().strip_prefix("//").map(str::trim));
    lines.find(|l| *l == Some("==UserScript=="))?;
    let mut all = vec![];
    for l in lines {
        match l {
            Some("==/UserScript==") => return Some(all),
            Some(l) => {
                if let Some(l) = l.strip_prefix('@') {
                    let (k, v) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
                    all.push((k.to_string(), v.trim().to_string()));
                }
            }
            None => {}
        }
    }
    None
}
pub fn one<'a>(header: &'a [(String, String)], key: &str) -> &'a str {
    header.iter().find(|(k, _)| k == key).map_or("", |(_, v)| v)
}
/// The same script has the same name and namespace in every version.
fn id(name: &str, namespace: &str) -> String {
    let hash = Sha256::digest(format!("{name}\n{namespace}"));
    let short: String = hash.iter().take(4).map(|b| format!("{b:02x}")).collect();
    let ascii = name.chars().filter(char::is_ascii_alphanumeric).take(40);
    let word: String = ascii.collect::<String>().to_lowercase();
    format!("{word}.{short}@userscript")
}
/// An address as `src/pattern.js` understands it. `@include` has a few more ways to write one.
fn pattern(s: &str) -> Res<String> {
    lazy!(GOOD, r"^(\*|https?)://(\*|(\*\.)?[^/*]+)/");
    let wide = s.replacen("http*://", "*://", 1);
    if s == "*" || s == "<all_urls>" {
        Ok("<all_urls>".into())
    } else if GOOD.is_match(&wide) {
        Ok(wide)
    } else {
        Err(format!(
            "WikiManitas does not understand this address in the user script: {s}"
        ))
    }
}
/// The picture of `@icon`, as a file of the extension, or nothing. Only one that is in the script itself: nothing is downloaded for it.
fn icon(header: &[(String, String)]) -> Option<(String, Vec<u8>)> {
    let data = one(header, "icon").strip_prefix("data:image/")?;
    let (kind, data) = data.split_once(";base64,")?;
    let end = match kind {
        "png" | "jpeg" | "gif" | "webp" => kind,
        "svg+xml" => "svg",
        "x-icon" | "vnd.microsoft.icon" => "ico",
        _ => return None,
    };
    let coder = base64::engine::general_purpose::STANDARD;
    Some((format!("icon.{end}"), coder.decode(data).ok()?))
}
/// The files of an extension that does the same, or nothing if this is not a user script.
pub fn files(bytes: &[u8]) -> Option<Res<Files>> {
    let header = header(bytes)?;
    Some(made(&header, bytes, &[]))
}

/// A file from elsewhere that a script needs: with a name for `@resource`, and without one for `@require`.
struct Need {
    name: Option<String>,
    url: Url,
}
struct Got {
    need: Need,
    kind: String,
    bytes: Vec<u8>,
}
fn unreachable(url: &str) -> String {
    format!("WikiManitas cannot download a file that this user script needs: {url}")
}
fn needs(header: &[(String, String)], local: bool) -> Res<Vec<Need>> {
    let mut all = vec![];
    for (k, v) in header {
        let (name, address) = match k.as_str() {
            "require" => (None, v.as_str()),
            "resource" => {
                let (n, a) = v.split_once(char::is_whitespace).unwrap_or((v, ""));
                (Some(n.to_string()), a.trim())
            }
            _ => continue,
        };
        let url = Url::parse(address).ok();
        let url = url.filter(|u| u.scheme() == "https" || (local && u.scheme() == "http"));
        let url = url.ok_or_else(|| unreachable(address))?;
        all.push(Need { name, url });
    }
    if all.len() > MOST_FILES {
        return Err("This extension is too large.".into());
    }
    Ok(all)
}
/// Is this the file that the script means? It can say so behind the address, as `#sha256=...` or `#sha256-...`, in hex or base64.
fn right(url: &Url, bytes: &[u8]) -> bool {
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let coder = base64::engine::general_purpose::STANDARD;
    url.fragment().unwrap_or("").split([',', ';']).all(|one| {
        let Some((how, hash)) = one.split_once(['=', '-']) else {
            return true;
        };
        let own = match how {
            "sha256" => Sha256::digest(bytes).to_vec(),
            "sha384" => Sha384::digest(bytes).to_vec(),
            "sha512" => Sha512::digest(bytes).to_vec(),
            _ => return true,
        };
        hash.eq_ignore_ascii_case(&hex(&own)) || hash == coder.encode(&own)
    })
}
async fn download(need: Need, local: bool) -> Res<Got> {
    let mut u = need.url.clone();
    for _ in 0..6 {
        let bad = |_| unreachable(need.url.as_str());
        let (status, headers, bytes) =
            crate::source::request("GET", u.as_str(), vec![], vec![], local)
                .await
                .map_err(bad)?;
        let header = |k: &str| headers.iter().find(|h| h.0 == k).map(|h| h.1.as_str());
        if let (300..=399, Some(to)) = (status, header("location")) {
            let next = u.join(to).ok();
            let next = next.filter(|n| n.scheme() == "https" || local);
            u = next.ok_or_else(|| unreachable(need.url.as_str()))?;
            continue;
        }
        if status != 200 {
            break;
        }
        if !right(&need.url, &bytes) {
            return Err("The download of this extension is not right. Try again.".into());
        }
        let kind = header("content-type").unwrap_or("application/octet-stream");
        let kind = kind.split(';').next().unwrap_or("").trim().to_string();
        return Ok(Got { need, kind, bytes });
    }
    Err(unreachable(need.url.as_str()))
}
/// A user script that needs other files becomes a package with those files. They are only fetched now, so what you allow is what runs.
/// Anything else stays as it is.
pub async fn complete(bytes: Vec<u8>) -> Res<Vec<u8>> {
    let Some(header) = header(&bytes) else {
        return Ok(bytes);
    };
    let local = cfg!(debug_assertions) && std::env::var_os("WIKIMANITAS_TEST").is_some();
    let needs = needs(&header, local)?;
    if needs.is_empty() {
        return Ok(bytes);
    }
    let mut got = vec![];
    let mut size = 0;
    for n in needs {
        let g = download(n, local).await?;
        size += g.bytes.len();
        if size > 15 << 20 {
            return Err("This extension is too large.".into());
        }
        got.push(g);
    }
    package::write(&made(&header, &bytes, &got)?)
}
fn made(header: &[(String, String)], bytes: &[u8], got: &[Got]) -> Res<Files> {
    let all = |keys: &[&str]| -> Vec<&str> {
        let these = header.iter().filter(|(k, _)| keys.contains(&k.as_str()));
        these.map(|(_, v)| v.as_str()).collect()
    };
    let refused = |what: &str| {
        Err(format!(
            "This extension asks for '{what}', which WikiManitas does not give."
        ))
    };
    // `complete` fetches these first.
    if all(&["require", "resource"]).len() != got.len() {
        return refused("@require");
    }
    let grants = all(&["grant"]);
    let mut permissions: Vec<&str> = vec![];
    for g in &grants {
        match GRANTS.iter().find(|(name, _)| name == g) {
            Some((_, p)) if p.is_empty() || permissions.contains(p) => {}
            Some((_, p)) => permissions.push(p),
            None => return refused(g),
        }
    }
    let patterns = |keys: &[&str]| all(keys).into_iter().map(pattern).collect::<Res<Vec<_>>>();
    let matches = patterns(&["match", "include"])?;
    if matches.is_empty() {
        return Err("This user script does not say on which pages it works.".into());
    }
    // Where it may send something. A script that does not say so may go everywhere, and the screen for installing shows that.
    let mut net: Vec<String> = vec![];
    if grants
        .iter()
        .any(|g| g.to_ascii_lowercase().ends_with("xmlhttprequest"))
    {
        for c in all(&["connect"]) {
            match c {
                "*" => net.push("<all_urls>".into()),
                "self" => net.extend(matches.clone()),
                "localhost" => {}
                host => net.push(format!("*://*.{host}/*")),
            }
        }
        if all(&["connect"]).is_empty() {
            net.push("<all_urls>".into());
        }
    }
    let (mut files, mut js) = (Files::new(), vec![]);
    let (mut resources, mut sources) = (Map::new(), vec![]);
    for (n, g) in got.iter().enumerate() {
        let file = match &g.need.name {
            None => format!("require-{n}.js"),
            Some(_) => format!("resource-{n}"),
        };
        match &g.need.name {
            None => js.push(file.clone()),
            Some(name) => {
                resources.insert(name.clone(), json!({"file": file, "kind": g.kind}));
            }
        }
        files.insert(file, g.bytes.clone());
        let host = g.need.url.host_str().unwrap_or("").to_string();
        if !sources.contains(&host) {
            sources.push(host);
        }
    }
    js.push(SCRIPT.into());
    let name = one(header, "name");
    let mut manifest = json!({
        "manifest_version": 3,
        "name": name,
        "version": one(header, "version"),
        "description": one(header, "description"),
        "author": one(header, "author"),
        "browser_specific_settings": {"gecko": {"id": id(name, one(header, "namespace"))}},
        "content_scripts": [{"matches": matches, "exclude_matches": patterns(&["exclude", "exclude-match"])?, "js": js}],
        "permissions": permissions,
        "host_permissions": net,
        "userscript": grants,
        "resources": resources,
        "sources": sources,
    });
    if let Some((file, picture)) = icon(header) {
        manifest["icons"] = json!({"32": file});
        files.insert(file, picture);
    }
    files.insert("manifest.json".into(), manifest.to_string().into());
    files.insert(SCRIPT.into(), bytes.to_vec());
    Ok(files)
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::{manifest, package};
    use super::*;

    /// The first lines of Firepatrol.
    pub const PATROL: &str = "// ==UserScript==\r\n// @name\t\tFirepatrol\r\n// @version\t4.2.2\r\n// @namespace itsafeature.org\r\n// @description\t    Mark changes\r\n// @match https://*/*diff=*\r\n// @match https://*/*wiki*\r\n// @grant window.close\r\n// @grant GM_notification\r\n// @downloadURL https://example.org/x.user.js\r\n// ==/UserScript==\r\nlet a = 1;";

    #[test]
    fn a_script_becomes_an_extension() {
        let files = package::read(PATROL.as_bytes()).unwrap();
        let m = manifest::read(&files, "en").unwrap();
        assert_eq!(
            (m.id.as_str(), m.name.as_str(), m.version.as_str()),
            ("firepatrol.cc9a0d0a@userscript", "Firepatrol", "4.2.2")
        );
        assert_eq!(m.permissions, ["tabs", "notifications"]);
        assert!(m.ignored.is_empty(), "{:?}", m.ignored);
        let p = m.page.unwrap();
        assert!(p.userscript && p.options.is_none());
        assert_eq!(
            p.content[0].matches,
            ["https://*/*diff=*", "https://*/*wiki*"]
        );
        assert_eq!(p.content[0].js, [SCRIPT]);
    }
    #[test]
    fn keeps_its_icon() {
        let of = |icon: &str| {
            let s = PATROL.replace("@downloadURL https://example.org/x.user.js", icon);
            let files = package::read(s.as_bytes()).unwrap();
            let m = manifest::read(&files, "en").unwrap();
            assert!(m.ignored.is_empty(), "{:?}", m.ignored);
            m.icon
        };
        for good in [
            "data:image/png;base64,Zm9v",
            "data:image/svg+xml;base64,Zm9v",
        ] {
            assert_eq!(of(&format!("@icon   {good}")), good);
        }
        // Larger than a manifest may be.
        let large = format!("data:image/png;base64,{}", "Zm9v".repeat(20_000));
        assert_eq!(of(&format!("@icon {large}")), large);
        for none in [
            "https://example.org/a.png",
            "data:image/png;base64,?",
            "data:text/html;base64,Zm9v",
            "",
        ] {
            assert_eq!(of(&format!("@icon {none}")), "", "{none}");
        }
    }
    #[test]
    fn refuses_what_it_cannot_do() {
        for (from, to, said) in [
            ("GM_notification", "GM_webRequest", "'GM_webRequest'"),
            ("GM_notification", "GM_cookie", "'GM_cookie'"),
            ("@downloadURL", "@require", "'@require'"),
            ("https://*/*wiki*", "/wiki.*/", "this address"),
            ("@match", "@other", "on which pages"),
        ] {
            let e = package::read(PATROL.replace(from, to).as_bytes()).unwrap_err();
            assert!(e.contains(said), "{to}: {e}");
        }
        // Without the end of the header it is just a file.
        assert!(files(PATROL.replace("==/User", "").as_bytes()).is_none());
        assert!(files(b"let a = 1;").is_none());
    }
    #[test]
    fn brings_the_files_it_needs() {
        let hash = "#sha256=2C26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae";
        let asks = PATROL.replace(
            "// @downloadURL https://example.org/x.user.js",
            &format!("// @require https://cdn.example.org/a.js{hash}\r\n// @resource  style   https://example.org/s.css"),
        );
        let h = header(asks.as_bytes()).unwrap();
        let mut n = needs(&h, false).unwrap().into_iter();
        let (a, s) = (n.next().unwrap(), n.next().unwrap());
        assert!(right(&a.url, b"foo") && !right(&a.url, b"bar") && right(&s.url, b"bar"));
        let got = |need, bytes: &[u8]| Got {
            need,
            kind: "text/css".into(),
            bytes: bytes.to_vec(),
        };
        let files = made(&h, asks.as_bytes(), &[got(a, b"foo"), got(s, b"p{}")]).unwrap();
        let files = package::read(&package::write(&files).unwrap()).unwrap();
        let m = manifest::read(&files, "en").unwrap();
        assert!(m.ignored.is_empty(), "{:?}", m.ignored);
        assert_eq!(m.id, "firepatrol.cc9a0d0a@userscript");
        let p = m.page.unwrap();
        assert_eq!(p.sources, ["cdn.example.org", "example.org"]);
        assert_eq!(p.content[0].js, ["require-0.js", SCRIPT]);
        assert_eq!(files["resource-1"], b"p{}");
        for bad in ["http://example.org/a.js", "a.js", "file:///c:/a.js"] {
            let h = [("require".to_string(), bad.to_string())];
            assert!(needs(&h, false).is_err(), "{bad}");
        }
    }
    #[test]
    fn addresses_of_include() {
        assert_eq!(pattern("http*://x.org/*").unwrap(), "*://x.org/*");
        assert_eq!(pattern("*").unwrap(), "<all_urls>");
        let net = |s: String| {
            let m = manifest::read(&files(s.as_bytes()).unwrap().unwrap(), "en").unwrap();
            m.page.unwrap().net
        };
        assert!(net(PATROL.into()).is_empty());
        let asks = PATROL.replace("GM_notification", "GM_xmlhttpRequest");
        assert_eq!(net(asks.clone()), ["<all_urls>"]);
        let one = asks.replace(
            "@downloadURL https://example.org/x.user.js",
            "@connect example.org",
        );
        assert_eq!(net(one), ["*://*.example.org/*"]);
        assert!(pattern("https://nl.wiki*.org/*").is_err());
        assert_ne!(id("Één", "a"), id("Één", "b"));
    }
}
