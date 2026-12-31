//! A local language model (a GGUF file run by wsbuilder) that helps the operator read the traffic: it turns a
//! question into a search of the traffic table, ranks what to look at first and explains alerts. It only reads:
//! it never changes a rule, and what it suggests is a search or a sentence that a person decides on.
//!
//! The model runs in the panel process, on one thread at the lowest CPU priority with a short queue, so the
//! VPN (another process) and the panel keep their pace. Nothing leaves the computer: the model is a local file
//! and the context is made of totals, names and alerts, never payloads.

pub mod models;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use wsbuilder::ia_lm::GenerateOptions;
use wsbuilder::llm::{LanguageModel, LoadOptions};
use wsbuilder::timeutil::iso_utc;
use wsbuilder::{obj, Json};

use crate::capture::query;
use crate::files::{flag, home, int, items, num, packet_db, read_object, text, token, unix_now};
use crate::security;
use crate::tunnel::config;
use crate::tunnel::server::live_status;
use crate::Res;

const FIELDS: [&str; 6] = ["model", "fast", "max_context", "max_tokens", "temperature", "autoload"];
const QUEUE: usize = 4;
const KEPT_JOBS: usize = 32;
const QUESTION_LIMIT: usize = 500;

pub fn path() -> PathBuf {
    home().join("analyst.json")
}

pub fn document() -> Json {
    if path().exists() { read_object(&path()) } else { Json::object() }
}

pub fn example() -> Json {
    obj! { "model" => "/var/lib/vpn4hound/models/qwen2.5-1.5b-instruct-q8_0.gguf", "fast" => true, "max_context" => 4096, "max_tokens" => 384,
        "temperature" => 0.2, "autoload" => false }
}

/// `analyst.json`, checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// An absolute path to a `.gguf` file; empty means no model.
    pub model: PathBuf,
    /// The inexact int8 mode of wsbuilder: faster, a little less precise.
    pub fast: bool,
    pub max_context: usize,
    pub max_tokens: i64,
    pub temperature: f64,
    /// Load the model when the panel starts instead of at the first question.
    pub autoload: bool,
}

impl Settings {
    pub fn compile(document: &Json) -> Res<Settings> {
        let Json::Object(fields) = document else { return Err("analyst.json must be an object.".into()) };
        if let Some((name, _)) = fields.iter().find(|(name, _)| !FIELDS.contains(&name.as_str())) {
            return Err(format!("analyst.json has no field {name}; use {}.", FIELDS.join(", ")));
        }
        let model = PathBuf::from(text(document, "model"));
        let is_gguf = model.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("gguf"));
        if !model.as_os_str().is_empty() && (!model.is_absolute() || !is_gguf) {
            return Err("model must be the absolute path of a .gguf file.".into());
        }
        let max_context = int(document, "max_context", 4096);
        let max_tokens = int(document, "max_tokens", 384);
        let temperature = document.get("temperature").and_then(Json::as_f64).unwrap_or(0.2);
        if !(512..=32768).contains(&max_context) {
            return Err("max_context goes from 512 to 32768 tokens.".into());
        }
        if !(16..=2048).contains(&max_tokens) || max_tokens * 2 > max_context {
            return Err("max_tokens goes from 16 to 2048 and to half of max_context.".into());
        }
        if !(0.0..=2.0).contains(&temperature) {
            return Err("temperature goes from 0 to 2.".into());
        }
        Ok(Settings {
            model,
            fast: flag(document, "fast"),
            max_context: max_context as usize,
            max_tokens,
            temperature,
            autoload: flag(document, "autoload"),
        })
    }

    pub fn load() -> Res<Settings> {
        Settings::compile(&document())
    }

    fn options(&self) -> GenerateOptions {
        GenerateOptions { max_tokens: Some(self.max_tokens), temperature: Some(self.temperature), ..GenerateOptions::default() }
    }

    /// Characters of context that fit next to the prompt and the answer (about three per token).
    fn budget(&self) -> usize {
        (self.max_context.saturating_sub(self.max_tokens as usize + 700) * 3).max(1500)
    }
}

/// What answers the questions: the GGUF model, or a fake one in the tests.
pub trait Model: Send {
    fn name(&self) -> String;
    fn chat(&self, messages: &Json, options: &GenerateOptions) -> Res<String>;
}

struct Gguf {
    model: LanguageModel,
    name: String,
}

impl Model for Gguf {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn chat(&self, messages: &Json, options: &GenerateOptions) -> Res<String> {
        self.model.chat(messages, options).map_err(|error| format!("The model failed: {error}"))
    }
}

/// What the model may read for a task.
pub type Gather = Arc<dyn Fn(&Task) -> Res<Json> + Send + Sync>;

pub type Loader = Arc<dyn Fn(&Settings) -> Res<Box<dyn Model>> + Send + Sync>;

/// Opens the GGUF file with wsbuilder: the weights are memory-mapped and the chat template comes from the file.
pub fn gguf() -> Loader {
    Arc::new(|settings: &Settings| {
        let path = &settings.model;
        if path.as_os_str().is_empty() {
            return Err("No model: set model in analyst.json to a .gguf file.".into());
        }
        if !is_model_file(path) {
            return Err(format!("There is no .gguf file at {}.", path.display()));
        }
        let options = LoadOptions { max_context: Some(settings.max_context), fast: Some(settings.fast), ..LoadOptions::default() };
        let model = LanguageModel::from_file(path, Some("gguf"), &options).map_err(|error| format!("Cannot load {}: {error}", path.display()))?;
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        Ok(Box::new(Gguf { model, name }) as Box<dyn Model>)
    })
}

// ------------------------------------------------------------------ tasks

/// One question for the model.
#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    /// A question in words, to a search of the traffic table.
    Search { question: String },
    /// A question answered from the totals and alerts of the last minutes.
    Ask { question: String, minutes: i64 },
    /// What to look at first in the last minutes.
    Triage { minutes: i64 },
    /// What an alert means and what to check.
    Explain { alert: String },
}

impl Task {
    pub fn parse(data: &Json) -> Res<Task> {
        let question = text(data, "question").trim();
        if question.chars().count() > QUESTION_LIMIT {
            return Err(format!("A question has at most {QUESTION_LIMIT} characters."));
        }
        let minutes = int(data, "minutes", 15);
        if !(1..=1440).contains(&minutes) {
            return Err("minutes goes from 1 to 1440.".into());
        }
        let needs = |what: &str| Err(format!("This task needs {what}."));
        match text(data, "task") {
            "search" | "ask" if question.is_empty() => needs("a question"),
            "search" => Ok(Task::Search { question: question.into() }),
            "ask" => Ok(Task::Ask { question: question.into(), minutes }),
            "triage" => Ok(Task::Triage { minutes }),
            "explain" if text(data, "alert").is_empty() => needs("the id of an alert"),
            "explain" => Ok(Task::Explain { alert: text(data, "alert").into() }),
            _ => Err("task is search, ask, triage or explain.".into()),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Task::Search { .. } => "search",
            Task::Ask { .. } => "ask",
            Task::Triage { .. } => "triage",
            Task::Explain { .. } => "explain",
        }
    }

    fn describe(&self) -> Json {
        match self {
            Task::Search { question } => obj! { "task" => "search", "question" => question.as_str() },
            Task::Ask { question, minutes } => obj! { "task" => "ask", "question" => question.as_str(), "minutes" => *minutes },
            Task::Triage { minutes } => obj! { "task" => "triage", "minutes" => *minutes },
            Task::Explain { alert } => obj! { "task" => "explain", "alert" => alert.as_str() },
        }
    }
}

const GRAMMAR: &str = "\
Search grammar of the traffic table (terms separated by spaces; every term must match):
  proto:dns  proto:tls  proto:tcp  proto:udp  proto:icmp  proto:http   (several: proto:tcp,udp)
  ip:10.77.0.2 (either side)  src:10.77.0.2  dst:93.184.216.34
  port:443   host:example.com (names from DNS, TLS SNI or HTTP Host)
  size:>500  size:100-500 (bytes of a packet)   last:15m  last:2h  last:1d
  state:failed|opened|encrypted|decrypted (TLS)   status:404  status:>=400  status:5xx (HTTP)
  in:packets  in:flows  in:mitm  in:http  in:all (where to search; default packets)
  -proto:dns  -ip:...  -port:...  -host:...  exclude;  plain words match the summary;  -word excludes it.";

const SEARCH_PROMPT: &str = "You write one search for the traffic table of Vpn4Hound, a VPN that records the packets of its devices. \
Use the device list to turn names into addresses. Answer with JSON only, no other text: {\"query\": \"...\", \"why\": \"one short sentence\"}.
Examples:
  question: DNS of the phone in the last hour -> {\"query\": \"proto:dns ip:10.77.0.2 last:1h\", \"why\": \"DNS packets of phone (10.77.0.2)\"}
  question: big uploads not to google -> {\"query\": \"size:>1200 -host:google last:1h\", \"why\": \"large packets to other names\"}";

const ASK_PROMPT: &str = "You help an operator read the traffic of a VPN. Answer the question only from the JSON context (devices, \
traffic totals of the window, alerts and held devices). If the context does not tell, say so and give a search that would. \
Never invent devices, addresses or names. Answer with JSON only: {\"answer\": \"at most 120 words\", \"query\": \"a search, or empty\"}.";

const TRIAGE_PROMPT: &str = "You are a network security analyst helping a person triage a VPN. From the JSON context (devices, traffic \
totals of the window, alerts and held devices), rank what deserves a look first. Only use facts of the context; never invent devices \
or addresses; quiet traffic is fine to report as quiet. Answer with JSON only: {\"summary\": \"two sentences\", \"findings\": [{\"title\": \
\"...\", \"severity\": \"info|low|medium|high\", \"device\": \"name or address\", \"why\": \"the facts\", \"query\": \"a search\"}], \
\"next\": [\"what the person should check next\"]}. At most 5 findings.";

const EXPLAIN_PROMPT: &str = "You explain an alert of the Vpn4Hound VPN to its operator in plain words. Use the alert and the traffic \
totals around it. Answer with JSON only: {\"explanation\": \"what it means, at most 100 words\", \"benign\": [\"harmless causes\"], \
\"risky\": [\"dangerous causes\"], \"check\": [\"what to check\"], \"query\": \"a search for the traffic of the alert\"}.";

/// Runs `task` with `model`; `context` comes from [`context`] in the panel and from a test in the tests.
fn answer(model: &dyn Model, settings: &Settings, task: &Task, context: Json) -> Res<Json> {
    let started = Instant::now();
    let (prompt, question) = match task {
        Task::Search { question } => (format!("{SEARCH_PROMPT}\n{GRAMMAR}"), question.clone()),
        Task::Ask { question, .. } => (format!("{ASK_PROMPT}\n{GRAMMAR}"), question.clone()),
        Task::Triage { .. } => (format!("{TRIAGE_PROMPT}\n{GRAMMAR}"), "What should I look at first?".into()),
        Task::Explain { .. } => (format!("{EXPLAIN_PROMPT}\n{GRAMMAR}"), "Explain this alert.".into()),
    };
    let user = format!("Context:\n{}\n\nQuestion: {question}", fit(context.clone(), settings.budget()));
    let messages = Json::Array(vec![obj! { "role" => "system", "content" => prompt }, obj! { "role" => "user", "content" => user }]);
    let reply = model.chat(&messages, &settings.options())?;
    let parsed = first_object(&reply);
    let said = |name: &str| parsed.as_ref().map(|parsed| clip(text(parsed, name), 1200)).unwrap_or_default();
    let mut result = match task {
        Task::Search { .. } => {
            let raw = if parsed.is_some() { said("query") } else { reply.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("").to_string() };
            let mut result = search(&raw);
            result.set("why", said("why"));
            result
        }
        Task::Ask { .. } => {
            let mut result = obj! { "answer" => if parsed.is_some() { said("answer") } else { clip(&reply, 1200) } };
            result.set("search", search(&said("query")));
            result
        }
        Task::Triage { .. } => {
            let findings = parsed.as_ref().map(|parsed| items(parsed, "findings").iter().take(5).map(finding).collect()).unwrap_or_default();
            obj! {
                "summary" => if parsed.is_some() { said("summary") } else { clip(&reply, 1200) },
                "findings" => Json::Array(findings),
                "next" => lines(parsed.as_ref(), "next"),
                "leads" => context.get("leads").cloned().unwrap_or_else(Json::array),
            }
        }
        Task::Explain { .. } => {
            let mut result = obj! {
                "explanation" => if parsed.is_some() { said("explanation") } else { clip(&reply, 1200) },
                "benign" => lines(parsed.as_ref(), "benign"), "risky" => lines(parsed.as_ref(), "risky"), "check" => lines(parsed.as_ref(), "check"),
                "alert" => context.get("alert").cloned(),
            };
            result.set("search", search(&said("query")));
            result
        }
    };
    result.set("model", model.name()).set("seconds", (started.elapsed().as_secs_f64() * 10.0).round() / 10.0).set("structured", parsed.is_some());
    Ok(result)
}

fn finding(item: &Json) -> Json {
    let severity = text(item, "severity").to_lowercase();
    obj! {
        "title" => clip(text(item, "title"), 160), "device" => clip(text(item, "device"), 64), "why" => clip(text(item, "why"), 400),
        "severity" => if ["low", "medium", "high"].contains(&severity.as_str()) { severity } else { "info".into() },
        "search" => search(text(item, "query")),
    }
}

fn lines(parsed: Option<&Json>, name: &str) -> Json {
    let found = parsed.map(|parsed| items(parsed, name)).unwrap_or_default();
    Json::Array(found.iter().filter_map(Json::as_str).filter(|line| !line.trim().is_empty()).take(6).map(|line| Json::from(clip(line, 300))).collect())
}

fn clip(value: &str, limit: usize) -> String {
    value.trim().chars().take(limit).collect()
}

/// The first JSON object in a reply, which small models wrap in words or ``` fences.
fn first_object(reply: &str) -> Option<Json> {
    let start = reply.find('{')?;
    let mut depth = 0usize;
    let mut in_text = false;
    let mut escaped = false;
    for (at, letter) in reply[start..].char_indices() {
        match letter {
            _ if escaped => escaped = false,
            '\\' if in_text => escaped = true,
            '"' => in_text = !in_text,
            '{' if !in_text => depth += 1,
            '}' if !in_text => {
                depth -= 1;
                if depth == 0 {
                    return Json::parse(&reply[start..=start + at]).ok().filter(|found| matches!(found, Json::Object(_)));
                }
            }
            _ => {}
        }
    }
    None
}

// --------------------------------------------------------------- searches

const SOURCES: [&str; 5] = ["all", "packets", "mitm", "flows", "http"];

fn is_word(value: &str, extra: &str) -> bool {
    !value.is_empty() && value.len() <= 64 && value.chars().all(|letter| letter.is_ascii_alphanumeric() || extra.contains(letter))
}

/// Whether `key:value` is a term the traffic view understands (the rules of `parseQuery` in the viewer).
fn is_term(key: &str, value: &str, negated: bool) -> bool {
    let number = |value: &str| !value.is_empty() && value.len() <= 6 && value.bytes().all(|byte| byte.is_ascii_digit());
    let fits = match key {
        "proto" | "protocol" => is_word(value, ","),
        "ip" | "src" | "dst" => is_word(value, ".:/*") && value.chars().all(|letter| letter.is_ascii_hexdigit() || ".:/*".contains(letter)),
        "port" => value.split([',', '-']).all(|port| number(port) && port.parse::<u32>().is_ok_and(|port| port <= 65535)),
        "host" | "domain" => is_word(value, ".-_*"),
        "status" => {
            let value = value.to_lowercase();
            let digits = value.trim_start_matches(['>', '<', '=']);
            value == "error" || (value.len() == 3 && value.ends_with("xx") && value.as_bytes()[0].is_ascii_digit()) || (digits.len() == 3 && number(digits))
        }
        "state" => ["all", "opened", "failed", "encrypted", "decrypted", "success"].contains(&value),
        "last" | "since" => value.len() >= 2 && number(&value[..value.len() - 1]) && value.ends_with(['m', 'h', 'd']),
        "size" => {
            let bound = value.trim_start_matches(['>', '<', '=']);
            match bound.split_once('-') {
                Some((low, high)) => bound.len() == value.len() && number(low) && number(high),
                None => number(bound),
            }
        }
        "in" => SOURCES.contains(&value),
        _ => false,
    };
    fits && (!negated || ["proto", "protocol", "ip", "port", "host", "domain", "status"].contains(&key))
}

/// A search the model wrote, kept only with the terms the traffic view accepts; the rest is reported as dropped.
pub fn search(raw: &str) -> Json {
    let (mut kept, mut dropped, mut source) = (Vec::new(), Vec::new(), "packets".to_string());
    let cleaned = raw.replace(['`', '"', '\''], " ");
    for term in cleaned.split_whitespace().take(24).map(|term| term.trim_end_matches([';', ',', '.'])).filter(|term| !term.is_empty()) {
        let (negated, bare) = term.strip_prefix('-').map_or((false, term), |rest| (true, rest));
        let fits = match bare.split_once(':') {
            Some((key, value)) if key.chars().all(|letter| letter.is_ascii_alphabetic()) => {
                let key = key.to_lowercase();
                let value = if matches!(key.as_str(), "proto" | "protocol" | "state" | "in") { value.to_lowercase() } else { value.to_string() };
                if is_term(&key, &value, negated) {
                    if key == "in" {
                        source = value.clone();
                    }
                    Some(format!("{}{key}:{value}", if negated { "-" } else { "" }))
                } else {
                    None
                }
            }
            _ => is_word(bare, ".-_/:").then(|| term.to_string()),
        };
        match fits {
            Some(term) if kept.len() < 12 && !kept.contains(&term) => kept.push(term),
            Some(_) => {}
            None => dropped.push(Json::from(clip(term, 64))),
        }
    }
    let query = kept.into_iter().filter(|term| !term.starts_with("in:")).collect::<Vec<_>>().join(" ");
    obj! { "query" => query, "source" => source, "dropped" => Json::Array(dropped) }
}

// ---------------------------------------------------------------- context

/// Arrays halved, longest first, until the JSON fits in `budget` characters.
fn fit(mut context: Json, budget: usize) -> String {
    for _ in 0..40 {
        let dumped = context.dump();
        if dumped.len() <= budget || !halve_longest(&mut context) {
            return dumped.chars().take(budget).collect();
        }
    }
    context.dump().chars().take(budget).collect()
}

fn halve_longest(value: &mut Json) -> bool {
    /// The length of the longest array with more than one item.
    fn longest(value: &Json) -> usize {
        match value {
            Json::Array(list) if list.len() > 1 => list.len(),
            Json::Object(fields) => fields.iter().map(|(_, field)| longest(field)).max().unwrap_or(0),
            _ => 0,
        }
    }
    fn halve(value: &mut Json, length: usize) -> bool {
        match value {
            Json::Array(list) if list.len() == length => {
                list.truncate(length / 2);
                true
            }
            Json::Object(fields) => fields.iter_mut().any(|(_, field)| halve(field, length)),
            _ => false,
        }
    }
    let length = longest(value);
    length > 1 && halve(value, length)
}

/// What the model may read: devices (names and addresses), totals of the window, alerts and holds. No payloads,
/// no keys.
pub fn context(task: &Task) -> Res<Json> {
    let peers = config::list_peers().unwrap_or_default();
    let devices: Vec<Json> = peers.iter().map(|peer| obj! { "name" => text(peer, "name"), "ip" => text(peer, "ip") }).collect();
    let ip_of = |name: &str| peers.iter().find(|peer| text(peer, "name") == name).map(|peer| text(peer, "ip").to_string());
    let now = unix_now();
    let mut context = obj! { "now" => iso_utc(now), "devices" => Json::Array(devices) };
    if let Task::Search { .. } = task {
        return Ok(context);
    }
    if let Task::Explain { alert } = task {
        let found = security::recent_alerts(1000).into_iter().find(|row| text(row, "id") == alert).ok_or("There is no such alert.")?;
        let at = num(&found, "time");
        let traffic = query::overview(&packet_db(), at - 600.0);
        context.set("alert", found).set("traffic", traffic);
        return Ok(context);
    }
    let minutes = match task {
        Task::Ask { minutes, .. } | Task::Triage { minutes } => *minutes,
        _ => 15,
    };
    let since = now - minutes as f64 * 60.0;
    let alerts: Vec<Json> = security::recent_alerts(200).into_iter().filter(|row| num(row, "time") >= since).collect();
    let mut leads: Vec<Json> = Vec::new();
    for alert in alerts.iter() {
        let (peer, kind) = (text(alert, "peer"), text(alert, "kind"));
        if leads.iter().any(|lead| text(lead, "peer") == peer && text(lead, "kind") == kind) || leads.len() >= 10 {
            continue;
        }
        let address = ip_of(peer).unwrap_or_default();
        let query = if address.is_empty() { format!("last:{minutes}m") } else { format!("ip:{address} last:{minutes}m") };
        leads.push(obj! {
            "peer" => peer, "kind" => kind, "severity" => text(alert, "severity"), "title" => text(alert, "message"),
            "search" => search(&query), "alert" => text(alert, "id"),
        });
    }
    let holds = live_status().and_then(|status| status.get("security").cloned()).map(|security| obj! {
        "holds" => security.get("holds").cloned(), "bans" => security.get("bans").cloned(),
    });
    context
        .set("minutes", minutes)
        .set("traffic", query::overview(&packet_db(), since))
        .set("alerts", Json::Array(alerts.into_iter().take(40).collect()))
        .set("held", holds.unwrap_or(Json::Null))
        .set("leads", Json::Array(leads));
    Ok(context)
}

// ----------------------------------------------------------------- worker

enum Work {
    Load,
    Unload,
    Run(String, Task),
}

#[derive(Default)]
struct State {
    loaded: Option<String>,
    loading: bool,
    running: Option<String>,
    error: Option<String>,
    queued: usize,
    jobs: Vec<Json>,
}

/// The analyst of the panel: one worker thread, started at the first use.
pub struct Analyst {
    loader: Loader,
    context: Gather,
    state: Arc<Mutex<State>>,
    sender: Mutex<Option<SyncSender<Work>>>,
}

impl Analyst {
    pub fn new(loader: Loader) -> Analyst {
        Analyst::with_context(loader, Arc::new(context))
    }

    pub fn with_context(loader: Loader, context: Gather) -> Analyst {
        Analyst { loader, context, state: Arc::default(), sender: Mutex::default() }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn send(&self, work: Work) -> Res<()> {
        let mut sender = self.sender.lock().unwrap_or_else(PoisonError::into_inner);
        let sender = sender.get_or_insert_with(|| {
            let (sender, receiver) = sync_channel(QUEUE);
            let (loader, context, state) = (self.loader.clone(), self.context.clone(), self.state.clone());
            std::thread::Builder::new()
                .name("analyst".into())
                .spawn(move || worker(receiver, loader, context, state))
                .expect("cannot start the analyst thread");
            sender
        });
        match sender.try_send(work) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err("The analyst is busy: wait for the questions in the queue.".into()),
            Err(TrySendError::Disconnected(_)) => Err("The analyst stopped; restart the panel.".into()),
        }
    }

    /// Loads the model now when `analyst.json` asks for it.
    pub fn autoload(&self) {
        if Settings::load().is_ok_and(|settings| settings.autoload && !settings.model.as_os_str().is_empty()) {
            let _ = self.load();
        }
    }

    pub fn load(&self) -> Res<Json> {
        let settings = Settings::load()?;
        if settings.model.as_os_str().is_empty() {
            return Err("Set model in analyst.json to the path of a .gguf file first.".into());
        }
        self.state().loading = true;
        self.send(Work::Load).inspect_err(|_| self.state().loading = false)?;
        Ok(self.status())
    }

    pub fn unload(&self) -> Res<Json> {
        self.send(Work::Unload)?;
        Ok(self.status())
    }

    /// Queues `task`; the answer comes in [`Analyst::job`].
    pub fn ask(&self, task: Task, by: &str) -> Res<Json> {
        let settings = Settings::load()?;
        if settings.model.as_os_str().is_empty() {
            return Err("No model: set model in analyst.json to the path of a .gguf file.".into());
        }
        let id = token(6);
        let mut job = obj! { "id" => id.as_str(), "state" => "queued", "created" => unix_now(), "by" => by, "input" => task.describe() };
        {
            let mut state = self.state();
            if state.queued >= QUEUE {
                return Err("The analyst is busy: wait for the questions in the queue.".into());
            }
            state.queued += 1;
            state.jobs.push(job.clone());
            let excess = state.jobs.len().saturating_sub(KEPT_JOBS);
            state.jobs.drain(..excess);
        }
        if let Err(error) = self.send(Work::Run(id.clone(), task)) {
            let mut state = self.state();
            state.queued -= 1;
            state.jobs.retain(|job| text(job, "id") != id);
            return Err(error);
        }
        job.set("position", self.state().queued as i64);
        Ok(job)
    }

    pub fn job(&self, id: &str) -> Option<Json> {
        self.state().jobs.iter().find(|job| text(job, "id") == id).cloned()
    }

    /// The questions of this panel, newest first, without their answers.
    pub fn jobs(&self) -> Json {
        let state = self.state();
        Json::Array(state.jobs.iter().rev().map(|job| {
            let mut short = job.clone();
            if let Json::Object(fields) = &mut short {
                fields.retain(|(name, _)| name != "result");
            }
            short
        }).collect())
    }

    pub fn status(&self) -> Json {
        let settings = Settings::load();
        let state = self.state();
        let model = settings.as_ref().map(|settings| settings.model.clone()).unwrap_or_default();
        let size = std::fs::metadata(&model).ok().filter(|meta| meta.is_file()).map(|meta| meta.len() as f64 / 1_048_576.0);
        obj! {
            "configured" => !model.as_os_str().is_empty(), "model" => model.to_string_lossy().into_owned(), "exists" => size.is_some(),
            "sizeMb" => size.map(|size| size.round() as i64), "loaded" => state.loaded.clone(), "loading" => state.loading,
            "running" => state.running.is_some(), "queued" => state.queued as i64, "error" => state.error.clone(),
            "settingsError" => settings.err(),
        }
    }
}

/// Runs at the lowest CPU priority: the panel and the VPN go first.
fn lower_priority() {
    // SAFETY: setpriority on this thread's id only changes its niceness.
    unsafe {
        let thread = libc::syscall(libc::SYS_gettid) as libc::id_t;
        libc::setpriority(libc::PRIO_PROCESS, thread, 19);
    }
}

fn worker(receiver: Receiver<Work>, loader: Loader, context: Gather, state: Arc<Mutex<State>>) {
    lower_priority();
    let lock = || state.lock().unwrap_or_else(PoisonError::into_inner);
    let mut model: Option<(Box<dyn Model>, Settings)> = None;
    let open = |model: &mut Option<(Box<dyn Model>, Settings)>| -> Res<()> {
        let settings = Settings::load()?;
        if model.as_ref().is_some_and(|(_, loaded)| *loaded == settings) {
            return Ok(());
        }
        *model = None;
        lock().loading = true;
        let opened = loader(&settings);
        let mut state = lock();
        state.loading = false;
        match opened {
            Ok(opened) => {
                state.loaded = Some(opened.name());
                state.error = None;
                *model = Some((opened, settings));
                Ok(())
            }
            Err(error) => {
                state.loaded = None;
                state.error = Some(error.clone());
                Err(error)
            }
        }
    };
    for work in receiver {
        match work {
            Work::Load => _ = open(&mut model),
            Work::Unload => {
                model = None;
                let mut state = lock();
                (state.loaded, state.error) = (None, None);
            }
            Work::Run(id, task) => {
                let started = unix_now();
                {
                    let mut state = lock();
                    state.running = Some(id.clone());
                    update(&mut state, &id, |job| _ = job.set("state", "running").set("started", started));
                }
                let result = open(&mut model).and_then(|()| {
                    let (model, settings) = model.as_ref().ok_or("No model is loaded.")?;
                    answer(model.as_ref(), settings, &task, context(&task)?)
                });
                let mut state = lock();
                state.running = None;
                state.queued = state.queued.saturating_sub(1);
                update(&mut state, &id, |job| {
                    job.set("finished", unix_now());
                    match result {
                        Ok(result) => _ = job.set("state", "done").set("result", result),
                        Err(error) => _ = job.set("state", "failed").set("error", error),
                    }
                });
            }
        }
    }
}

fn update(state: &mut State, id: &str, change: impl FnOnce(&mut Json)) {
    if let Some(job) = state.jobs.iter_mut().find(|job| text(job, "id") == id) {
        change(job);
    }
}

/// For the command line: loads the model in this process, answers once and returns.
pub fn ask_now(task: &Task, loader: &Loader) -> Res<Json> {
    lower_priority();
    let settings = Settings::load()?;
    let model = loader(&settings)?;
    answer(model.as_ref(), &settings, task, context(task)?)
}

pub fn is_model_file(path: &Path) -> bool {
    path.is_file() && path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("gguf"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::write_json;
    use crate::testkit::Sandbox;
    use std::time::Duration;

    struct Fake(&'static str);

    impl Model for Fake {
        fn name(&self) -> String {
            "fake.gguf".into()
        }

        fn chat(&self, messages: &Json, _: &GenerateOptions) -> Res<String> {
            assert_eq!(messages.as_array().map(Vec::len), Some(2));
            Ok(self.0.to_string())
        }
    }

    fn fake(reply: &'static str) -> Loader {
        Arc::new(move |_: &Settings| Ok(Box::new(Fake(reply)) as Box<dyn Model>))
    }

    #[test]
    fn settings_need_an_absolute_gguf_and_sane_sizes() {
        assert_eq!(Settings::compile(&Json::object()).unwrap().max_context, 4096);
        assert!(Settings::compile(&example()).is_ok());
        for bad in [
            r#"{"model": "model.gguf"}"#, r#"{"model": "/models/model.bin"}"#, r#"{"max_context": 100}"#, r#"{"max_tokens": 4000}"#,
            r#"{"temperature": 5}"#, r#"{"url": "https://example.com"}"#, "[]",
        ] {
            assert!(Settings::compile(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
    }

    #[test]
    fn searches_keep_only_terms_the_traffic_view_understands() {
        let found = search("`proto:DNS ip:10.77.0.2 last:1h host:evil.example size:>500 status:5xx -host:google in:flows`");
        assert_eq!(text(&found, "query"), "proto:dns ip:10.77.0.2 last:1h host:evil.example size:>500 status:5xx -host:google");
        assert_eq!(text(&found, "source"), "flows");
        let found = search("ip:10.77.0.2;rm port:99999999 last:forever -src:1.2.3.4 size:1-2-3 tunnel state:weird $(id) port:443");
        assert_eq!(text(&found, "query"), "tunnel port:443");
        assert_eq!(items(&found, "dropped").len(), 7);
        assert_eq!(text(&search(""), "query"), "");
    }

    #[test]
    fn replies_are_read_even_when_the_model_adds_words() {
        assert_eq!(text(&first_object("Sure! ```json\n{\"query\": \"a {b} \\\"c\\\"\"}\n``` done").unwrap(), "query"), "a {b} \"c\"");
        assert!(first_object("no json").is_none());
        assert!(first_object("{\"open\": ").is_none());
    }

    #[test]
    fn the_context_fits_the_budget() {
        let rows = Json::Array((0..500).map(|n| obj! { "ip" => format!("10.0.0.{n}"), "packets" => n }).collect());
        let fitted = fit(obj! { "traffic" => obj! { "destinations" => rows }, "devices" => Json::array() }, 2000);
        assert!(fitted.len() <= 2000);
        assert!(Json::parse(&fitted).is_ok(), "{fitted}");
    }

    #[test]
    fn tasks_are_checked() {
        assert_eq!(Task::parse(&obj! { "task" => "triage" }).unwrap(), Task::Triage { minutes: 15 });
        for bad in [obj! { "task" => "search" }, obj! { "task" => "drop" }, obj! { "task" => "triage", "minutes" => 0 }, obj! { "task" => "explain" },
            obj! { "task" => "ask", "question" => "x".repeat(501) }] {
            assert!(Task::parse(&bad).is_err());
        }
    }

    #[test]
    fn the_answer_is_structured_and_searches_are_safe() {
        let settings = Settings::compile(&Json::object()).unwrap();
        let reply = r#"Here: {"summary": "phone scans", "findings": [{"title": "Scan", "severity": "critical", "device": "phone", "why": "120 ports",
            "query": "ip:10.77.0.2 last:15m; drop table"}], "next": ["check the phone", 3]}"#;
        let context = obj! { "leads" => Json::Array(vec![obj! { "peer" => "phone" }]) };
        let result = answer(&Fake(Box::leak(reply.to_string().into_boxed_str())), &settings, &Task::Triage { minutes: 15 }, context).unwrap();
        let finding = &items(&result, "findings")[0];
        assert_eq!(text(finding, "severity"), "info");
        assert_eq!(text(finding.get("search").unwrap(), "query"), "ip:10.77.0.2 last:15m drop table");
        assert_eq!(items(&result, "next").len(), 1);
        assert_eq!(items(&result, "leads").len(), 1);
        assert!(flag(&result, "structured"));
        let plain = answer(&Fake("proto:dns last:1h\nbecause"), &settings, &Task::Search { question: "dns".into() }, Json::object()).unwrap();
        assert_eq!(text(&plain, "query"), "proto:dns last:1h");
    }

    #[test]
    fn questions_run_in_the_background_and_keep_their_answer() {
        let _sandbox = Sandbox::new();
        let analyst = Analyst::with_context(fake(r#"{"query": "proto:tls host:example.com", "why": "TLS"}"#), Arc::new(|_: &Task| Ok(Json::object())));
        assert!(analyst.ask(Task::Search { question: "tls".into() }, "admin").is_err(), "no model in analyst.json");
        write_json(&path(), &obj! { "model" => "/models/fake.gguf" }).unwrap();
        let job = analyst.ask(Task::Search { question: "tls to example".into() }, "admin").unwrap();
        let id = text(&job, "id").to_string();
        let mut done = Json::Null;
        for _ in 0..200 {
            done = analyst.job(&id).unwrap();
            if text(&done, "state") == "done" {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(text(done.get("result").unwrap(), "query"), "proto:tls host:example.com", "{}", done.dump());
        assert_eq!(text(&analyst.status(), "loaded"), "fake.gguf");
        assert!(analyst.jobs().as_array().unwrap()[0].get("result").is_none());
        analyst.unload().unwrap();
    }
}
