use pitterpat_core::animals::Species;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

const TEXT: [&str; 13] =
    ["rs", "js", "css", "html", "toml", "yml", "sh", "ps1", "md", "txt", "plist", "lock", "xml"];
const PICTURES_AND_DATA: [&str; 11] =
    ["png", "jpg", "webp", "svg", "ico", "icns", "woff2", "gait", "wav", "ogg", "stl"];
const SCRIPTS: [&str; 5] = [
    "install.sh",
    "install.ps1",
    "crates/web/worker.js",
    "crates/app/src/platform/linux/gnome.js",
    "crates/app/src/platform/linux/kwin.js",
];
const OTHER_GUIDES: [&str; 5] =
    ["CLAUDE.md", "CLAUDE.local.md", "GEMINI.md", "copilot-instructions.md", ".cursorrules"];

const HOT_WORDS: usize = 500;
const LOG_BYTES: usize = 60_000;
const DAYS_BEHIND: i64 = 3;
const LOG_KINDS: [&str; 5] = ["decision", "dropped", "verdict", "field", "ratchet"];
const PAGE_KEYS: [&str; 4] = ["summary", "tags", "related", "updated"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn git(args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(root()).args(args).output().expect("git runs");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn files() -> Vec<String> {
    let listed = git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"]);
    let files: Vec<String> =
        listed.split('\0').filter(|f| !f.is_empty() && root().join(f).is_file()).map(String::from).collect();
    assert!(files.len() > 20, "git lists the files of this repo");
    files
}

fn ending(file: &str) -> &str {
    Path::new(file).extension().and_then(|e| e.to_str()).unwrap_or_default()
}

fn read(file: &str) -> String {
    std::fs::read_to_string(root().join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn texts() -> impl Iterator<Item = (String, String)> {
    files().into_iter().filter(|f| TEXT.contains(&ending(f)) || f == "LICENSE").map(|f| {
        let text = read(&f);
        (f, text)
    })
}

fn none(problems: Vec<String>, advice: &str) {
    assert!(problems.is_empty(), "{advice}:\n  {}", problems.join("\n  "));
}

#[test]
fn code_has_no_comments() {
    let found = texts()
        .filter_map(|(f, text)| comment_line(&text, ending(&f)).map(|line| format!("{f}:{line}")))
        .collect();
    none(found, "rename or split the code, or write a test, instead of a comment");
}

#[test]
fn comments_are_told_apart_from_text() {
    let at = |code: &str, kind| comment_line(code, kind);
    for (code, kind) in [
        ("let a = \"https://a.b\";", "rs"),
        ("let a = r#\"\"// \"#; let b = 'c';", "rs"),
        ("let a = ['\"', '\\'', '\\\\']; fn b<'a>(c: &'a str) {}", "rs"),
        ("import a from 'gi://Gio'; `${b}//`", "js"),
        ("#a { color: #fff }", "css"),
        ("#!/bin/sh\necho \"$#\"", "sh"),
        ("a: b#c", "yml"),
        ("- uses: a/b@0123456789abcdef0123456789abcdef01234567 # v1.2.3", "yml"),
        ("# Title // text", "md"),
    ] {
        assert_eq!(at(code, kind), None, "{code}");
    }
    for (code, kind) in [
        ("let a = \"b\"; // c", "rs"),
        ("/// a", "rs"),
        ("let a = '\"'; /* b */", "rs"),
        ("a() // b", "js"),
        ("a {} /* b */", "css"),
        ("<p></p><!-- a -->", "html"),
        ("  # a", "yml"),
        ("- uses: a/b@v1 # v1.2.3", "yml"),
        ("- uses: a/b@0123456789abcdef0123456789abcdef01234567 # a", "yml"),
        ("a = 1 # b", "toml"),
    ] {
        assert_eq!(at(code, kind), Some(1), "{code}");
    }
}

fn comment_line(text: &str, kind: &str) -> Option<usize> {
    let marks: &[&str] = match kind {
        "rs" | "js" => &["//", "/*"],
        "css" => &["/*"],
        "html" | "plist" => return text.lines().position(|l| l.contains("<!--")).map(|i| i + 1),
        "toml" | "yml" | "sh" | "ps1" => {
            let mut lines = text.lines().enumerate();
            let hashed = |l: &str| l.trim_start().starts_with('#') || l.contains(" # ");
            let allowed = |i: usize, l: &str| (i == 0 && l.starts_with("#!")) || is_pinned(l);
            return lines.find(|(i, l)| hashed(l) && !allowed(*i, l)).map(|(i, _)| i + 1);
        }
        _ => return None,
    };
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if marks.iter().any(|m| rest.starts_with(m)) {
            return Some(text[..at].matches('\n').count() + 1);
        }
        at += quoted(rest, kind).unwrap_or_else(|| rest.chars().next().map_or(1, char::len_utf8));
    }
    None
}

fn quoted(rest: &str, kind: &str) -> Option<usize> {
    let first = rest.chars().next()?;
    if first == 'r' && kind == "rs" {
        let hashes = rest[1..].len() - rest[1..].trim_start_matches('#').len();
        let end = format!("\"{}", "#".repeat(hashes));
        let body = rest[1 + hashes..].strip_prefix('"')?;
        return Some(2 + hashes + body.find(&end)? + end.len());
    }
    if first == '\'' && kind == "rs" {
        let inside = rest[1..].chars().next()?;
        let close = 1 + inside.len_utf8();
        if inside != '\\' && !rest[close..].starts_with('\'') {
            return None;
        }
    }
    let is_quote = first == '"' || first == '\'' || (first == '`' && kind == "js");
    if !is_quote {
        return None;
    }
    let mut escaped = false;
    let end = rest.char_indices().skip(1).find(|(_, c)| {
        let closes = *c == first && !escaped;
        escaped = *c == '\\' && !escaped;
        closes
    });
    end.map(|(i, _)| i + 1)
}

#[test]
fn everything_is_written_in_the_allowed_languages() {
    let known = |f: &str| match ending(f) {
        "sh" | "ps1" | "js" => SCRIPTS.contains(&f),
        "" => ["LICENSE", ".gitignore", ".gitattributes"].contains(&f),
        e => TEXT.contains(&e) || PICTURES_AND_DATA.contains(&e),
    };
    let found = files().into_iter().filter(|f| !known(f)).collect();
    none(found, "write it in Rust; a new kind of picture or data goes in PICTURES_AND_DATA");
}

#[test]
fn agents_md_is_the_only_guide() {
    let guide =
        |f: &String| OTHER_GUIDES.contains(&f.rsplit('/').next().unwrap_or(f)) || f.contains(".cursor/");
    none(files().into_iter().filter(guide).collect(), "put it in AGENTS.md");
}

#[test]
fn a_name_removed_on_purpose_stays_out() {
    let names = ["", " ", "-", "_", "."].map(|between| ["cat", "cursor"].join(between));
    let has = |text: &str| names.iter().any(|n| text.to_lowercase().contains(n));
    let mut found: Vec<String> = files().into_iter().filter(|f| has(f)).collect();
    found.extend(texts().filter(|(_, text)| has(text)).map(|(f, _)| f));
    found.extend(git(&["log", "--format=%h %B"]).lines().filter(|l| has(l)).map(|l| format!("commit: {l}")));
    none(found, "do not name it; crediting Neko is fine");
}

#[test]
fn nothing_private_is_published() {
    let homes = ["/home", "/Users", "\\Users"].map(|h| format!("{h}{}", &h[..1]));
    let mut found = Vec::new();
    for (file, text) in texts() {
        for (i, line) in text.lines().enumerate() {
            let private = homes.iter().any(|h| line.contains(h.as_str())) || has_address(line);
            if private {
                found.push(format!("{file}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    none(found, "leave out home folders and email addresses");
}

fn has_address(line: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || "._-+".contains(c);
    line.match_indices('@').any(|(i, _)| {
        let before = line[..i].chars().next_back().is_some_and(part);
        let after = &line[i + 1..];
        let domain = after[..after.find(|c| !part(c)).unwrap_or(after.len())].trim_end_matches('.');
        let last = domain.rsplit_once('.').map_or("", |(_, last)| last);
        let ours = domain == "rephlexzero.github.io";
        before && !ours && last.len() > 1 && last.chars().all(|c| c.is_ascii_alphabetic())
    })
}

#[test]
fn ci_runs_exactly_the_checks_in_the_guide() {
    let plain = |l: &str| l.replace(" --locked", "").trim().to_string();
    let guide = read("AGENTS.md");
    let checks = guide.split_once("## Checks").and_then(|(_, r)| r.split("```").nth(1)).unwrap_or_default();
    let checks: Vec<String> = checks.lines().skip(1).map(plain).filter(|l| !l.is_empty()).collect();
    let site = read(".github/workflows/site.yml");
    let steps = site.lines().filter_map(|l| l.trim().strip_prefix("- run: ")).map(plain);
    let steps: Vec<String> = steps.filter(|l| !l.starts_with("rustup")).collect();
    assert_eq!(steps, checks, "keep the Checks in AGENTS.md and the steps of site.yml the same, in order");
    assert!(site.contains("needs: check"), "nothing is published before the checks pass");
}

fn is_pinned(line: &str) -> bool {
    let action = line.trim().trim_start_matches("- ").strip_prefix("uses: ");
    let Some((action, version)) = action.and_then(|a| a.split_once(" # v")) else {
        return false;
    };
    let commit = action.split_once('@').map_or("", |(_, commit)| commit);
    let numbers: Vec<&str> = version.split('.').collect();
    commit.len() == 40
        && commit.chars().all(|c| c.is_ascii_hexdigit())
        && numbers.len() == 3
        && numbers.iter().all(|n| n.parse::<u32>().is_ok())
}

#[test]
fn workflows_use_exact_actions_and_may_only_read_by_default() {
    let mut found = Vec::new();
    for file in files().into_iter().filter(|f| f.starts_with(".github/workflows/")) {
        let text = read(&file);
        let loose = text.lines().filter(|l| l.contains("uses:") && !is_pinned(l));
        found.extend(loose.map(|l| format!("{file}: {}", l.trim())));
        if !text.contains("\npermissions:\n  contents: read\n\n") {
            found.push(format!("{file}: starts with contents: read, and a job asks for more itself"));
        }
    }
    none(found, "write actions as `owner/name@<commit> # v1.2.3`, which Dependabot keeps up to date");
}

#[test]
fn the_site_is_built_with_exact_tools_and_never_touches_the_install_scripts() {
    let site = read(".github/workflows/site.yml");
    let lock = read("Cargo.lock");
    let bindgen = lock.split_once("name = \"wasm-bindgen\"\nversion = \"").expect("wasm-bindgen is used").1;
    let bindgen = format!("wasm-bindgen@{}\n", bindgen.split('"').next().unwrap_or_default());
    assert!(site.contains(&bindgen), "site.yml should install the version in Cargo.lock, {bindgen}");
    let trunk = read("crates/web/Trunk.toml");
    let shrink = trunk.split_once("wasm_opt = \"").expect("Trunk.toml names a wasm-opt").1;
    let shrink = format!("WASM_OPT: {}\n", shrink.split('"').next().unwrap_or_default());
    assert!(site.contains(&shrink), "site.yml and Trunk.toml should use the same wasm-opt, {shrink}");
    assert!(site.contains("TRUNK_OFFLINE: \"true\""), "trunk fetches tools without checking them");
    assert!(site.contains("sha256sum -c -"), "wasm-opt is checked before it is unpacked");
    let (build, deploy) = site.split_once("\n  deploy:\n").expect("the site has its own deploy job");
    let scripts = |text: &str| text.contains("install.sh") || text.contains("install.ps1");
    assert!(!scripts(build) && !scripts(&read("crates/web/index.html")), "only deploy adds the scripts");
    let copy = deploy.find("run: cp install.sh install.ps1 site/").expect("deploy adds the scripts");
    assert!(deploy.find("download-artifact@").is_some_and(|at| at < copy), "the scripts go on top");
    assert_eq!(deploy.matches("run:").count(), 1, "deploy runs nothing but that copy");
}

#[test]
fn tools_come_with_a_checksum_and_updates_wait_two_weeks() {
    let flows = files().into_iter().filter(|f| f.starts_with(".github/workflows/")).map(|f| (read(&f), f));
    let loose =
        flows.filter(|(t, _)| t.matches("install-action@").count() != t.matches("fallback: none").count());
    none(loose.map(|(_, f)| f).collect(), "give install-action `fallback: none`, or it skips the checksum");
    let bot = read(".github/dependabot.yml");
    let kinds = bot.matches("package-ecosystem:").count();
    assert_eq!(bot.matches("default-days: 14").count(), kinds, "a bad release is usually found within days");
}

#[test]
fn every_file_of_a_release_is_attested_before_it_is_published() {
    let release = read(".github/workflows/release.yml");
    let (before, publish) = release.split_once("gh release create").expect("a release is created");
    let (_, attested) = before.split_once("subject-path: |").expect("files are attested first");
    let attested: Vec<&str> =
        attested.lines().skip(1).map(str::trim).take_while(|l| !l.contains(' ')).collect();
    let published = publish.lines().next().and_then(|l| l.split_once("--generate-notes "));
    let published: Vec<&str> = published.map_or("", |(_, files)| files).split_whitespace().collect();
    assert_eq!(attested, published);
}

#[test]
fn every_download_carries_the_licence() {
    assert!(read("LICENSE").contains("GNU GENERAL PUBLIC LICENSE"));
    assert!(read("Cargo.toml").contains("license = \"GPL-3.0-only\""));
    let release = read(".github/workflows/release.yml");
    let packs =
        ["tar -czf out/pitterpat-${{ matrix.name }}.tar.gz -C", "7z a ", "cp assets/mac/pitterpat.icns"];
    for pack in packs {
        let line = release.lines().find(|l| l.contains(pack)).unwrap_or_else(|| panic!("no line has {pack}"));
        assert!(line.contains("LICENSE"), "add LICENSE to: {}", line.trim());
    }
}

#[test]
fn the_readme_and_the_site_count_and_name_every_animal() {
    const TENS: [(&str, usize); 3] = [("twenty", 20), ("thirty", 30), ("forty", 40)];
    const ONES: [&str; 10] =
        ["", "-one", "-two", "-three", "-four", "-five", "-six", "-seven", "-eight", "-nine"];
    let all = Species::ALL.len();
    let (ten, from) = TENS.into_iter().rfind(|(_, n)| *n <= all).expect("at least twenty animals");
    let count = format!("{ten}{} ", ONES[all - from]);
    let readme = read("README.md").to_lowercase();
    let list = readme.split("\n\n").find(|p| p.starts_with(&format!("there are {count}animals: ")));
    let list = list.unwrap_or_else(|| panic!("the README should say there are {count}animals"));
    let unnamed = Species::ALL.iter().map(|s| s.habits().name.to_lowercase());
    none(unnamed.filter(|n| !list.contains(n)).collect(), "the README should name these animals");
    let page = read("crates/web/index.html").to_lowercase();
    assert_eq!(page.matches(&count).count(), 2, "the site should say {count}animals and picture as many");
}

#[test]
fn a_new_picture_gets_a_new_address_so_nobody_shows_the_old_one() {
    let page = read("crates/web/index.html");
    for name in ["card.png", "icon.png"] {
        let bytes = std::fs::read(root().join("assets").join(name)).expect("the picture is there");
        let sum = bytes.iter().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(*b)).wrapping_mul(0x0100_0193));
        let address = format!("{name}?v={sum:08x}\"");
        assert!(page.contains(&address), "chat apps keep old pictures; index.html should say {address}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_installer_refuses_a_download_that_does_not_match_its_checksum() {
    let place = std::env::temp_dir().join(format!("pitterpat-installer-{}", std::process::id()));
    let (from, home) = (place.join("from"), place.join("home"));
    std::fs::create_dir_all(&from).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let names = ["pitterpat-linux-x64.tar.gz", "pitterpat-linux-arm64.tar.gz"];
    names.iter().for_each(|n| std::fs::write(from.join(n), "not what was published").unwrap());
    let wrong: String = names.iter().map(|n| format!("{}  {n}\n", "0".repeat(64))).collect();
    for sums in [wrong.as_str(), "", "nothing to see here\n"] {
        std::fs::write(from.join("SHA256SUMS"), sums).unwrap();
        let mut installer = Command::new("sh");
        installer.arg(root().join("install.sh")).env("HOME", &home).env_remove("XDG_DATA_HOME");
        let out = installer.env("PITTERPAT_FROM", format!("file://{}", from.display())).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && said.contains("the download is damaged"), "{sums:?}: {said}");
        assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0, "nothing is installed");
    }
    std::fs::remove_dir_all(place).unwrap();
}

#[test]
fn hot_is_short_and_fresh() {
    let hot = read("hot.md");
    let words = hot.split_whitespace().count();
    assert!(words <= HOT_WORDS, "hot.md has {words} words, over {HOT_WORDS}; move finished work to log.md");
    let as_of = hot.lines().take(15).find_map(|l| day(l.split_once("As of ")?.1));
    let as_of = as_of.expect("hot.md has a line `As of YYYY-MM-DD` near the top");
    let newest = log_entries().last().map_or(as_of, |e| e.day);
    assert!(newest - as_of <= DAYS_BEHIND, "log.md is {} days ahead of hot.md; refresh it", newest - as_of);
}

struct Entry {
    line: String,
    day: i64,
}

fn log_entries() -> Vec<Entry> {
    let log = read("log.md");
    let entries = log.lines().filter(|l| l.starts_with("- "));
    entries
        .map(|l| Entry { line: l.into(), day: day(l.trim_start_matches("- **")).unwrap_or(i64::MIN) })
        .collect()
}

#[test]
fn log_is_small_and_in_one_format() {
    let bytes = read("log.md").len();
    assert!(
        bytes <= LOG_BYTES,
        "log.md has {bytes} bytes; move its oldest months, unchanged, to docs/log-archive"
    );
    let entries = log_entries();
    let well_formed = |e: &&Entry| {
        let head = e.line.strip_prefix("- **").and_then(|l| l.split_once("** ")).map_or("", |(head, _)| head);
        let kind = head.rsplit_once(" [").and_then(|(_, k)| k.strip_suffix(']')).unwrap_or_default();
        e.day == i64::MIN || head.matches('[').count() != 2 || !LOG_KINDS.contains(&kind)
    };
    let odd = entries.iter().filter(well_formed).map(|e| e.line.clone()).collect();
    none(odd, "write log entries as `- **YYYY-MM-DD [area] [decision|dropped|verdict|field|ratchet]** text`");
    assert!(entries.is_sorted_by_key(|e| e.day), "log.md grows at the bottom, oldest first");
}

fn day(text: &str) -> Option<i64> {
    let date = text.get(..10)?;
    let parts: Vec<i64> = date.split('-').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [year, month @ 1..=12, day @ 1..=31] = parts[..] else {
        return None;
    };
    let (y, m) = if month < 3 { (year - 1, month + 9) } else { (year, month - 3) };
    Some(y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + day)
}

#[test]
fn every_wiki_page_is_in_the_index_and_well_formed() {
    let index = read("index.md");
    let pages: Vec<String> = files().into_iter().filter(|f| f.starts_with("wiki/")).collect();
    let mut found = Vec::new();
    for page in &pages {
        let text = read(page);
        let head =
            text.strip_prefix("---\n").and_then(|t| t.split_once("\n---\n")).map_or("", |(head, _)| head);
        let pairs: Vec<(&str, &str)> = head.lines().filter_map(|l| l.split_once(": ")).collect();
        if !pairs.iter().map(|(k, _)| *k).eq(PAGE_KEYS) || head.lines().count() != PAGE_KEYS.len() {
            found.push(format!("{page}: starts with {PAGE_KEYS:?}, one line each, between --- lines"));
            continue;
        }
        let row = index.lines().find(|l| l.contains(&format!("]({page})"))).unwrap_or_default();
        if !row.contains(pairs[0].1) {
            found.push(format!("{page}: needs a row in index.md with its link and its summary"));
        }
        let related = pairs[2].1.split(',').map(str::trim).filter(|r| *r != "none");
        found.extend(
            related.filter(|r| !pages.contains(&format!("wiki/{r}"))).map(|r| format!("{page}: no page {r}")),
        );
        if day(pairs[3].1).is_none() {
            found.push(format!("{page}: updated is a date, YYYY-MM-DD"));
        }
    }
    none(found, "fix the wiki");
}

#[test]
fn paths_and_links_in_the_guides_exist() {
    let files = files();
    let folders: BTreeSet<&str> =
        files.iter().flat_map(|f| f.match_indices('/').map(|(i, _)| &f[..i])).collect();
    let exists = |p: &str| {
        let p = p.trim_end_matches('/');
        let named = |f: &str| f == p || f.ends_with(&format!("/{p}"));
        files.iter().any(|f| named(f)) || folders.iter().any(|f| named(f))
    };
    let mut found = Vec::new();
    for file in files.iter().filter(|f| ending(f) == "md") {
        let text = read(file);
        let mut fenced = false;
        for (i, line) in text.lines().enumerate() {
            fenced ^= line.starts_with("```");
            if fenced {
                continue;
            }
            let spans = line.split('`').skip(1).step_by(2).filter(|s| is_path(s));
            let from = Path::new(file).parent().unwrap_or(Path::new(""));
            let links = line.split("](").skip(1).filter_map(|l| l.split([')', '#']).next());
            let links = links.filter(|l| !l.is_empty() && !l.contains(':'));
            let broken_links = links.filter(|l| !root().join(from).join(l).exists());
            let broken_paths = spans.filter(|s| !exists(s) && git(&["check-ignore", s]).is_empty());
            found.extend(broken_paths.chain(broken_links).map(|p| format!("{file}:{}: {p}", i + 1)));
        }
    }
    none(found, "these paths are not in the repo");
}

fn is_path(span: &str) -> bool {
    let plain = span.chars().all(|c| c.is_ascii_alphanumeric() || "._-/".contains(c));
    let known = TEXT.contains(&ending(span)) || ending(span) == "gait";
    let inside =
        span.split_once('/').is_some_and(|(first, _)| root().join(first).exists() && !first.is_empty());
    plain && (known || inside)
}
