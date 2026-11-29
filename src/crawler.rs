//! Multi-engine Web Crawler for RustLab End-to-End Workflows:
//! 1. Built-in Native (curl + pure-Rust HTML article / HTML table / JSON API extractor)
//! 2. Trafilatura (open-source Python library bridge)
//! 3. Crawl4AI (open-source Python library bridge)

use crate::dataframe::DataFrame;
use crate::loader::load_json_content;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlRequest { pub urls: Vec<String>, pub engine: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlEngineStatus { pub native_curl: bool, pub python_cmd: Option<String>, pub trafilatura: bool, pub crawl4ai: bool }

fn make_cmd(prog: &str) -> Command {
    #[cfg(target_os = "windows")]
    { use std::os::windows::process::CommandExt; let mut c = Command::new(prog); c.creation_flags(0x08000000); return c; }
    #[cfg(not(target_os = "windows"))]
    Command::new(prog)
}

fn find_python() -> Option<String> {
    ["python", "python3", "py"].into_iter().find(|b| make_cmd(b).arg("--version").output().map(|o| o.status.success()).unwrap_or(false)).map(String::from)
}

pub fn check_crawl_engines() -> CrawlEngineStatus {
    let native_curl = make_cmd("curl").arg("--version").output().map(|o| o.status.success()).unwrap_or(false);
    let python_cmd = find_python();
    let has_py_mod = |m: &str| -> bool {
        python_cmd.as_deref().map(|py| {
            make_cmd(py).args(["-c", &format!("import {}", m)]).output().map(|o| o.status.success()).unwrap_or(false)
        }).unwrap_or(false)
    };
    CrawlEngineStatus { native_curl, trafilatura: has_py_mod("trafilatura"), crawl4ai: has_py_mod("crawl4ai"), python_cmd }
}

fn fetch_url_curl(url: &str) -> Result<String, String> {
    let out = make_cmd("curl")
        .args(["-sSL", "--max-time", "25", "-A", "Mozilla/5.0 (compatible; RustLabCrawler/1.0)", url])
        .output().map_err(|e| format!("Gagal menjalankan curl: {}", e))?;
    if !out.status.success() {
        return Err(format!("HTTP fetch gagal untuk '{}': {}", url, String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn clean_html_article(html: &str) -> (String, String, usize) {
    let re_title = Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap();
    let title = re_title.captures(html).and_then(|c| c.get(1))
        .map(|m| decode_entities(m.as_str()).split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    let re_links = Regex::new(r"(?i)<a\s[^>]*href=").unwrap();
    let links = re_links.find_iter(html).count();
    let re_noise = Regex::new(r"(?is)<(script|style|noscript|svg|nav|footer|header)[^>]*>.*?</(script|style|noscript|svg|nav|footer|header)>").unwrap();
    let no_noise = re_noise.replace_all(html, " ");
    let re_tags = Regex::new(r"(?is)<[^>]+>").unwrap();
    let raw = decode_entities(&re_tags.replace_all(&no_noise, " "));
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    (title, clean, links)
}

pub fn extract_html_table_df(html: &str, source_name: &str) -> Result<DataFrame, String> {
    let re_tbl = Regex::new(r"(?is)<table[^>]*>(.*?)</table>").unwrap();
    let re_tr = Regex::new(r"(?is)<tr[^>]*>(.*?)</tr>").unwrap();
    let re_cell = Regex::new(r"(?is)<t[hd][^>]*>(.*?)</t[hd]>").unwrap();
    let re_tags = Regex::new(r"(?is)<[^>]+>").unwrap();
    let mut best_rows: Vec<Vec<String>> = Vec::new();
    for cap in re_tbl.captures_iter(html) {
        let mut t_rows = Vec::new();
        for tr in re_tr.captures_iter(&cap[1]) {
            let cells: Vec<String> = re_cell.captures_iter(&tr[1])
                .map(|c| decode_entities(&re_tags.replace_all(&c[1], " ")).split_whitespace().collect::<Vec<_>>().join(" "))
                .collect();
            if !cells.is_empty() { t_rows.push(cells); }
        }
        if t_rows.len() > best_rows.len() { best_rows = t_rows; }
    }
    if best_rows.len() < 2 { return Err("Tidak ditemukan tabel HTML (<table>) yang valid pada halaman ini.".into()); }
    let n_cols = best_rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let headers: Vec<String> = (0..n_cols).map(|i| best_rows[0].get(i).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| format!("col_{}", i + 1))).collect();
    let raw_rows: Vec<Vec<String>> = best_rows.into_iter().skip(1).collect();
    Ok(DataFrame::from_raw(source_name.into(), None, "CRAWL".into(), html.len() as u64, vec![], None, true, None, headers, raw_rows))
}

fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'")
}

fn run_python_crawler(engine: &str, urls: &[String]) -> Result<Vec<(String, String, String, usize)>, String> {
    let py = find_python().ok_or_else(|| "Python tidak ditemukan di PATH. Gunakan 'Built-in Native Crawler' atau pasang Python.".to_string())?;
    let script = if engine == "trafilatura" {
        r#"import sys, json
try: import trafilatura
except ImportError: sys.stderr.write("Library Python 'trafilatura' belum terpasang. Jalankan: pip install trafilatura"); sys.exit(2)
out = []
for u in sys.argv[1:]:
    dl = trafilatura.fetch_url(u)
    raw = trafilatura.extract(dl, output_format="json", with_metadata=True) if dl else None
    d = json.loads(raw) if raw else {}
    txt = d.get("text") or ""
    out.append({"url": u, "title": d.get("title") or "", "text": txt, "words": len(txt.split())})
print(json.dumps(out))"#
    } else {
        r#"import sys, json, asyncio
try: from crawl4ai import AsyncWebCrawler
except ImportError: sys.stderr.write("Library Python 'crawl4ai' belum terpasang. Jalankan: pip install crawl4ai"); sys.exit(2)
async def main():
    out = []
    async with AsyncWebCrawler() as crawler:
        for u in sys.argv[1:]:
            res = await crawler.arun(url=u)
            txt = (getattr(res, "markdown", None) or "")
            out.append({"url": u, "title": (res.metadata or {}).get("title", "") if getattr(res, "metadata", None) else "", "text": str(txt)[:20000], "words": len(str(txt).split())})
    print(json.dumps(out))
asyncio.run(main())"#
    };
    let mut cmd = make_cmd(&py);
    cmd.args(["-c", script]);
    for u in urls { cmd.arg(u); }
    let out = cmd.output().map_err(|e| format!("Gagal menjalankan {}: {}", engine, e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let arr: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("Output {} tidak valid JSON: {}", engine, e))?;
    Ok(arr.into_iter().map(|v| (
        v["url"].as_str().unwrap_or("").to_string(),
        v["title"].as_str().unwrap_or("").to_string(),
        v["text"].as_str().unwrap_or("").to_string(),
        v["words"].as_u64().unwrap_or(0) as usize,
    )).collect())
}

pub fn run_crawl_to_dataframe(req: &CrawlRequest) -> Result<(DataFrame, String), String> {
    let urls: Vec<String> = req.urls.iter().map(|u| u.trim().to_string()).filter(|u| u.starts_with("http://") || u.starts_with("https://")).collect();
    if urls.is_empty() { return Err("Masukkan minimal 1 URL valid (diawali http:// atau https://).".into()); }
    match req.engine.as_str() {
        "native_json" => {
            let body = fetch_url_curl(&urls[0])?;
            let df = load_json_content(&body, format!("crawl_api.json"), None, "JSON".into())?;
            let msg = format!("JSON API berhasil diambil dari {} ({} baris × {} kolom).", urls[0], df.rows.len(), df.headers.len());
            Ok((df, msg))
        }
        "native_table" => {
            let html = fetch_url_curl(&urls[0])?;
            let df = extract_html_table_df(&html, "crawled_table.html")?;
            let msg = format!("Tabel HTML diekstrak dari {} ({} baris × {} kolom).", urls[0], df.rows.len(), df.headers.len());
            Ok((df, msg))
        }
        "trafilatura" | "crawl4ai" => {
            let items = run_python_crawler(&req.engine, &urls)?;
            let headers = vec!["url".into(), "title".into(), "clean_text".into(), "word_count".into(), "engine".into()];
            let rows: Vec<Vec<String>> = items.into_iter().map(|(u, t, txt, w)| vec![u, t, txt, w.to_string(), req.engine.clone()]).collect();
            let rc = rows.len();
            let df = DataFrame::from_raw(format!("crawl_{}.csv", req.engine), None, "CRAWL".into(), 0, vec![], None, true, None, headers, rows);
            Ok((df, format!("{} berhasil crawl {} URL.", req.engine, rc)))
        }
        _ => {
            let headers = vec!["url".into(), "title".into(), "clean_text".into(), "word_count".into(), "links_count".into(), "status".into()];
            let mut rows: Vec<Vec<String>> = Vec::new();
            for u in &urls {
                match fetch_url_curl(u) {
                    Ok(html) => {
                        let (title, clean, links) = clean_html_article(&html);
                        let wc = clean.split_whitespace().count();
                        let snippet: String = clean.chars().take(12000).collect();
                        rows.push(vec![u.clone(), title, snippet, wc.to_string(), links.to_string(), "OK".into()]);
                    }
                    Err(e) => rows.push(vec![u.clone(), String::new(), e, "0".into(), "0".into(), "ERROR".into()]),
                }
            }
            let rc = rows.len();
            let df = DataFrame::from_raw("crawled_web.csv".into(), None, "CRAWL".into(), 0, vec![], None, true, None, headers, rows);
            Ok((df, format!("Built-in Native Crawler selesai memproses {} URL.", rc)))
        }
    }
}
