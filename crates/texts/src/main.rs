//! `cargo run --release -p hm-texts -- update`, `check`, `stats` or `new <code>`. See `docs/TRANSLATING.md`.

use hm_texts::{RULES, begin, check, collect, folder, languages, merge, template};
use hm_words::po::{Entry, File};
use std::{fs, path::Path, process::ExitCode};

fn read(path: &Path) -> Result<File, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    File::read(&text).map_err(|e| format!("{}: {e}", path.display()))
}
fn write(path: &Path, file: &File) -> Result<(), String> {
    fs::write(path, file.write()).map_err(|e| format!("{}: {e}", path.display()))
}

fn words(e: &Entry) -> usize {
    let many = e.many.as_deref().unwrap_or_default();
    e.text.split_whitespace().count() + many.split_whitespace().count()
}

fn run(args: &[String]) -> Result<(), String> {
    let (all, mut trouble) = collect();
    let real = |f: &File| -> Vec<Entry> {
        let entries = f.entries.iter();
        entries.filter(|e| !e.text.is_empty() && !e.obsolete).cloned().collect()
    };
    match args.first().map(String::as_str) {
        Some("update") => {
            write(&template(), &all)?;
            for path in languages() {
                write(&path, &merge(&all, &read(&path)?))?;
            }
            println!("{} texts", real(&all).len());
        }
        Some("new") => {
            let code = args.get(1).map(String::as_str).unwrap_or_default();
            let known: Vec<&str> = RULES.iter().map(|r| r.0).collect();
            let head = begin(code).ok_or(format!(
                "Known are {}. For another one, add it to RULES in crates/texts.",
                known.join(", ")
            ))?;
            let path = folder().join(format!("{code}.po"));
            if path.exists() {
                return Err(format!("{} is there already", path.display()));
            }
            write(&path, &merge(&all, &head))?;
            println!("{}", path.display());
        }
        Some("check") => {
            if read(&template())? != File::read(&all.write()).map_err(|e| e.to_string())? {
                trouble.push("game/lang/hearthmoor.pot is out of date. Run `hm-texts update`".into());
            }
            for path in languages() {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let found = check(&all, &read(&path)?);
                trouble.extend(found.into_iter().map(|f| format!("{name}: {f}")));
            }
        }
        Some("stats") => {
            let texts = real(&all);
            let total: usize = texts.iter().map(words).sum();
            println!("English: {} texts, {total} words", texts.len());
            let mut by: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
            for e in &texts {
                let o = e.origins.first().map_or("", String::as_str);
                let part: Vec<&str> = o.split('/').take(3).collect();
                let one = by.entry(part.join("/")).or_default();
                one.0 += 1;
                one.1 += words(e);
            }
            for (part, (n, words)) in by {
                println!("  {part}: {n} texts, {words} words");
            }
            for path in languages() {
                let file = read(&path)?;
                let done: Vec<Entry> = real(&file).into_iter().filter(Entry::is_done).collect();
                let words: usize = done.iter().map(words).sum();
                println!(
                    "{}: {} texts done, {}% of the words",
                    file.header("X-Name").unwrap_or("?"),
                    done.len(),
                    words * 100 / total.max(1)
                );
            }
        }
        _ => return Err("usage: hm-texts update | check | stats | new <code>".into()),
    }
    if trouble.is_empty() {
        Ok(())
    } else {
        Err(trouble.join("\n"))
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
