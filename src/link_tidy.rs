//! Links without trackers, and drawn short.
//!
//! What is pasted or sent loses known tracking parameters and AMP wrappers
//! ([`clean_text`]). Only parameters that always track go: the rest of a query
//! is often the page itself (`?v=` on YouTube, `?q=` in a search), so it stays.
//! Nothing is fetched. What is drawn is short ([`shown`]), while the message,
//! its copies and a click keep the whole address.
//!
//! The rules are those of cha7 (`web/src/lib/text.ts`), with two made stricter
//! so that they never break a link: see [`amp_copy`] and [`query_free`].

use reqwest::Url;

/// Parameters that only ever track, on any site. `utm_*` go as well.
const TRACKERS: &[&str] = &[
    "fbclid",
    "gclid",
    "gclsrc",
    "gbraid",
    "wbraid",
    "dclid",
    "msclkid",
    "twclid",
    "ttclid",
    "li_fat_id",
    "yclid",
    "igshid",
    "igsh",
    "mc_cid",
    "mc_eid",
    "_hsenc",
    "_hsmi",
    "mkt_tok",
    "oly_anon_id",
    "oly_enc_id",
    "vero_id",
    "ref_src",
    "ref_url",
    "amp_js_v",
    "amp_gsa",
    "usqp",
];

/// Whether the parameter asks for the AMP copy of a page. `?amp=fender` and
/// `?outputType=pdf` are the page's own.
fn asks_for_amp(key: &str, value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    match key {
        "amp" => matches!(value.as_str(), "" | "1" | "true" | "yes" | "amp"),
        "outputtype" => value == "amp",
        _ => false,
    }
}

/// Parameters that track on these sites only: elsewhere they may mean
/// something.
const SITE_TRACKERS: &[(&[&str], &[&str])] = &[
    (&["youtube.com", "youtu.be"], &["si", "feature", "pp"]),
    (&["spotify.com"], &["si", "context"]),
    (&["twitter.com", "x.com"], &["s", "t"]),
    (&["imdb.com"], &["ref_"]),
];

/// The same on Amazon, which has a domain per country.
const AMAZON_TRACKERS: &[&str] = &[
    "tag", "ref", "ref_", "pf_rd_p", "pf_rd_r", "pd_rd_r", "pd_rd_w", "pd_rd_wg", "psc",
    "linkcode", "th",
];

/// Whether `host` is `domain` or under it.
fn on(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain)
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

/// Whether `host` is the site `name` under one country's ending, such as
/// `google.de`, `amazon.co.uk` or `google.com.br`. `google.scam.com` and
/// `amazon.com.scam.net` are not.
fn country_site(host: &str, name: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    let letters = |label: &str| label.bytes().all(|byte| byte.is_ascii_alphabetic());
    match labels.as_slice() {
        [.., site, "co" | "com", country] if *site == name => {
            country.len() == 2 && letters(country)
        }
        [.., site, ending] if *site == name => (2..=3).contains(&ending.len()) && letters(ending),
        _ => false,
    }
}

/// Where a path on Instagram or TikTok starts when its page is its query: a
/// search, a redirect, a sign-in.
const QUERY_PAGES: &[&str] = &[
    "",
    "search",
    "explore",
    "accounts",
    "link",
    "login",
    "oauth",
    "auth",
    "v2",
    "api",
    "challenge",
];

/// Whether the page is all in the path, so that every parameter is share
/// tracking: posts and people on Instagram and TikTok, and posts on X and
/// Threads. Searches, and Instagram's `l.instagram.com/?u=` redirects, are
/// their query and keep it.
fn query_free(host: &str, path: &str) -> bool {
    let mut parts = path.split('/').filter(|part| !part.is_empty());
    let first = parts.next().unwrap_or_default();
    let second = parts.next().unwrap_or_default();
    let third = parts.next().unwrap_or_default();
    // The sites themselves and their short links only: `help.`, `business.`,
    // `ads.` and `developers.` are other sites, whose pages are their query.
    let itself = |domain: &str| {
        host.strip_suffix(domain)
            .is_some_and(|rest| matches!(rest, "" | "www." | "m." | "vm." | "vt."))
    };
    if itself("instagram.com") || itself("tiktok.com") {
        return !QUERY_PAGES.contains(&first.to_ascii_lowercase().as_str());
    }
    if on(host, "twitter.com") || on(host, "x.com") {
        return second == "status" && third.starts_with(|c: char| c.is_ascii_digit());
    }
    if on(host, "threads.com") || on(host, "threads.net") {
        return (first.starts_with('@') && second == "post" && !third.is_empty())
            || (first == "share" && !second.is_empty());
    }
    false
}

/// Whether the parameter `key` of a page on `host` only tracks.
fn tracks(host: &str, key: &str, value: &str) -> bool {
    let key = key.to_ascii_lowercase();
    let key = key.as_str();
    key.starts_with("utm_")
        || TRACKERS.contains(&key)
        || asks_for_amp(key, value)
        || SITE_TRACKERS
            .iter()
            .any(|(sites, names)| names.contains(&key) && sites.iter().any(|site| on(host, site)))
        || (AMAZON_TRACKERS.contains(&key) && country_site(host, "amazon"))
}

/// The page behind an AMP wrapper: Google's `/amp/s/…` and the ampproject
/// cache.
fn unwrap_amp(url: &Url) -> Option<Url> {
    let host = url.host_str()?;
    let path = url.path();
    let rest = if country_site(host, "google") {
        path.strip_prefix("/amp/s/")?
    } else if host.ends_with(".cdn.ampproject.org") {
        // One letter says what is cached: `/c/s/` a page, `/i/s/` a picture.
        let rest = path.strip_prefix('/')?;
        let kind = rest.chars().next()?;
        rest.strip_prefix(kind)
            .filter(|_| kind.is_ascii_lowercase())?
            .strip_prefix("/s/")?
    } else {
        return None;
    };
    if rest.is_empty() {
        return None;
    }
    let mut page = Url::parse(&format!("https://{rest}")).ok()?;
    page.set_query(url.query());
    page.set_fragment(url.fragment());
    Some(page)
}

/// The path of the page that `path` is an AMP copy of, as in
/// `/some-article-12/amp`. Only after a part that looks like an article's
/// name, with a dash, a digit or a dot in it: `wikipedia.org/wiki/Amp`,
/// `reddit.com/r/amp` and a repository named `amp` are pages of their own.
fn amp_copy(host: &str, path: &str) -> Option<String> {
    if ["github.com", "gitlab.com", "codeberg.org", "npmjs.com"]
        .iter()
        .any(|site| on(host, site))
    {
        return None;
    }
    let whole = path.strip_suffix('/').unwrap_or(path);
    let (page, last) = whole.rsplit_once('/')?;
    let article = page.rsplit('/').next().unwrap_or_default();
    (last.eq_ignore_ascii_case("amp")
        && article.contains(|c: char| c == '-' || c == '.' || c.is_ascii_digit()))
    .then(|| format!("{page}/"))
}

/// One web address without trackers and AMP, or nothing when it has none.
pub fn clean_url(href: &str) -> Option<String> {
    let mut url = Url::parse(href).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    // Whether the address itself changes, not only its parameters.
    let mut moved = false;
    if let Some(page) = unwrap_amp(&url) {
        url = page;
        moved = true;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    let all = query_free(&host, url.path());
    let keeps = |pair: &&str| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        // Which picture of an Instagram post the link is about.
        key == "img_index" || (!all && !tracks(&host, key, value))
    };
    let mut trimmed = false;
    if let Some(query) = url.query().map(str::to_owned) {
        let kept: Vec<&str> = query.split('&').filter(keeps).collect();
        if kept.len() < query.split('&').count() {
            let kept = kept.join("&");
            url.set_query(Some(kept.as_str()).filter(|kept| !kept.is_empty()));
            trimmed = true;
        }
    }
    if let Some(page) = amp_copy(&host, url.path()) {
        url.set_path(&page);
        moved = true;
    }
    if !moved {
        // Only parameters went, so the rest stays as it was typed: written out
        // again, a name with an accent would come back as `%C3%B1` or `xn--`.
        return trimmed.then(|| without_parameters(href, keeps));
    }
    let mut out = url.to_string();
    // No slash added where the typed link had none.
    let typed = href.split_once("://").map_or(href, |(_, rest)| rest);
    if url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
        && !typed
            .split(['?', '#'])
            .next()
            .unwrap_or_default()
            .contains('/')
    {
        out.truncate(out.trim_end_matches('/').len());
    }
    Some(out)
}

/// `href` as it was typed, without the parameters that `keeps` refuses.
fn without_parameters(href: &str, keeps: impl Fn(&&str) -> bool) -> String {
    let (address, fragment) = match href.split_once('#') {
        Some((address, fragment)) => (address, Some(fragment)),
        None => (href, None),
    };
    let Some((page, query)) = address.split_once('?') else {
        return href.to_owned();
    };
    let kept: Vec<&str> = query.split('&').filter(keeps).collect();
    let mut out = page.to_owned();
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(fragment) = fragment {
        out.push('#');
        out.push_str(fragment);
    }
    out
}

/// Whether `token` was typed with its scheme: `://` in a parameter, as in
/// `example.com/go?to=https://…`, is not one.
fn typed_scheme(token: &str) -> bool {
    token
        .split_once("://")
        .is_some_and(|(scheme, _)| !scheme.contains(['.', '/', '?', '#']))
}

/// The characters that format a message's text.
const MARKS: [char; 4] = ['*', '_', '~', '`'];

/// Where the address at the start of `run` ends. A run has no spaces, but more
/// can follow the address in it: a mark that closes the formatting opened in
/// `before`, as in `*https://…*_https://…_`, or another address after a comma.
/// A tracker's value must not take them along.
fn address_end(before: &str, run: &str) -> usize {
    let line = before.rsplit('\n').next().unwrap_or_default();
    let opened = MARKS.map(|mark| line.contains(mark));
    let closes = |mark: char, rest: &str| {
        let was_opened = MARKS
            .iter()
            .zip(opened)
            .any(|(known, opened)| *known == mark && opened);
        was_opened
            && rest.chars().next().is_none_or(|next| {
                MARKS.contains(&next) || matches!(next, ',' | ';' | ':' | '!' | ')' | ']' | '|')
            })
    };
    for (at, c) in run.char_indices() {
        let rest = &run[at + c.len_utf8()..];
        let ends = match c {
            ',' | ';' => scheme_length(rest).is_some(),
            '|' => rest.starts_with('|'),
            _ => closes(c, rest),
        };
        if ends {
            return at;
        }
    }
    run.len()
}

/// The length of the `https://` or `http://` that `text` starts with.
fn scheme_length(text: &str) -> Option<usize> {
    ["https://", "http://"]
        .into_iter()
        .find(|scheme| {
            text.get(..scheme.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
        })
        .map(str::len)
}

/// `text` with the trackers and AMP wrappers of its links gone, or nothing
/// when none has any. Everything around the links stays as typed.
pub fn clean_text(text: &str) -> Option<String> {
    // Every address that changes has a query or an AMP path.
    if !text.contains('?') && !text.to_ascii_lowercase().contains("amp") {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for range in crate::markup::link_ranges(text) {
        let mut start = range.start;
        while start < range.end {
            let end = start + address_end(&text[..start], &text[start..range.end]);
            let token = &text[start..end];
            let clean = if typed_scheme(token) {
                clean_url(token)
            } else {
                // A link typed without https:// stays without it.
                clean_url(&format!("https://{token}"))
                    .map(|url| url.strip_prefix("https://").unwrap_or(&url).to_owned())
            };
            if let Some(clean) = clean {
                out.push_str(&text[copied..start]);
                out.push_str(&clean);
                copied = end;
            }
            // Another address in the same run.
            let rest = &text[end..range.end];
            let Some(next) = rest
                .char_indices()
                .map(|(at, _)| at)
                .find(|at| scheme_length(&rest[*at..]).is_some())
            else {
                break;
            };
            start = end + next;
        }
    }
    (copied > 0).then(|| {
        out.push_str(&text[copied..]);
        out
    })
}

/// A drawn link longer than this is cut in the middle.
const LONGEST: usize = 48;
/// How much of a query or a long last part is kept at the end.
const TAIL: usize = 16;
/// The longest part of a path that is kept whole.
const PART: usize = 24;

/// How a web address is drawn: without `https://`, `www.` and a lone `/` at
/// its end, as browsers show it, and cut in the middle when it is long. The
/// host is never cut: it says where the link goes.
pub fn shown(link: &str) -> String {
    cut(short(link))
}

fn short(link: &str) -> &str {
    let without = |text: &'_ str, head: &str| {
        text.get(..head.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(head))
    };
    let mut text = link;
    for scheme in ["https://", "http://"] {
        if without(text, scheme) {
            text = &text[scheme.len()..];
            break;
        }
    }
    let host_end = |text: &str| text.find(['/', '?', '#']).unwrap_or(text.len());
    // `www.` stays when nothing with a dot would be left after it.
    if without(text, "www.") && text[4..host_end(text).max(4)].contains('.') {
        text = &text[4..];
    }
    if host_end(text) + 1 == text.len() && text.ends_with('/') {
        text = &text[..text.len() - 1];
    }
    if text.is_empty() { link } else { text }
}

/// `example.com/very/long/path/to/article-name` as
/// `example.com/very/…/article-name`.
fn cut(text: &str) -> String {
    let all: Vec<char> = text.chars().collect();
    let length = all.len();
    if length <= LONGEST {
        return text.to_owned();
    }
    let ends_part = |c: &char| matches!(c, '/' | '?' | '#');
    let next = |from: usize| {
        all[from..]
            .iter()
            .position(ends_part)
            .map_or(length, |at| from + at)
    };
    let host_end = next(0);
    // The start: the host, and the first part of the path when it is short.
    let mut head = host_end;
    if all.get(host_end) == Some(&'/') {
        let part_end = next(host_end + 1);
        if part_end > host_end + 1 && part_end - host_end - 1 <= PART {
            head = part_end;
        }
    }
    // The end: the last part of the path, or the end of a query.
    let query = all[host_end..].iter().any(|c| matches!(c, '?' | '#'));
    let last_part = all[..length - 1]
        .iter()
        .rposition(|c| *c == '/')
        .filter(|at| !query && *at >= host_end && length - at <= PART + 1);
    let tail = last_part.unwrap_or(length - TAIL);
    // What follows the start stays, so that it reads `host/first/…/last`.
    if all.get(head).is_some_and(ends_part) {
        head += 1;
    }
    if tail <= head + 1 {
        return text.to_owned();
    }
    all[..head]
        .iter()
        .chain(std::iter::once(&'…'))
        .chain(&all[tail..])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cleaned(text: &str) -> String {
        clean_text(text).unwrap_or_else(|| text.to_owned())
    }

    #[test]
    fn trackers_go_and_the_rest_of_the_message_stays() {
        for (typed, sent) in [
            (
                "look: https://example.com/a?utm_source=x&id=7&fbclid=abc, nice",
                "look: https://example.com/a?id=7, nice",
            ),
            (
                "https://example.com/a?utm_source=x",
                "https://example.com/a",
            ),
            ("https://example.com?gclid=1", "https://example.com"),
            ("example.com/a?UTM_Medium=x", "example.com/a"),
            (
                "https://www.youtube.com/watch?v=abc&si=def&t=10",
                "https://www.youtube.com/watch?v=abc&t=10",
            ),
            ("https://youtu.be/abc?si=def", "https://youtu.be/abc"),
            (
                "https://www.instagram.com/reel/abc/?cnvx=1&x=2",
                "https://www.instagram.com/reel/abc/",
            ),
            (
                "https://x.com/jack/status/20?s=20&a=1#top",
                "https://x.com/jack/status/20#top",
            ),
            (
                "https://www.threads.com/share/_hJMasPrM?xmt=abc",
                "https://www.threads.com/share/_hJMasPrM",
            ),
            (
                "https://www.imdb.com/title/tt38973703/?ref_=ext_shr_lnk",
                "https://www.imdb.com/title/tt38973703/",
            ),
            (
                "https://www.amazon.co.uk/dp/B0?tag=me-21&th=1",
                "https://www.amazon.co.uk/dp/B0",
            ),
            (
                "a https://a.example/?gclid=1 b https://b.example/?q=ok c",
                "a https://a.example/ b https://b.example/?q=ok c",
            ),
            // What stays is not written in another way.
            (
                "https://example.com/?q=a%20b+c&utm_id=1",
                "https://example.com/?q=a%20b+c",
            ),
        ] {
            assert_eq!(cleaned(typed), sent);
        }
    }

    /// Where only parameters go, the address is not written out again: its
    /// letters, accents and host stay as they were typed.
    #[test]
    fn what_stays_of_a_link_is_as_it_was_typed() {
        for (typed, sent) in [
            (
                "https://münchen.example/Straße?utm_source=x&q=ñ#é",
                "https://münchen.example/Straße?q=ñ#é",
            ),
            ("HTTPS://Example.COM/A?gclid=1", "HTTPS://Example.COM/A"),
            (
                "https://example.com:443/a/../b?fbclid=1&x='y'",
                "https://example.com:443/a/../b?x='y'",
            ),
            (
                "https://vm.tiktok.com/ZMabc/?k=1",
                "https://vm.tiktok.com/ZMabc/",
            ),
            (
                "https://www.instagram.com/p/abc/?img_index=3&igsh=x",
                "https://www.instagram.com/p/abc/?img_index=3",
            ),
        ] {
            assert_eq!(clean_url(typed).as_deref(), Some(sent));
        }
        assert!(typed_scheme("https://example.com"));
        assert!(!typed_scheme("example.com/go?to=https://example.org"));
        assert!(!typed_scheme("example.com"));
    }

    /// What stands right after a link, without a space, is never taken for
    /// the value of its tracker.
    #[test]
    fn what_follows_a_link_stays() {
        for (typed, sent) in [
            (
                "*https://a.example/?utm_source=x*_https://b.example/?q=1_",
                "*https://a.example/*_https://b.example/?q=1_",
            ),
            (
                "*https://a.example/p?fbclid=1*_https://b.example/p?gclid=2_",
                "*https://a.example/p*_https://b.example/p_",
            ),
            (
                "*see https://a.example/p?utm_source=x*",
                "*see https://a.example/p*",
            ),
            (
                "https://a.example/p?utm_source=x,https://b.example/p",
                "https://a.example/p,https://b.example/p",
            ),
            (
                "||https://a.example/p?utm_source=x||",
                "||https://a.example/p||",
            ),
            // A mark inside a value is no end.
            (
                "_see https://a.example/p?utm_campaign=big_sale&id=1_",
                "_see https://a.example/p?id=1_",
            ),
        ] {
            assert_eq!(clean_text(typed).as_deref(), Some(sent));
        }
    }

    #[test]
    fn amp_links_become_the_page_itself() {
        for (typed, sent) in [
            (
                "https://www.google.com/amp/s/example.com/news/story?id=1",
                "https://example.com/news/story?id=1",
            ),
            (
                "https://www.google.com.br/amp/s/example.com/story",
                "https://example.com/story",
            ),
            (
                "https://example-com.cdn.ampproject.org/c/s/example.com/story?usqp=mq331",
                "https://example.com/story",
            ),
            (
                "https://example.com/2026/some-story/amp",
                "https://example.com/2026/some-story/",
            ),
            (
                "https://example.com/some-story/amp/?amp=1",
                "https://example.com/some-story/",
            ),
        ] {
            assert_eq!(cleaned(typed), sent);
        }
    }

    #[test]
    fn links_that_need_what_they_have_are_left_alone() {
        for text in [
            "no link, but a question? and an amp",
            "https://example.com/search?q=utm_source&page=2",
            "https://x.com/search?q=rust",
            "https://www.tiktok.com/search?q=cats",
            "https://l.instagram.com/?u=https%3A%2F%2Fexample.com",
            "https://help.instagram.com/contact/123?locale=es",
            "https://ads.tiktok.com/i18n/signup?region=es",
            "https://www.instagram.com/oauth/authorize?client_id=1&response_type=code",
            "https://example.com/?si=1&s=2&t=3&tag=4",
            "https://example.com/shop?amp=fender",
            "https://example.com/report?outputType=pdf",
            "https://example.com/a%20b?flag&q=a%20b",
            // Pages that are named so.
            "https://en.wikipedia.org/wiki/Amp",
            "https://www.reddit.com/r/amp/",
            "https://github.com/some-org/amp",
            "https://example.com/amp/",
            // Not the site they look like.
            "https://google.scam.com/amp/s/example.com/story",
            "https://www.amazon.com.scam.net/dp/1?tag=x",
            "https://notyoutube.com/watch?v=1&si=2",
            "https://user@example.com/?utm_source=x",
            "ana@example.com?utm_source=x",
            "https://chat.whatsapp.com/AbCdEf1234567890XyZ",
        ] {
            assert_eq!(clean_text(text), None, "{text}");
        }
    }

    #[test]
    fn links_are_drawn_short() {
        for (link, drawn) in [
            ("https://www.example.com/", "example.com"),
            ("http://example.com/a/", "example.com/a/"),
            ("HTTPS://WWW.Example.com", "Example.com"),
            ("https://www.com", "www.com"),
            ("example.com", "example.com"),
            (
                "https://www.example.com/news/2026/12/06/world/europe/some-article-name",
                "example.com/news/…/some-article-name",
            ),
            (
                "example.com/search?q=some+long+query&page=2&sort=newest&lang=en",
                "example.com/search?…t=newest&lang=en",
            ),
            (
                "example.com?token=abcdefghijklmnopqrstuvwxyz0123456789ABCDEF",
                "example.com?…0123456789ABCDEF",
            ),
            (
                "example.com/this-is-one-very-long-segment-without-any-slash-in-it",
                "example.com/…-any-slash-in-it",
            ),
            (
                "example.com/a-first-segment-that-is-quite-long-indeed/and/more/end",
                "example.com/…/end",
            ),
            (
                "example.com/one/two/three/four/five/six/seven/last-part/",
                "example.com/one/…/last-part/",
            ),
        ] {
            assert_eq!(shown(link), drawn);
        }
    }

    #[test]
    fn the_host_is_never_cut() {
        let host = format!("{}.example.com", "a-long-name".repeat(5));
        assert_eq!(shown(&host), host);
        for rest in [
            format!("/{}", "x".repeat(80)),
            format!("?q={}", "x".repeat(80)),
            format!("#{}", "x".repeat(80)),
            "/one/two/three/four".to_owned(),
        ] {
            let link = format!("https://{host}{rest}");
            let drawn = shown(&link);
            assert!(drawn.starts_with(&host), "{drawn}");
            assert!(drawn.chars().count() < link.chars().count(), "{drawn}");
        }
    }
}
