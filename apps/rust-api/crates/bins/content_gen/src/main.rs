//! The content compiler (mmo.md §12.7): reads `content/`, checks it, and writes
//!
//! - `<out>/content.bin`: the postcard `ContentDb` behind a header with `CONTENT_HASH`;
//! - `<out>/text/<lang>.json`: one client text bundle per language (sorted; `TextId` n is the n-th
//!   key in all of them). A key a language lacks holds the English line, and is counted in a
//!   `check-content: warning:` line;
//! - `<out-ts>/content-ids.ts`: the hash and every table's key → id map, for the web client;
//! - `<out-ts>/content-story.ts`: the quest, dialogue, area and skill tree rows of its panels;
//! - `<out>/wanderers.json`: the names and chat lines of `rb_bin_wanderers` (`content/wanderers/`);
//!   `<out>/scrapers.json` the same of the hostile faction (`content/scrapers/`).
//!
//! `rb_bin_content_gen --content <dir> --out <dir> --out-ts <dir>`
//!
//! Every output is gitignored and written only when its bytes change. Errors are printed one per
//! line, prefixed `check-content: `, and fail the run (`pnpm check` runs it).

#[cfg(test)]
mod fuzz_tests;
mod load;
mod story;
mod text;
mod ts;
mod validate;
mod wanderers;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rb_sim_content::{CONTENT_FORMAT_VERSION, Content, frame};

const USAGE: &str = "usage: rb_bin_content_gen --content <dir> --out <dir> --out-ts <dir>";

struct Args {
    content: PathBuf,
    out: PathBuf,
    out_ts: PathBuf,
}

fn parse_args(mut argv: impl Iterator<Item = String>) -> Result<Args, String> {
    let (mut content, mut out, mut out_ts) = (None, None, None);
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--content" => content = argv.next().map(PathBuf::from),
            "--out" => out = argv.next().map(PathBuf::from),
            "--out-ts" => out_ts = argv.next().map(PathBuf::from),
            // Accepted for symmetry with rb_bin_contract_gen: both modes check and write.
            "--check" | "--write" => {}
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    match (content, out, out_ts) {
        (Some(content), Some(out), Some(out_ts)) => Ok(Args {
            content,
            out,
            out_ts,
        }),
        _ => Err(USAGE.to_owned()),
    }
}

/// Writes only when the bytes differ, so watchers and incremental builds stay quiet.
fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Loads, checks and encodes `content/`: the tables and the bytes of `content.bin`.
fn compile(root: &Path) -> Result<(load::Loaded, Vec<u8>, Content), Vec<String>> {
    let loaded = load::load(root)?;
    validate::validate(&loaded)?;

    let body = postcard::to_stdvec(&loaded.db).map_err(|e| vec![format!("encode: {e}")])?;
    let bin = frame(&body);
    // Decode what was written: the sim reads exactly these bytes.
    let decoded = Content::decode(&bin).map_err(|e| vec![format!("round trip: {e}")])?;
    if decoded.db != loaded.db {
        return Err(vec![
            "round trip: content.bin does not decode to the same tables".to_owned(),
        ]);
    }
    Ok((loaded, bin, decoded))
}

fn run() -> Result<(), Vec<String>> {
    let args = parse_args(std::env::args().skip(1)).map_err(|e| vec![e])?;
    let (loaded, bin, decoded) = compile(&args.content)?;
    let pools = wanderers::compile(&args.content, &wanderers::WANDERERS)?;
    let scrapers = wanderers::compile(&args.content, &wanderers::SCRAPERS)?;

    let one = |r: Result<(), String>| r.map_err(|e| vec![e]);
    one(write_if_changed(&args.out.join("content.bin"), &bin))?;
    let bundle_path = |lang: &str| args.out.join(format!("text/{lang}.json"));
    one(write_if_changed(
        &bundle_path(text::SOURCE_LANG),
        text::bundle(&loaded.text).as_bytes(),
    ))?;
    for (lang, translation) in &loaded.translations {
        let merged = text::with_fallback(&loaded.text, translation);
        if merged.missing > 0 {
            eprintln!(
                "check-content: warning: content/text/{lang}.json: {} of {} keys missing, using English",
                merged.missing,
                loaded.text.len()
            );
        }
        one(write_if_changed(
            &bundle_path(lang),
            text::bundle(&merged.text).as_bytes(),
        ))?;
    }
    let ids = ts::emit(
        &loaded.keys,
        &decoded.db,
        decoded.hash,
        CONTENT_FORMAT_VERSION,
    );
    one(write_if_changed(
        &args.out_ts.join("content-ids.ts"),
        ids.as_bytes(),
    ))?;
    one(write_if_changed(
        &args.out_ts.join("content-story.ts"),
        story::emit(&decoded.db).as_bytes(),
    ))?;
    one(write_if_changed(
        &args.out.join("wanderers.json"),
        pools.as_bytes(),
    ))?;
    one(write_if_changed(
        &args.out.join("scrapers.json"),
        scrapers.as_bytes(),
    ))?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(errors) => {
            for e in &errors {
                eprintln!("check-content: {e}");
            }
            eprintln!("check-content: {} error(s)", errors.len());
            ExitCode::FAILURE
        }
    }
}
