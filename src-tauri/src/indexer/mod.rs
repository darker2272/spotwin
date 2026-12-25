use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub subtitle: String,
}

pub fn cache_path() -> PathBuf {
    let root = dirs::data_local_dir()
        .unwrap_or_else(env::temp_dir)
        .join("SpotWin");
    root.join("cache").join("apps.json")
}

pub fn load_cache(path: &Path) -> Vec<AppEntry> {
    match fs::read(path) {
        Ok(data) => serde_json::from_slice::<Vec<AppEntry>>(&data).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn rebuild(path: &Path) -> Result<Vec<AppEntry>, String> {
    let entries = scan_start_menu();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("Не удалось создать каталог кэша: {error}"))?;
    }

    let temp_path = path.with_extension("json.tmp");
    let json = serde_json::to_vec_pretty(&entries)
        .map_err(|error| format!("Не удалось сериализовать индекс: {error}"))?;
    fs::write(&temp_path, json).map_err(|error| format!("Не удалось записать кэш: {error}"))?;

    // Windows rename does not replace an existing destination, so remove the old cache first.
    if path.exists() {
        fs::remove_file(path).map_err(|error| format!("Не удалось обновить старый кэш: {error}"))?;
    }
    fs::rename(&temp_path, path).map_err(|error| format!("Не удалось завершить запись кэша: {error}"))?;
    Ok(entries)
}

fn scan_start_menu() -> Vec<AppEntry> {
    let mut roots = Vec::new();
    if let Some(app_data) = dirs::config_dir() {
        roots.push(app_data.join("Microsoft").join("Windows").join("Start Menu").join("Programs"));
    }
    if let Ok(program_data) = env::var("ProgramData") {
        roots.push(PathBuf::from(program_data).join("Microsoft").join("Windows").join("Start Menu").join("Programs"));
    }

    let mut entries = Vec::new();
    let mut seen = HashSet::new();

    for root in roots {
        if !root.is_dir() {
            continue;
        }
        for item in WalkDir::new(&root)
            .follow_links(false)
            .max_depth(12)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !item.file_type().is_file() {
                continue;
            }
            let path = item.path();
            if path.extension().and_then(|ext| ext.to_str()).map(|ext| ext.eq_ignore_ascii_case("lnk")) != Some(true) {
                continue;
            }
            let path_string = path.to_string_lossy().to_string();
            let id = stable_id(&path_string);
            if !seen.insert(id.clone()) {
                continue;
            }
            let name = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or("Приложение").trim().to_string();
            if name.is_empty() {
                continue;
            }
            entries.push(AppEntry {
                id,
                aliases: aliases_for(&name),
                name,
                path: path_string,
            });
        }
    }

    entries.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    entries
}

fn stable_id(path: &str) -> String {
    let mut hasher = DefaultHasher::new();
    path.to_lowercase().hash(&mut hasher);
    format!("lnk-{:016x}", hasher.finish())
}

fn aliases_for(name: &str) -> Vec<String> {
    let mut aliases = Vec::new();
    let normalized = name.to_lowercase();
    let words: Vec<&str> = normalized
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    if words.len() > 1 {
        aliases.push(words.join(" "));
        aliases.push(words.concat());
    }
    let initials: String = words.iter().filter_map(|word| word.chars().next()).collect();
    if initials.len() > 1 {
        aliases.push(initials);
    }

    if normalized.contains("visual studio code") {
        aliases.extend(["vscode".to_string(), "code".to_string()]);
    }
    if normalized.contains("google chrome") {
        aliases.push("chrome".to_string());
    }
    if normalized.contains("microsoft edge") {
        aliases.extend(["edge".to_string(), "ms edge".to_string()]);
    }
    aliases.sort();
    aliases.dedup();
    aliases
}

pub fn search(entries: &[AppEntry], query: &str, limit: usize) -> Vec<SearchHit> {
    let matcher = SkimMatcherV2::default().ignore_case();
    let normalized_query = query.trim();
    let mut ranked: Vec<(i64, &AppEntry)> = entries
        .iter()
        .filter_map(|entry| {
            if normalized_query.is_empty() {
                return Some((0, entry));
            }
            let mut best = matcher.fuzzy_match(&entry.name, normalized_query).unwrap_or(-1);
            for alias in &entry.aliases {
                best = best.max(matcher.fuzzy_match(alias, normalized_query).unwrap_or(-1));
            }
            if best < 0 { None } else { Some((best, entry)) }
        })
        .collect();

    ranked.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.name.cmp(&right.1.name)));
    ranked
        .into_iter()
        .take(limit)
        .map(|(_, entry)| SearchHit {
            id: entry.id.clone(),
            title: entry.name.clone(),
            subtitle: "Приложение · Start Menu".to_string(),
        })
        .collect()
}
