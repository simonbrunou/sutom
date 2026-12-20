//! Chromium DevTools transport. Each scenario gets a clean browser profile.
//! Calls run sequentially so only one response is ever outstanding.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::net::{Ipv4Addr, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use std::{env, fs, thread};
use tempfile::TempDir;
use tungstenite::{Message, WebSocket};

const LIMIT: Duration = Duration::from_secs(20);

fn url() -> &'static str {
    static URL: OnceLock<String> = OnceLock::new();
    URL.get_or_init(|| {
        if let Ok(value) = env::var("SUTOM_TEST_PORT") {
            let port: std::num::NonZeroU16 = value.parse().expect("invalid SUTOM_TEST_PORT");
            return format!("http://127.0.0.1:{port}/");
        }
        let server = crate::Preview::new().unwrap();
        let url = server.url();
        thread::spawn(move || server.serve());
        url
    })
}

struct Chrome {
    child: Child,
    profile: TempDir,
}

impl Drop for Chrome {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Chrome {
    fn launch() -> (Self, WebSocket<TcpStream>) {
        let profile = tempfile::tempdir().unwrap();
        let log = profile.path().join("chrome.log");
        let mut command = Command::new(env::var_os("CHROME").unwrap_or_else(|| "chromium".into()));
        if env::var_os("CHROME_NO_SANDBOX").is_some() {
            command.arg("--no-sandbox");
        }
        let child = command
            .args([
                "--headless",
                "--disable-gpu",
                "--disable-dev-shm-usage",
                "--no-first-run",
                "--disable-background-networking",
                "--remote-debugging-port=0",
            ])
            .arg(format!("--user-data-dir={}", profile.path().display()))
            .arg("about:blank")
            // Browser helpers can outlive a test and hold its output pipe open.
            .stdout(Stdio::null())
            .stderr(Stdio::from(fs::File::create(&log).unwrap()))
            .spawn()
            .expect("launch Chromium, use nix develop or set CHROME");
        let mut chrome = Self { child, profile };
        let port_file = chrome.profile.path().join("DevToolsActivePort");
        let start = Instant::now();
        loop {
            if let Ok(data) = fs::read_to_string(&port_file)
                && let Some((port, path)) = data.trim().split_once('\n')
            {
                let socket =
                    TcpStream::connect((Ipv4Addr::LOCALHOST, port.parse().unwrap())).unwrap();
                socket.set_read_timeout(Some(LIMIT)).unwrap();
                socket.set_write_timeout(Some(LIMIT)).unwrap();
                let (ws, _) =
                    tungstenite::client(format!("ws://127.0.0.1:{port}{path}"), socket).unwrap();
                return (chrome, ws);
            }
            assert!(
                start.elapsed() < LIMIT && chrome.child.try_wait().unwrap().is_none(),
                "Chromium did not start: {}",
                fs::read_to_string(&log).unwrap()
            );
            thread::sleep(Duration::from_millis(20));
        }
    }
}

pub struct Page {
    _chrome: Chrome,
    socket: WebSocket<TcpStream>,
    session: Value,
    id: u64,
    budget_expired: bool,
}

impl Page {
    pub fn blank() -> Self {
        let (chrome, socket) = Chrome::launch();
        let mut page = Self {
            _chrome: chrome,
            socket,
            session: Value::Null,
            id: 0,
            budget_expired: false,
        };
        page.attach_tab();
        page
    }

    fn attach_tab(&mut self) -> Value {
        let target = self.call("Target.createTarget", json!({"url":"about:blank"}));
        self.session = self.call(
            "Target.attachToTarget",
            json!({"targetId":target["targetId"],"flatten":true}),
        )["sessionId"]
            .take();
        self.call("Page.enable", json!({}));
        self.call("Runtime.enable", json!({}));
        target
    }

    pub fn scenario() -> Self {
        let mut page = Self::blank();
        page.set_clock();
        page
    }

    /// Run a second tab with the same storage and its own controllable clock.
    pub fn in_another_tab(&mut self, play: impl FnOnce(&mut Page)) {
        let original = std::mem::take(&mut self.session);
        let target = self.attach_tab();
        self.set_clock();
        play(self);
        self.session = Value::Null;
        self.call("Target.closeTarget", target);
        self.session = original;
        self.call("Page.bringToFront", json!({}));
    }

    fn set_clock(&mut self) {
        self.call(
            "Emulation.setTimezoneOverride",
            json!({"timezoneId":"Europe/Paris"}),
        );
        self.init(
            r#"
            const RealDate = Date;
            window.now = RealDate.parse('2024-01-01T11:00:00Z');
            window.Date = class extends RealDate {
                constructor(...args) { super(...(args.length ? args : [window.now])); }
                static now() { return window.now; }
            };
        "#,
        );
    }

    pub fn call(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let mut request = json!({"method":method, "params":params, "id":self.id});
        if !self.session.is_null() {
            request["sessionId"] = self.session.clone();
        }
        self.socket
            .send(Message::text(request.to_string()))
            .unwrap();
        let start = Instant::now();
        loop {
            assert!(start.elapsed() < LIMIT, "timed out calling {method}");
            let response = self
                .socket
                .read()
                .unwrap_or_else(|e| panic!("Chromium did not answer {method} #{}, {e}", self.id));
            let msg: Value = serde_json::from_slice(&response.into_data()).unwrap();
            // The loader catches import errors, so exceptionThrown misses them.
            if msg["method"] == "Runtime.consoleAPICalled" && msg["params"]["type"] == "error" {
                let first = &msg["params"]["args"][0];
                if let Some(message) = first["description"]
                    .as_str()
                    .or_else(|| first["value"].as_str())
                {
                    eprintln!("Browser console: {message}");
                }
            }
            assert_ne!(
                msg["method"], "Runtime.exceptionThrown",
                "page error: {}",
                msg["params"]
            );
            if msg["method"] == "Emulation.virtualTimeBudgetExpired"
                && msg["sessionId"] == self.session
            {
                self.budget_expired = true;
            }
            if msg["id"] == self.id {
                assert!(msg.get("error").is_none(), "{method}: {msg}");
                return msg["result"].clone();
            }
        }
    }

    pub fn init(&mut self, code: &str) {
        self.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source":code}),
        );
    }

    pub fn open(&mut self) {
        let response = self.call("Page.navigate", json!({"url":url()}));
        assert!(
            response["errorText"].is_null(),
            "cannot open {}: {response}",
            url()
        );
        self.wait("document.querySelector('[role=gridcell]') !== null");
    }

    pub fn eval(&mut self, expression: &str) -> Value {
        let result = self.call(
            "Runtime.evaluate",
            json!({"expression":expression, "returnByValue":true, "awaitPromise":true}),
        );
        assert!(
            result.get("exceptionDetails").is_none(),
            "{expression}: {result}"
        );
        result["result"]["value"].clone()
    }

    #[track_caller]
    pub fn wait(&mut self, expression: &str) {
        let start = Instant::now();
        while self.eval(expression) != true {
            assert!(
                start.elapsed() < LIMIT,
                "waiting for {expression}. Page text: {}",
                self.eval("document.body?.innerText")
            );
            thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn png(&mut self) -> Vec<u8> {
        let shot = self.call("Page.captureScreenshot", json!({"format":"png"}));
        STANDARD.decode(shot["data"].as_str().unwrap()).unwrap()
    }

    pub fn screenshot(&mut self, name: &str) {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/browser");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{name}.png")), self.png()).unwrap();
    }

    pub fn key(&mut self, key: &str) {
        self.modified_key(key, 0);
    }

    pub fn modified_key(&mut self, key: &str, modifiers: u8) {
        let code = match key {
            "Enter" => 13,
            "Tab" => 9,
            "Escape" => 27,
            "Backspace" => 8,
            "." => 190,
            _ => key.as_bytes()[0].to_ascii_uppercase(),
        };
        for kind in ["keyDown", "keyUp"] {
            self.call(
                "Input.dispatchKeyEvent",
                json!({
                    "type":kind, "key":key, "windowsVirtualKeyCode":code, "modifiers":modifiers,
                    "text":if key=="Enter" && kind=="keyDown" {"\r"} else {""}
                }),
            );
        }
    }

    pub fn type_letters(&mut self, letters: &str) {
        for letter in letters.chars() {
            self.key(&letter.to_string());
        }
    }

    fn center(&mut self, selector: &str) -> (f64, f64) {
        self.eval(&format!("void document.querySelector({selector:?}).scrollIntoView({{block:'nearest',behavior:'instant'}})"));
        let rect = self.eval(&format!(
            "document.querySelector({selector:?}).getBoundingClientRect().toJSON()"
        ));
        let x = rect["x"].as_f64().unwrap() + rect["width"].as_f64().unwrap() / 2.;
        let y = rect["y"].as_f64().unwrap() + rect["height"].as_f64().unwrap() / 2.;
        assert!(
            rect["width"].as_f64().unwrap() > 0.,
            "hidden button {selector}"
        );
        assert_eq!(
            self.eval(&format!(
                "document.querySelector({selector:?}).contains(document.elementFromPoint({x},{y}))"
            )),
            true,
            "covered button {selector} at {rect}"
        );
        (x, y)
    }

    pub fn click(&mut self, selector: &str) {
        let (x, y) = self.center(selector);
        for kind in ["mousePressed", "mouseReleased"] {
            self.call(
                "Input.dispatchMouseEvent",
                json!({"type":kind,"button":"left","x":x,"y":y,"clickCount":1}),
            );
        }
    }

    pub fn tap(&mut self, selector: &str) {
        let (x, y) = self.center(selector);
        self.call(
            "Input.dispatchTouchEvent",
            json!({"type":"touchStart","touchPoints":[{"x":x,"y":y}]}),
        );
        self.call(
            "Input.dispatchTouchEvent",
            json!({"type":"touchEnd","touchPoints":[]}),
        );
    }

    pub fn media(&mut self, dark: bool, reduce: bool) {
        self.call("Emulation.setEmulatedMedia",json!({"features":[
            {"name":"prefers-color-scheme","value":if dark {"dark"} else {"light"}},
            {"name":"prefers-reduced-motion","value":if reduce {"reduce"} else {"no-preference"}},
        ]}));
    }

    pub fn state(&mut self) -> Value {
        self.eval("JSON.parse(localStorage['sutom-state'])")
    }

    pub fn reload(&mut self) {
        self.eval("window.wasHere = true");
        self.call("Page.reload", json!({}));
        self.wait("!window.wasHere && !!document.querySelector('[role=gridcell]')");
    }

    pub fn pause(&mut self) {
        self.call("Emulation.setVirtualTimePolicy", json!({"policy":"pause"}));
    }

    /// Let Chromium finish the response before freezing virtual time.
    /// Tests that hold the fetch themselves can use `pause` directly.
    #[track_caller]
    pub fn pause_after_dictionary(&mut self) {
        self.wait(
            r#"performance.getEntriesByType('resource').some(r =>
                r.name.endsWith('/valid-guesses.txt') &&
                r.decodedBodySize === Number(document.body.dataset.dictionaryBytes))"#,
        );
        self.pause();
    }

    pub fn advance(&mut self, ms: u32) {
        self.budget_expired = false;
        self.call(
            "Emulation.setVirtualTimePolicy",
            json!({"policy":"advance","budget":ms}),
        );
        let start = Instant::now();
        while !self.budget_expired {
            assert!(start.elapsed() < LIMIT, "virtual time did not advance");
            self.eval("0");
        }
    }

    pub fn viewport(&mut self, width: u32, height: u32) {
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":width,"height":height,"deviceScaleFactor":1,"mobile":false}),
        );
    }
}
