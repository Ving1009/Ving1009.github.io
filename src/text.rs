use crate::models::{Episode, SeasonPresentation};
use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;

pub fn normalize_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.to_lowercase().nfd() {
        let code = ch as u32;
        if (0x0300..=0x036F).contains(&code) {
            continue;
        }
        match ch {
            'đ' | 'Đ' => out.push('d'),
            other => out.push(other),
        }
    }
    out
}

pub fn repair_text(value: &str) -> String {
    if !value.contains('Ã') && !value.contains('Â') && !value.contains('â') {
        return value.to_string();
    }
    let bytes: Option<Vec<u8>> = value
        .chars()
        .map(|c| {
            let code = c as u32;
            if code <= 0xFF {
                Some(code as u8)
            } else {
                None
            }
        })
        .collect();
    if let Some(raw) = bytes {
        if let Ok(decoded) = String::from_utf8(raw) {
            return decoded;
        }
    }
    value.to_string()
}

pub fn slugify(value: &str) -> String {
    let norm = normalize_text(&repair_text(value));
    let mut out = String::with_capacity(norm.len());
    let mut prev_dash = false;
    for ch in norm.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

pub fn unique_slug(base: &str, used: &HashSet<String>) -> String {
    let root = {
        let s = slugify(base);
        if s.is_empty() {
            "movie".to_string()
        } else {
            s
        }
    };
    if !used.contains(&root) {
        return root;
    }
    let mut index = 2usize;
    loop {
        let candidate = format!("{root}-{index}");
        if !used.contains(&candidate) {
            return candidate;
        }
        index += 1;
    }
}

pub fn tokenize(value: &str) -> Vec<String> {
    normalize_text(value)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|tok| tok.len() >= 2)
        .map(|tok| tok.to_string())
        .collect()
}

pub fn split_list(value: &str) -> Vec<String> {
    value
        .split([',', ';', '\n', '\r'])
        .map(|item| repair_text(item.trim()))
        .filter(|item| !item.is_empty())
        .collect()
}

pub fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

pub fn escape_attr(value: &str) -> String {
    escape_html(value).replace('`', "&#96;")
}

pub fn escape_css_url(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\'' | '"' | '(' | ')' | '\\' | '\n' | '\r' => {
                out.push('\\');
                out.push(ch);
            }
            other => out.push(other),
        }
    }
    out
}

pub fn is_valid_url(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace()) {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if let Some(rest) = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
    {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        return !host.is_empty() && !host.starts_with('.');
    }
    false
}

pub fn sanitize_media_url(value: &str, fallback: &str) -> String {
    let clean = value.trim();
    if clean.is_empty() {
        return fallback.to_string();
    }
    let lower = clean.to_ascii_lowercase();
    if lower.starts_with("data:image/svg+xml;")
        || lower.starts_with("data:image/png;")
        || lower.starts_with("data:image/jpeg;")
        || lower.starts_with("data:image/webp;")
        || lower.starts_with("data:image/gif;")
    {
        return clean.to_string();
    }
    let is_safe_relative = !clean.contains("..")
        && !clean.starts_with('/')
        && clean
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '-'))
        && (lower.ends_with(".svg")
            || lower.ends_with(".png")
            || lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".webp"));
    if is_safe_relative || is_valid_url(clean) {
        clean.to_string()
    } else {
        fallback.to_string()
    }
}

pub fn is_hls_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let without_query = lower.split('?').next().unwrap_or(&lower);
    without_query.ends_with(".m3u8")
}

pub fn is_embed_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    const PATTERNS: &[&str] = &[
        "youtube.com",
        "youtu.be",
        "vimeo.com",
        "dailymotion.com",
        "ok.ru",
        "drive.google.com",
        "mega.nz",
        "odysee.com",
        "streamc.xyz",
        "/embed/",
        "/embed.php",
    ];
    PATTERNS.iter().any(|pat| lower.contains(pat))
}

pub fn get_youtube_id(url: &str) -> Option<String> {
    let raw = if let Some(idx) = url.find("?v=").or_else(|| url.find("&v=")) {
        &url[idx + 3..]
    } else if let Some(idx) = url.to_ascii_lowercase().find("youtu.be/") {
        &url[idx + 9..]
    } else if let Some(idx) = url.to_ascii_lowercase().find("youtube.com/embed/") {
        &url[idx + 18..]
    } else {
        return None;
    };
    let clean: String = raw
        .split(['?', '&', '#', '/'])
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

pub fn normalize_source_url(url: &str, resume_seconds: u64) -> String {
    let value = url.trim();
    if value.is_empty() {
        return String::new();
    }
    if let Some(yt_id) = get_youtube_id(value) {
        let start = if resume_seconds > 5 {
            format!("&start={resume_seconds}")
        } else {
            String::new()
        };
        return format!("https://www.youtube.com/embed/{yt_id}?autoplay=1&rel=0{start}");
    }
    let lower = value.to_ascii_lowercase();
    if lower.contains("drive.google.com") {
        if let Some(idx) = lower.find("/file/d/") {
            let rest = &value[idx + 8..];
            let id = rest.split(['/', '?', '#']).next().unwrap_or("");
            if !id.is_empty() {
                return format!("https://drive.google.com/file/d/{id}/preview");
            }
        }
        if let Some(idx) = lower.find("?id=").or_else(|| lower.find("&id=")) {
            let rest = &value[idx + 4..];
            let id = rest.split(['&', '#']).next().unwrap_or("");
            if !id.is_empty() {
                return format!("https://drive.google.com/file/d/{id}/preview");
            }
        }
    }
    if lower.contains("mega.nz/file/") {
        return value.replacen("/file/", "/embed/", 1);
    }
    value.to_string()
}

pub fn get_season_presentation(name: &str) -> SeasonPresentation {
    let full = {
        let t = name.trim();
        if t.is_empty() { "Phần phim" } else { t }
    };
    let parts: Vec<&str> = full.split('•').map(|p| p.trim()).collect();
    let raw_main = parts.first().copied().unwrap_or("Phần phim");
    let language = if parts.len() > 1 {
        parts[1..].join(" • ")
    } else {
        String::new()
    };

    let (main, year) = extract_year_from_title(raw_main);
    let main_norm = normalize_text(&main);

    let standalone_lang = language.is_empty()
        && matches!(
            main_norm.as_str(),
            "long tieng" | "vietsub" | "thuyet minh" | "phu de"
        );
    if standalone_lang {
        return SeasonPresentation {
            title: format!("Bản {main}"),
            base_title: String::new(),
            language: main,
            year,
            kind: "Bản phát".to_string(),
        };
    }

    let kind = if main_norm.starts_with("movie")
        || main_norm.contains("phim dien anh")
        || main_norm.contains("phim le")
    {
        "Phim điện ảnh"
    } else if main_norm.contains("ngoai truyen") {
        "Ngoại truyện"
    } else {
        "Phần phim"
    };

    let display_title = if main.is_empty() {
        "Phần phim".to_string()
    } else {
        main.clone()
    };

    SeasonPresentation {
        title: display_title,
        base_title: normalize_text(&main),
        language: if language.is_empty() {
            "Bản tiêu chuẩn".to_string()
        } else {
            language
        },
        year,
        kind: kind.to_string(),
    }
}

fn extract_year_from_title(input: &str) -> (String, String) {
    let bytes = input.as_bytes();
    let mut year = String::new();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' && i + 5 < bytes.len() && bytes[i + 5] == b')' {
            let slice = &input[i + 1..i + 5];
            if (slice.starts_with("19") || slice.starts_with("20"))
                && slice.chars().all(|c| c.is_ascii_digit())
            {
                if year.is_empty() {
                    year = slice.to_string();
                }
                i += 6;
                continue;
            }
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    (collapsed, year)
}

pub fn readable_episode_title(episode: Option<&Episode>, index: usize) -> String {
    let title = episode.map(|ep| ep.title.trim()).unwrap_or("");
    if title.is_empty() {
        return format!("Tập {}", index + 1);
    }
    if title.chars().all(|c| c.is_ascii_digit()) {
        return format!("Tập {title}");
    }
    if title.eq_ignore_ascii_case("full") {
        return "Bản đầy đủ".to_string();
    }
    title.to_string()
}

pub fn parse_episode_number(title: &str) -> Option<usize> {
    let trimmed = title.trim();
    if trimmed.chars().all(|c| c.is_ascii_digit()) && !trimmed.is_empty() {
        return trimmed.parse().ok();
    }
    let norm = normalize_text(trimmed);
    if let Some(rest) = norm.strip_prefix("tap") {
        let digits = rest.trim();
        if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
            return digits.parse().ok();
        }
    }
    None
}

pub fn format_playback_clock(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "--:--".to_string();
    }
    let total = seconds.floor() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

pub fn create_poster_placeholder(title: &str, is_wide: bool) -> String {
    let width: f64 = if is_wide { 960.0 } else { 640.0 };
    let height: f64 = if is_wide { 540.0 } else { 960.0 };
    let max_chars = if is_wide { 24 } else { 15 };
    let clean = title.trim();
    let label = if clean.is_empty() { "V Hub Cinema" } else { clean };

    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in label.split_whitespace() {
        let maybe = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if maybe.chars().count() > max_chars && !line.is_empty() && lines.len() < 2 {
            lines.push(line);
            line = word.to_string();
        } else {
            line = maybe;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.truncate(3);

    let size: f64 = if is_wide { 43.0 } else { 39.0 };
    let mid = height * if is_wide { 0.67 } else { 0.68 };
    let mut texts = String::new();
    let count = lines.len() as f64;
    for (idx, val) in lines.iter().enumerate() {
        let y = mid + (idx as f64 - (count - 1.0) / 2.0) * (size * 1.35);
        texts.push_str(&format!(
            "<text x=\"50%\" y=\"{y:.1}\" fill=\"#f7f8fa\" font-family=\"Arial,sans-serif\" font-weight=\"700\" font-size=\"{size:.0}\" text-anchor=\"middle\">{}</text>",
            escape_html(val)
        ));
    }

    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\
        <defs><linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop stop-color=\"#1a1d2e\"/><stop offset=\"1\" stop-color=\"#07080d\"/></linearGradient></defs>\
        <rect width=\"100%\" height=\"100%\" fill=\"url(#g)\"/>\
        <circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"#e11d48\" opacity=\".14\"/>\
        <rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{rw:.1}\" height=\"{rw:.1}\" rx=\"22\" fill=\"none\" stroke=\"#e11d48\" stroke-width=\"6\"/>\
        <path d=\"M {px1:.1} {py1:.1} L {px1:.1} {py2:.1} L {px2:.1} {pym:.1} Z\" fill=\"#f8fafc\"/>\
        {texts}\
        <text x=\"50%\" y=\"{fy:.1}\" fill=\"#94a3b8\" font-family=\"Arial,sans-serif\" font-size=\"{fs}\" text-anchor=\"middle\" letter-spacing=\"3\">V HUB CINEMA</text>\
        </svg>",
        w = width as u32,
        h = height as u32,
        cx = width * 0.76,
        cy = height * 0.2,
        r = width * 0.38,
        rx = width * 0.36,
        ry = height * 0.25,
        rw = width * 0.28,
        px1 = width * 0.466,
        px2 = width * 0.58,
        py1 = height * 0.25 + width * 0.07,
        py2 = height * 0.25 + width * 0.21,
        pym = height * 0.25 + width * 0.14,
        fy = height * 0.91,
        fs = if is_wide { 22 } else { 28 },
    );

    format!("data:image/svg+xml;charset=UTF-8,{}", percent_encode(&svg))
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 32);
    for byte in input.bytes() {
        let safe = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if safe {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn parse_episodes_text(value: &str) -> Vec<Episode> {
    let mut episodes = Vec::new();
    for (idx, line) in value.lines().enumerate() {
        let clean = line.trim();
        if clean.is_empty() {
            continue;
        }
        let url_pos = clean
            .find("https://")
            .or_else(|| clean.find("http://"));
        let Some(pos) = url_pos else { continue };
        let url_part = clean[pos..].split_whitespace().next().unwrap_or("");
        if !is_valid_url(url_part) {
            continue;
        }
        let raw_title = clean[..pos].trim_end_matches([':', '-', '–', '—', ' ']).trim();
        let title = if raw_title.is_empty() {
            format!("Tập {}", idx + 1)
        } else {
            repair_text(raw_title)
        };
        episodes.push(Episode {
            id: format!("ep-{}", episodes.len() + 1),
            title,
            video_url: url_part.to_string(),
            duration_seconds: 0,
        });
    }
    episodes
}
