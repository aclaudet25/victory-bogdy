// SPDX-License-Identifier: GPL-3.0-or-later
//! The links that open GTAHub's new-issue page with the technical summary already written
//! (`[crash]`, `[bug]`; `[perf]` is built in `lib.rs`). Nothing is sent: the page opens in the
//! player's browser, he reads it and submits it with his own free GTAHub account, or not. The
//! launcher holds no key of any kind for this.
//!
//! The summary of the last close is read from the engine's `crashes.log` (a block per crash led
//! by `unix time N, process P`; a device removal carries `removal summary: reason 0x... NAME`,
//! the unhandled-exception report a `host GPU; card ...; flights ...` line and a `minimal dump:`
//! line). An engine without those lines gives less text, never an error.

/// The longest link the page is given (browsers and proxies cut long ones).
pub const MAX_URL: usize = 8000;
/// What a cut summary says, in both languages.
pub const TRIM_NOTE: &str = "(recortado: adjunta el ZIP / trimmed: attach the ZIP)";
/// The most the player's own words may take.
const NOTE_CHARS: usize = 600;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Perf,
    Crash,
    Bug,
}

impl Kind {
    pub fn parse(text: &str) -> Option<Kind> {
        match text {
            "perf" => Some(Kind::Perf),
            "crash" => Some(Kind::Crash),
            "bug" => Some(Kind::Bug),
            _ => None,
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Kind::Perf => "[perf]",
            Kind::Crash => "[crash]",
            Kind::Bug => "[bug]",
        }
    }
}

/// A piece of the issue's text. Rank 0 is always kept; the highest rank is dropped first.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub rank: u8,
    pub text: String,
}

/// The newest crash of the engine's `crashes.log`, as far as it can be read.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Crash {
    /// Seconds since 1970 (0: not given).
    pub when: u64,
    /// A short reason for the title.
    pub reason: String,
    /// The first lines of the report.
    pub lines: Vec<String>,
    /// `reason 0x887A0006 DEVICE_HUNG; card ...` of a device removal.
    pub removal: Option<String>,
    /// The `host GPU; card ...; driver ...; settings ...` line.
    pub host: Option<String>,
    /// The pipelines of the submissions in flight.
    pub flights: Option<String>,
    /// The `minimal dump:` line.
    pub dump: Option<String>,
}

/// The chars of `text` up to `max`, with `…` when cut; on one line.
pub fn cap(text: &str, max: usize) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= max {
        return one;
    }
    let mut cut: String = one.chars().take(max.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

/// The last crash in `log`'s text. `None`: nothing in it.
pub fn last_crash(log: &str) -> Option<Crash> {
    let mut block: Vec<&str> = Vec::new();
    let mut header: Option<&str> = None;
    for line in log.lines() {
        if line.starts_with("unix time ") {
            block.clear();
            header = Some(line);
        } else {
            block.push(line);
        }
    }
    let body: Vec<&str> = block.iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    if body.is_empty() {
        return None;
    }
    let when = header
        .and_then(|h| h.strip_prefix("unix time "))
        .and_then(|h| h.split(',').next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or(0);
    let mut crash = Crash { when, ..Crash::default() };
    for line in &body {
        if crash.removal.is_none() {
            if let Some((_, rest)) = line.split_once("removal summary:") {
                crash.removal = Some(cap(rest, 400));
            }
        }
        if crash.dump.is_none() {
            if let Some((_, rest)) = line.split_once("minimal dump:") {
                crash.dump = Some(cap(rest, 200));
            }
        }
        if crash.host.is_none() && line.starts_with("host GPU") {
            match line.find("flights in the line").or_else(|| line.find("flights: ")) {
                Some(at) => {
                    let start = line[..at].rfind("; ").map_or(at, |i| i + 2);
                    crash.host = Some(cap(line[..start].trim_end_matches([';', ' ']), 500));
                    crash.flights = Some(cap(&line[start..], 600));
                }
                None => crash.host = Some(cap(line, 500)),
            }
        }
    }
    crash.lines = body.iter().take(3).map(|l| cap(l, 200)).collect();
    crash.reason = short_reason(&crash, &body);
    Some(crash)
}

/// A word that names the failure, for the title.
fn short_reason(crash: &Crash, body: &[&str]) -> String {
    if let Some(removal) = &crash.removal {
        // `reason 0x887A0006 DEVICE_HUNG; ...`
        let name = removal.split(';').next().unwrap_or("").split_whitespace().nth(2).unwrap_or("");
        return if name.is_empty() { "device removed".into() } else { format!("device removed {name}") };
    }
    for line in body {
        if let Some(at) = line.find("EXCEPTION_") {
            let word: String = line[at..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            return word;
        }
    }
    let first = body.first().copied().unwrap_or("");
    let lower = first.to_ascii_lowercase();
    if lower.contains("access violation") {
        "access violation".into()
    } else if lower.contains("panic") {
        "panic".into()
    } else if lower.contains("device removed") {
        "device removed".into()
    } else {
        cap(first.trim_start_matches("bogdy:").trim(), 50)
    }
}

/// The facts of the PC and the choices, as plain text (not yet cleaned of personal data).
#[derive(Default, Clone, Debug)]
pub struct Facts {
    pub launcher: String,
    pub engine: String,
    pub build: String,
    pub gpu: String,
    pub driver: String,
    pub vram_mb: u64,
    /// "low", "mid", "high", "unknown" or "na".
    pub vram_tier: String,
    pub profile: String,
    pub picture: String,
    pub upscaler: String,
    pub framegen: String,
    pub quality: String,
}

fn dash(text: &str) -> &str {
    if text.trim().is_empty() {
        "-"
    } else {
        text
    }
}

/// A report name the launcher made (`BY BOGDY Report <time>-<n>.zip`): the only kind the page
/// may hand back as a file to show or open.
pub fn valid_report_name(name: &str) -> bool {
    name.starts_with("BY BOGDY Report ")
        && name.ends_with(".zip")
        && name.len() <= 80
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '.' | '_'))
}

/// The sections of a `[crash]` or `[bug]` issue. `clean` takes personal data out of each text.
pub fn sections(kind: Kind, facts: &Facts, crash: Option<&Crash>, note: &str, zip: Option<&str>, clean: &dyn Fn(&str) -> String) -> Vec<Section> {
    let mut out = Vec::new();
    let mut add = |rank: u8, text: String| out.push(Section { rank, text });
    let note = cap(&clean(note), NOTE_CHARS);
    let placeholder = if kind == Kind::Crash {
        "(describe qué hacías cuando se cerró / describe what you were doing when it closed)"
    } else {
        "(describe el problema y los pasos para repetirlo / describe the problem and the steps to repeat it)"
    };
    add(0, format!("## Qué pasó / What happened\n{}", if note.is_empty() { placeholder } else { note.as_str() }));
    add(0, format!("## Versión / Version\n- Launcher {} · motor / engine {} (build {})", dash(&facts.launcher), dash(&facts.engine), dash(&facts.build)));
    match crash {
        Some(c) => {
            let mut t = format!("## Último cierre / Last close\n- {}", clean(&cap(&c.reason, 80)));
            if let Some(r) = &c.removal {
                t += &format!("\n- Device removed: {}", clean(r));
            }
            add(0, t);
            if let Some(d) = &c.dump {
                add(5, format!("- Dump: {}", clean(d)));
            }
            if c.lines.len() > 1 {
                add(4, format!("## Informe del cierre / Close report\n{}", c.lines.iter().map(|l| format!("- {}", clean(l))).collect::<Vec<_>>().join("\n")));
            }
            if let Some(h) = &c.host {
                add(5, format!("## Motor al cerrar / Engine at close\n- {}", clean(h)));
            }
            if let Some(f) = &c.flights {
                add(6, format!("- {}", clean(f)));
            }
        }
        None => add(1, "## Último cierre / Last close\n- (sin crashes.log: este motor no dejó informe / no crashes.log: this engine left no report)".to_string()),
    }
    if let Some(name) = zip {
        add(
            1,
            format!("## Informe adjunto / Attached report\n- {name}\n- Arrastra el ZIP a esta incidencia / drag the ZIP onto this issue (cuenta gratuita de GTAHub / free GTAHub account)"),
        );
    }
    add(
        2,
        format!(
            "## Equipo / PC\n- GPU: {} · driver {} · {} MB VRAM · tramo / tier {}",
            clean(dash(&facts.gpu)),
            clean(dash(&facts.driver)),
            facts.vram_mb,
            dash(&facts.vram_tier)
        ),
    );
    add(
        3,
        format!(
            "## Modo / Mode\n- Perfil / profile {} · imagen / picture {} · escalador / upscaler {} · generación de fotogramas / frame generation {} · calidad / quality {}",
            clean(dash(&facts.profile)),
            clean(dash(&facts.picture)),
            clean(dash(&facts.upscaler)),
            clean(dash(&facts.framegen)),
            clean(dash(&facts.quality))
        ),
    );
    out
}

/// The new-issue address of `base` with the title `[kind] reason` and the sections as the
/// body; if it is longer than [`MAX_URL`], the least important sections go first, then the
/// text is cut, and [`TRIM_NOTE`] says so.
pub fn url(base: &str, kind: Kind, reason: &str, sections: &[Section]) -> Result<String, String> {
    let reason = cap(reason, 60);
    let title = if reason.is_empty() { kind.tag().to_string() } else { format!("{} {reason}", kind.tag()) };
    let encoded = |body: &str| -> Result<String, String> {
        reqwest::Url::parse_with_params(&format!("{base}/issues/new"), &[("title", title.as_str()), ("body", body)])
            .map(String::from)
            .map_err(|e| e.to_string())
    };
    let join = |kept: &[&Section]| kept.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("\n\n");
    let mut kept: Vec<&Section> = sections.iter().collect();
    let mut trimmed = false;
    loop {
        let mut body = join(&kept);
        if trimmed {
            body += &format!("\n\n{TRIM_NOTE}");
        }
        let link = encoded(&body)?;
        if link.len() <= MAX_URL {
            return Ok(link);
        }
        trimmed = true;
        let drop = kept.iter().enumerate().filter(|(_, s)| s.rank > 0).max_by_key(|(i, s)| (s.rank, *i)).map(|(i, _)| i);
        match drop {
            Some(i) => {
                kept.remove(i);
            }
            None => break,
        }
    }
    // Only what must stay is left: cut its text.
    let whole = join(&kept);
    let mut chars = whole.chars().count();
    while chars > 0 {
        chars = chars * 9 / 10;
        let cut: String = whole.chars().take(chars).collect();
        let link = encoded(&format!("{cut}…\n\n{TRIM_NOTE}"))?;
        if link.len() <= MAX_URL {
            return Ok(link);
        }
    }
    Err("the report is too long for a link".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "https://git.gtahub.st/ByBogdy/victory-bogdy";

    /// "~" is removed at run time: the source holds no text that looks like a real path.
    fn personal(text: &str) -> String {
        text.replace('~', "")
    }

    fn facts() -> Facts {
        Facts {
            launcher: "1.8.0".into(),
            engine: "v2.5.0".into(),
            build: "znver2".into(),
            gpu: "AMD Radeon RX 9060 XT".into(),
            driver: "32.0.21001.1".into(),
            vram_mb: 16384,
            vram_tier: "high".into(),
            profile: "Nitidez".into(),
            picture: "series-s-fsr".into(),
            upscaler: "FSR quality".into(),
            framegen: "2".into(),
            quality: "performance".into(),
        }
    }

    const LOG_REMOVED: &str = "unix time 1765000000, process 4242\n\
bogdy: host GPU device removed after a submission of 3 lists; device removed: DXGI_ERROR_DEVICE_HUNG\n\
  removal summary: reason 0x887A0006 DEVICE_HUNG; card AMD Radeon RX 9060 XT (vendor 0x1002 device 0x7590), 16304 MB own memory; driver 32.0.21001.1; card memory 9000 of 15000 MB budget (60%), 10 MB in shared memory; settings: BOGDY_X=1\n\
  host GPU; card AMD Radeon RX 9060 XT; settings: defaults; 2 flights in the line, pipelines (newest first): P1, P2\n\
  minimal dump: crash.dmp (120 KiB; stacks cut)\n";

    fn query_of(link: &str) -> Vec<(String, String)> {
        reqwest::Url::parse(link).unwrap().query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect()
    }

    #[test]
    fn should_read_the_last_close_of_the_engines_log() {
        let log = format!("unix time 1, process 1\nold crash\n{LOG_REMOVED}");
        let c = last_crash(&log).unwrap();
        assert_eq!(c.when, 1765000000);
        assert_eq!(c.reason, "device removed DEVICE_HUNG");
        assert!(c.removal.as_deref().unwrap().starts_with("reason 0x887A0006"));
        assert!(c.host.as_deref().unwrap().starts_with("host GPU; card AMD"), "{:?}", c.host);
        assert!(!c.host.as_deref().unwrap().contains("flights"));
        assert!(c.flights.as_deref().unwrap().starts_with("2 flights in the line"), "{:?}", c.flights);
        assert!(c.dump.as_deref().unwrap().starts_with("crash.dmp"));
        assert!(!c.lines.iter().any(|l| l.contains("old crash")));
    }

    #[test]
    fn should_give_a_reason_for_exceptions_panics_and_unknown_text() {
        let e = last_crash("unix time 5, process 1\nbogdy: unhandled exception EXCEPTION_ACCESS_VIOLATION at 0x10\n  #0 mod+0x1\n").unwrap();
        assert_eq!(e.reason, "EXCEPTION_ACCESS_VIOLATION");
        let p = last_crash("unix time 5, process 1\nbogdy: panic on thread \"x\": boom\n").unwrap();
        assert_eq!(p.reason, "panic");
        // An older engine: no header, no known lines. Not an error.
        let o = last_crash("something odd\n").unwrap();
        assert_eq!(o.reason, "something odd");
        assert!(last_crash("").is_none() && last_crash("unix time 5, process 1\n\n").is_none());
    }

    #[test]
    fn the_crash_issue_has_its_title_and_the_summary_without_personal_paths() {
        let log = format!("unix time 7, process 1\nbogdy: unhandled exception EXCEPTION_ACCESS_VIOLATION in C~:\\Users\\pepe\\game\\a.dll by PEPE-PC\n{}", &LOG_REMOVED["unix time 1765000000, process 4242\n".len()..]);
        let log = personal(&log);
        let c = last_crash(&log).unwrap();
        let secrets = vec!["PEPE-PC".to_string()];
        let clean = |s: &str| crate::perf::sanitize(s, &secrets);
        let parts = sections(Kind::Crash, &facts(), Some(&c), "me cerró en C~:\\Users\\pepe\\x".replace('~', "").as_str(), Some("BY BOGDY Report 7-0.zip"), &clean);
        let link = url(BASE, Kind::Crash, &clean(&c.reason), &parts).unwrap();
        assert!(link.starts_with(&format!("{BASE}/issues/new?title=%5Bcrash%5D+")), "{link}");
        let q = query_of(&link);
        let (title, body) = (&q[0].1, &q[1].1);
        assert!(title.starts_with("[crash] "), "{title}");
        for need in ["1.8.0", "v2.5.0", "RX 9060 XT", "32.0.21001.1", "16384", "high", "Nitidez", "series-s-fsr", "FSR quality", "BY BOGDY Report 7-0.zip", "DEVICE_HUNG", "Qué pasó"] {
            assert!(body.contains(need), "{need}: {body}");
        }
        for leak in ["pepe", "PEPE-PC"] {
            assert!(!body.contains(leak) && !title.contains(leak), "{leak}: {body}");
        }
    }

    #[test]
    fn a_long_summary_is_cut_by_importance_and_says_so() {
        let mut c = last_crash(LOG_REMOVED).unwrap();
        c.flights = Some(format!("flights {}", "AAAA BBBB ".repeat(1000)));
        c.host = Some("host ".repeat(300));
        let parts = sections(Kind::Crash, &facts(), Some(&c), "algo", Some("BY BOGDY Report 7-0.zip"), &|s: &str| s.to_string());
        let link = url(BASE, Kind::Crash, &c.reason, &parts).unwrap();
        assert!(link.len() <= MAX_URL, "{}", link.len());
        let body = query_of(&link)[1].1.clone();
        assert!(body.contains(TRIM_NOTE), "{body}");
        // The essentials stay; the pipelines (rank 6) went first.
        assert!(body.contains("DEVICE_HUNG") && body.contains("v2.5.0") && !body.contains("AAAA"), "{body}");
        // A whole body of essentials too long: cut, still a link.
        let huge = vec![Section { rank: 0, text: "palabra ".repeat(5000) }];
        let cut = url(BASE, Kind::Bug, "x", &huge).unwrap();
        assert!(cut.len() <= MAX_URL && query_of(&cut)[1].1.contains(TRIM_NOTE));
    }

    #[test]
    fn a_short_summary_is_not_cut_and_bug_has_its_own_tag() {
        let parts = sections(Kind::Bug, &facts(), None, "", None, &|s: &str| s.to_string());
        let link = url(BASE, Kind::Bug, "no arranca", &parts).unwrap();
        let q = query_of(&link);
        assert_eq!(q[0].1, "[bug] no arranca");
        assert!(!q[1].1.contains(TRIM_NOTE) && q[1].1.contains("sin crashes.log"));
        assert_eq!(Kind::parse("crash"), Some(Kind::Crash));
        assert_eq!(Kind::parse("x"), None);
        let none = url(BASE, Kind::Crash, "", &parts).unwrap();
        assert_eq!(query_of(&none)[0].1, "[crash]");
    }

    #[test]
    fn only_the_launchers_own_report_names_are_accepted() {
        assert!(valid_report_name("BY BOGDY Report 1765000000-0.zip"));
        for bad in ["..\\x.zip", "BY BOGDY Report ..\\a.zip", "other.zip", "BY BOGDY Report 1.txt", "BY BOGDY Report /a.zip"] {
            assert!(!valid_report_name(bad), "{bad}");
        }
    }

    /// No key of any kind is in the launcher: not in the sources, not in the page.
    #[test]
    fn no_launcher_text_holds_a_token() {
        let files: [(&str, &str); 8] = [
            ("lib.rs", include_str!("lib.rs")),
            ("issue.rs", include_str!("issue.rs")),
            ("report.rs", include_str!("report.rs")),
            ("menuremote.rs", include_str!("menuremote.rs")),
            ("selfupdate.rs", include_str!("selfupdate.rs")),
            ("catalog.rs", include_str!("catalog.rs")),
            ("app.js", include_str!("../../ui/app.js")),
            ("index.html", include_str!("../../ui/index.html")),
        ];
        let long_head = ["git", "hub_pat_"].concat();
        let heads: [&str; 10] = ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "glpat-", "xoxb-", "xoxp-", "sk-", long_head.as_str()];
        let auth_call = ["bearer", "_auth("].concat();
        let auth_header = ["author", "ization"].concat();
        for (name, text) in files {
            let lower = text.to_ascii_lowercase();
            assert!(!lower.contains(&auth_call), "{name}: sends credentials");
            assert!(!lower.contains(&auth_header), "{name}: sets a credentials header");
            for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')) {
                for head in heads.iter() {
                    assert!(!(word.starts_with(head) && word.len() >= head.len() + 16), "{name}: {word}");
                }
            }
        }
    }
}
