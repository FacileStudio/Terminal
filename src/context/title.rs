use crate::context::Context;
use std::path::{Path, PathBuf};

#[derive(PartialEq)]
pub struct ContextTitle {
    pub content: String,
}

impl Default for ContextTitle {
    fn default() -> Self {
        Self { content: String::from("~") }
    }
}

fn replace_home_prefix(absolute: &str) -> String {
    #[cfg(unix)]
    {
        let Some(home) = dirs::home_dir() else {
            return absolute.to_string();
        };
        let Ok(stripped) = Path::new(absolute).strip_prefix(&home) else {
            return absolute.to_string();
        };
        let s = stripped.to_string_lossy();
        if s.is_empty() { "~".to_string() } else { format!("~/{s}") }
    }
    #[cfg(not(unix))]
    {
        absolute.to_string()
    }
}

pub(super) fn shorten_path(absolute: &str) -> String {
    let display_path = replace_home_prefix(absolute);
    let components: Vec<&str> = display_path.split('/').filter(|s| !s.is_empty()).collect();
    if components.len() >= 4 {
        format!("…/{}", components[components.len() - 3..].join("/"))
    } else {
        display_path
    }
}

/// Whether the title has `{{ }}` variables to render.
#[inline]
pub fn is_template(title: &str) -> bool {
    title.contains("{{")
}

/// Render the title template using event-known terminal metadata.
#[inline]
pub fn update_title<T: terminal_backend::event::EventListener>(
    template: &str,
    context: &Context<T>,
    prefetched_title: Option<&str>,
) -> String {
    if !is_template(template) {
        return template.to_string();
    }
    let (terminal_title, current_directory) =
        fetch_title_and_dir(template, context, prefetched_title);
    static RE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\{\{(.*?)\}\}").unwrap());

    let mut rendered = template.to_owned();
    for (full_match, [variable]) in RE.captures_iter(template).map(|c| c.extract()) {
        if let Some(value) =
            eval_placeholder(variable, context, &terminal_title, current_directory.as_ref())
        {
            rendered = rendered.replace(full_match, &value);
        }
    }
    rendered
}

fn fetch_title_and_dir<T: terminal_backend::event::EventListener>(
    template: &str,
    context: &Context<T>,
    prefetched_title: Option<&str>,
) -> (String, Option<PathBuf>) {
    let lowered = template.to_lowercase();
    let needs_title = lowered.contains("title") && prefetched_title.is_none();
    let needs_path = lowered.contains("path");
    if !needs_title && !needs_path {
        return (prefetched_title.unwrap_or_default().to_string(), None);
    }
    let terminal = context.terminal.lock();
    let title = prefetched_title.map_or_else(|| terminal.title.to_string(), str::to_string);
    (title, terminal.current_directory.clone())
}

fn eval_placeholder<T: terminal_backend::event::EventListener>(
    variable: &str,
    context: &Context<T>,
    terminal_title: &str,
    current_directory: Option<&PathBuf>,
) -> Option<String> {
    let parts: Vec<&str> = variable.split("||").collect();
    let last_idx = parts.len().saturating_sub(1);
    for (idx, part) in parts.iter().enumerate() {
        let Some((value, always_match)) =
            resolve_variable(part.trim(), context, terminal_title, current_directory)
        else {
            continue;
        };
        if always_match || !value.is_empty() || idx == last_idx {
            return Some(value);
        }
    }
    None
}

fn resolve_variable<T: terminal_backend::event::EventListener>(
    name: &str,
    context: &Context<T>,
    terminal_title: &str,
    current_directory: Option<&PathBuf>,
) -> Option<(String, bool)> {
    let dir_str = || {
        current_directory
            .and_then(|d| d.clone().into_os_string().into_string().ok())
            .unwrap_or_default()
    };
    match name.to_lowercase().as_str() {
        "columns" => Some((context.dimension.columns.to_string(), true)),
        "lines" => Some((context.dimension.lines.to_string(), true)),
        "program" => Some((context.spawned_program.clone(), true)),
        "title" => Some((terminal_title.to_string(), false)),
        "absolute_path" => Some((dir_str(), false)),
        "relative_path" => {
            let raw = dir_str();
            let val = if raw.is_empty() { raw } else { shorten_path(&raw) };
            Some((val, false))
        }
        _ => None,
    }
}
