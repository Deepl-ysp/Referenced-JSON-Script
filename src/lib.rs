//! RJS language runtime.
//!
//! RJS is independent of Tauri and VLG. Files are read as ordinary UTF-8 text;
//! JSON imports are parsed as plain JSON. Relative imports are resolved from
//! the directory of the importing RJS file.

mod ast;
mod eval;
mod lexer;
mod parser;
mod syntax;

use parser::Parser;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// The evaluated result of an RJS entry module.
#[derive(Debug, Clone)]
pub struct RjsDocument {
    exports: HashMap<String, Value>,
    main: Value,
}

impl RjsDocument {
    /// Returns all public exports from the entry module.
    pub fn exports(&self) -> &HashMap<String, Value> {
        &self.exports
    }

    /// Returns the entry module's `main` export.
    pub fn main(&self) -> &Value {
        &self.main
    }

    /// Serializes `main` as compact JSON.
    pub fn main_json(&self) -> Result<String, String> {
        serde_json::to_string(&self.main)
            .map_err(|e| format!("failed to serialize RJS main as JSON: {e}"))
    }

    /// Serializes `main` as pretty JSON.
    pub fn main_json_pretty(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.main)
            .map_err(|e| format!("failed to serialize RJS main as JSON: {e}"))
    }
}

/// Parses and evaluates an RJS source string without file imports.
///
/// Use [`parse_source_with_loader`] when the source contains imports.
pub fn parse_source(source: &str) -> Result<HashMap<String, Value>, String> {
    parse_source_with_loader(source, |_| {
        Err(
            "this source parser has no import resolver; use parse_file or parse_source_with_loader"
                .into(),
        )
    })
}

/// Parses and evaluates RJS source with a caller-provided module loader.
///
/// The loader receives the import specifier and must return a map of exported
/// symbols. JSON imports must return the fixed `json` symbol.
pub fn parse_source_with_loader<F>(
    source: &str,
    mut loader: F,
) -> Result<HashMap<String, Value>, String>
where
    F: FnMut(&str) -> Result<HashMap<String, Value>, String>,
{
    let mut parser = Parser::new(source)?;
    parser.parse(&mut loader)
}

/// Loads an RJS module from a plain-text file and returns its public exports.
///
/// Import paths are resolved relative to the file containing the import.
pub fn load_module(path: impl AsRef<Path>) -> Result<HashMap<String, Value>, String> {
    let path = absolute_existing_file(path.as_ref())?;
    if path.extension().and_then(|x| x.to_str()) != Some("rjs") {
        return Err(format!(
            "RJS module '{}' must use the .rjs extension",
            path.display()
        ));
    }
    let mut loader = Loader {
        active: HashSet::new(),
    };
    loader.load_rjs(&path)
}

/// Parses an RJS entry file. The entry file must export an object named `main`.
pub fn parse_file(path: impl AsRef<Path>) -> Result<RjsDocument, String> {
    let path = absolute_existing_file(path.as_ref())?;
    if path.extension().and_then(|x| x.to_str()) != Some("rjs") {
        return Err(format!(
            "RJS entry '{}' must use the .rjs extension",
            path.display()
        ));
    }
    let mut loader = Loader {
        active: HashSet::new(),
    };
    let exports = loader.load_rjs(&path)?;
    let main = exports
        .get("main")
        .cloned()
        .ok_or_else(|| format!("RJS entry '{}' must export `main`", path.display()))?;
    if !main.is_object() {
        return Err(format!(
            "RJS entry '{}' export `main` must be an object",
            path.display()
        ));
    }
    Ok(RjsDocument { exports, main })
}

/// Parses an RJS entry file and serializes its `main` export as JSON.
pub fn parse_file_json(path: impl AsRef<Path>) -> Result<String, String> {
    parse_file(path)?.main_json()
}

fn absolute_existing_file(path: &Path) -> Result<PathBuf, String> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| format!("cannot resolve current directory: {e}"))?
            .join(path)
    };
    fs::canonicalize(&absolute)
        .map_err(|e| format!("cannot resolve RJS path '{}': {e}", absolute.display()))
}

struct Loader {
    active: HashSet<PathBuf>,
}

impl Loader {
    fn load_rjs(&mut self, path: &Path) -> Result<HashMap<String, Value>, String> {
        let canonical = fs::canonicalize(path)
            .map_err(|e| format!("cannot resolve imported RJS file '{}': {e}", path.display()))?;
        if !self.active.insert(canonical.clone()) {
            return Err(format!(
                "cyclic RJS import detected at '{}'",
                canonical.display()
            ));
        }

        let result = (|| {
            let source = fs::read_to_string(&canonical)
                .map_err(|e| format!("cannot read RJS file '{}': {e}", canonical.display()))?;
            let mut parser =
                Parser::new(&source).map_err(|e| format!("{}: {e}", canonical.display()))?;
            let current = canonical.clone();
            let mut import_loader = |specifier: &str| -> Result<HashMap<String, Value>, String> {
                let resolved = resolve_import(&current, specifier)?;
                match resolved.extension().and_then(|x| x.to_str()) {
                    Some("rjs") => self.load_rjs(&resolved),
                    Some("json") => load_json(&resolved),
                    _ => Err(format!(
                        "unsupported import extension in '{}'; expected .rjs or .json",
                        resolved.display()
                    )),
                }
            };
            parser
                .parse(&mut import_loader)
                .map_err(|e| format!("{}: {e}", canonical.display()))
        })();

        self.active.remove(&canonical);
        result
    }
}

fn resolve_import(current_file: &Path, specifier: &str) -> Result<PathBuf, String> {
    let spec = Path::new(specifier);
    if spec.is_absolute() {
        return Err(format!("absolute imports are not supported: '{specifier}'"));
    }
    let parent = current_file.parent().unwrap_or_else(|| Path::new("."));
    let joined = parent.join(spec);
    let resolved = fs::canonicalize(&joined).map_err(|e| {
        format!(
            "cannot resolve import '{specifier}' from '{}': {e}",
            current_file.display()
        )
    })?;
    if !resolved.is_file() {
        return Err(format!("import '{}' is not a file", resolved.display()));
    }
    match resolved.extension().and_then(|x| x.to_str()) {
        Some("rjs") | Some("json") => Ok(resolved),
        _ => Err(format!(
            "unsupported import extension in '{specifier}'; expected .rjs or .json"
        )),
    }
}

fn load_json(path: &Path) -> Result<HashMap<String, Value>, String> {
    let source = fs::read_to_string(path)
        .map_err(|e| format!("cannot read JSON file '{}': {e}", path.display()))?;
    let json: Value = serde_json::from_str(&source)
        .map_err(|e| format!("JSON file '{}' is invalid: {e}", path.display()))?;
    Ok(HashMap::from([("json".to_string(), json)]))
}
