use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use time::Date;

fn local_time() -> (Date, String) {
    let mut t = Default::default();
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    let day = Date::from_calendar_date(
        t.wYear as i32,
        (t.wMonth as u8).try_into().unwrap(),
        t.wDay as u8,
    )
    .unwrap();
    (
        day,
        format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond),
    )
}

fn date(s: &str) -> Option<Date> {
    let mut parts = s.split('-');
    let day = Date::from_calendar_date(
        parts.next()?.parse().ok()?,
        parts.next()?.parse::<u8>().ok()?.try_into().ok()?,
        parts.next()?.parse().ok()?,
    )
    .ok()?;
    (s == day.to_string()).then_some(day)
}

fn days(dir: &Path) -> io::Result<Vec<Date>> {
    let mut days = vec![];
    for item in fs::read_dir(dir)? {
        let item = item?;
        if item.file_type()?.is_file() {
            if let Some(d) = item
                .file_name()
                .to_str()
                .and_then(|n| n.strip_suffix(".jsonl"))
                .and_then(date)
            {
                days.push(d)
            }
        }
    }
    days.sort_unstable_by(|a, b| b.cmp(a));
    Ok(days)
}

enum Job {
    Append(Date, Value),
    Retain(u16),
    Clear(mpsc::Sender<bool>),
    Flush(mpsc::Sender<()>),
}

#[derive(Default)]
pub struct Progress {
    pub revision: u64,
    pub failed: bool,
}

#[derive(Clone)]
pub struct Log {
    dir: PathBuf,
    tx: mpsc::SyncSender<Job>,
    pub progress: Arc<Mutex<Progress>>,
}

impl Log {
    pub fn new(dir: PathBuf, mut retention: u16) -> Self {
        let (tx, rx) = mpsc::sync_channel(512);
        let log = Self {
            dir: dir.clone(),
            tx,
            progress: Default::default(),
        };
        let progress = log.progress.clone();
        std::thread::spawn(move || {
            let mut last = None;
            for job in rx {
                if let Job::Flush(done) = job {
                    let _ = done.send(());
                    continue;
                }
                let result = (|| -> io::Result<()> {
                    fs::create_dir_all(&dir)?;
                    let today = local_time().0;
                    if let Job::Retain(n) = job {
                        retention = n;
                        last = None
                    }
                    if last != Some(today) || matches!(job, Job::Clear(_)) {
                        for day in days(&dir)? {
                            if matches!(job, Job::Clear(_))
                                || (today - day).whole_days() >= i64::from(retention)
                            {
                                fs::remove_file(dir.join(format!("{day}.jsonl")))?;
                            }
                        }
                        last = Some(today);
                    }
                    if let Job::Append(day, row) = &job {
                        let mut file = fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(dir.join(format!("{day}.jsonl")))?;
                        let mut bytes = serde_json::to_vec(row)?;
                        bytes.push(b'\n');
                        file.write_all(&bytes)?;
                    }
                    Ok(())
                })();
                let mut state = progress.lock().unwrap();
                state.revision += 1;
                state.failed |= result.is_err();
                if let Job::Clear(done) = job {
                    let _ = done.send(result.is_ok());
                }
            }
        });
        log.retain(retention);
        log
    }
    pub fn retain(&self, n: u16) {
        let _ = self.tx.send(Job::Retain(n));
    }
    pub fn clear(&self) -> Result<(), String> {
        let (tx, rx) = mpsc::channel();
        if self.tx.send(Job::Clear(tx)).is_ok() && rx.recv() == Ok(true) {
            Ok(())
        } else {
            Err("Could not clear logs.".into())
        }
    }
    pub fn flush(&self) {
        let (tx, rx) = mpsc::channel();
        let _ = self.tx.send(Job::Flush(tx));
        let _ = rx.recv_timeout(Duration::from_secs(2));
    }
    pub fn append(&self, kind: &str, summary: &str, result: &str, ms: Option<u128>) {
        let (day, time) = local_time();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let row = json!({"date":day.to_string(),"time":time,"timestamp":timestamp,"kind":kind,"summary":summary,"result":result,"ms":ms});
        if self.tx.try_send(Job::Append(day, row)).is_err() {
            self.progress.lock().unwrap().failed = true
        }
    }
    pub fn read(&self, filter: Filter) -> io::Result<Vec<Value>> {
        let mut rows = vec![];
        if !self.dir.try_exists()? {
            return Ok(rows);
        }
        let mut skip = filter.page as usize * 100;
        let limit = if filter.recent { 5 } else { 101 };
        let search = filter.search.to_lowercase();
        for day in days(&self.dir)? {
            let name = day.to_string();
            if name < filter.from || (!filter.to.is_empty() && name > filter.to) {
                continue;
            }
            let mut file = fs::File::open(self.dir.join(format!("{day}.jsonl")))?;
            // Read from the tail so Home only needs the newest block.
            let mut end = file.metadata()?.len();
            let mut carry = vec![];
            while end > 0 {
                let start = end.saturating_sub(32768);
                file.seek(SeekFrom::Start(start))?;
                let mut block = vec![0; (end - start) as usize];
                file.read_exact(&mut block)?;
                block.append(&mut carry);
                let mut lines = block.rsplit(|c| *c == b'\n');
                if start > 0 {
                    carry = lines.next_back().unwrap().to_vec()
                }
                for line in lines {
                    let Ok(mut row) = serde_json::from_slice::<Value>(line) else {
                        continue;
                    };
                    // Group both older labels without rewriting daily files.
                    if row["kind"] == "DOM"
                        || (row["kind"] == "System" && row["summary"] == "Read browser page")
                    {
                        row["kind"] = json!("Browser");
                    }
                    if filter.kind != "All" && row["kind"] != filter.kind {
                        continue;
                    }
                    let Some(summary) = row["summary"].as_str() else {
                        continue;
                    };
                    if !summary.to_lowercase().contains(&search)
                        && !(search == "dom" && row["kind"] == "Browser")
                        && !row["kind"]
                            .as_str()
                            .unwrap_or_default()
                            .to_lowercase()
                            .contains(&search)
                    {
                        continue;
                    }
                    if skip > 0 {
                        skip -= 1;
                        continue;
                    }
                    rows.push(row);
                    if rows.len() == limit {
                        return Ok(rows);
                    }
                }
                end = start;
            }
        }
        Ok(rows)
    }
}

#[derive(serde::Deserialize)]
pub struct Filter {
    recent: bool,
    from: String,
    to: String,
    kind: String,
    search: String,
    page: u32,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dated_files_paging_search_and_retention() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../target")
            .join(format!(
                "mock-log-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        fs::create_dir_all(&dir).unwrap();
        let today = local_time().0;
        let old = dir.join(format!("{}.jsonl", today.previous_day().unwrap()));
        fs::write(&old, "{}").unwrap();
        let log = Log::new(dir.clone(), 1);
        log.append("System", "Read browser page", "OK", Some(10));
        log.append("DOM", "Read visible text", "OK", Some(11));
        log.append("System", "Read system info", "OK", Some(12));
        crate::summary::record(
            &log,
            &json!({"name":"dom","arguments":{"selector":"#PRIVATE","properties":["href"]}}),
            Some(&json!({"result":{"content":[{"type":"text","text":"PRIVATE"}]}})),
            Duration::from_millis(15),
            Some(windows_skydive::dom::BrowserRead {
                domain: Some("example.org".into()),
                count: Some(10),
                matches: 142,
                partial: false,
            }),
        );
        for i in 0..240 {
            log.append(
                "AX",
                &format!("Observe window {i} {}", "x".repeat(100)),
                "OK",
                Some(i),
            );
        }
        // An input without a screenshot still produces one Input row. Its text stays private.
        let input = json!({"name":"keyboard","arguments":{"monitor":2,"observe":"none","action":"type","text":"PRIVATE"}});
        crate::summary::record(
            &log,
            &input,
            Some(&json!({"result":{"content":[{"type":"text","text":"Input sent"}]}})),
            Duration::ZERO,
            None,
        );
        let params = json!({"name":"screenshot","arguments":{}});
        crate::summary::record(
            &log,
            &params,
            Some(&json!({"result":{"isError":true,"content":"PRIVATE"}})),
            Duration::ZERO,
            None,
        );
        crate::summary::record(&log, &params, None, Duration::ZERO, None);
        log.flush();
        assert!(!old.exists());
        let mut f = Filter {
            recent: true,
            from: String::new(),
            to: String::new(),
            kind: "All".into(),
            search: String::new(),
            page: 0,
        };
        let rows = log.read(f).unwrap();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0]["result"], "Unknown");
        assert_eq!(rows[1]["result"], "Failed");
        assert_eq!(rows[1]["kind"], "Capture");
        assert_eq!(rows[2]["kind"], "Input");
        assert_eq!(rows[2]["result"], "OK");
        assert_eq!(rows[2]["summary"], "Monitor 2 · Enter text");
        assert_eq!(rows[3]["kind"], "AX");
        assert!(
            !fs::read_to_string(dir.join(format!("{today}.jsonl")))
                .unwrap()
                .contains("PRIVATE")
        );
        f = Filter {
            recent: false,
            from: today.to_string(),
            to: today.to_string(),
            kind: "AX".into(),
            search: "OBSERVE".into(),
            page: 1,
        };
        let rows = log.read(f).unwrap();
        assert_eq!(rows.len(), 101);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row["ms"], 139 - i);
        }
        for (kind, search, count) in [
            ("All", "dom", 3),
            ("All", "browser", 3),
            ("Browser", "", 3),
            ("Browser", "EXAMPLE.ORG", 1),
        ] {
            let rows = log
                .read(Filter {
                    recent: false,
                    from: today.to_string(),
                    to: today.to_string(),
                    kind: kind.into(),
                    search: search.into(),
                    page: 0,
                })
                .unwrap();
            assert_eq!(rows.len(), count);
            assert_eq!(rows[0]["summary"], "example.org · 10 of 142 links");
            assert!(rows.iter().all(|row| row["kind"] == "Browser"));
        }
        log.clear().unwrap();
        assert!(days(&dir).unwrap().is_empty());
        assert!(date("2026-2-01").is_none());
    }
}
