#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod network;
mod render;
mod screen;
mod ui;
use screen::Action;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};
#[derive(Default)]
struct Settings {
    auto: bool,
    en: bool,
    dark: bool,
    reduce: bool,
    profile: usize,
}
impl Settings {
    fn path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
            .map(|p| PathBuf::from(p).join("Veyra/settings.json"))
    }
    fn load() -> Self {
        let data = Self::path()
            .and_then(|p| std::fs::read(p).ok())
            .unwrap_or_default();
        let s: serde_json::Value = serde_json::from_slice(&data).unwrap_or_default();
        let get = |k: &str| s[k].as_bool().unwrap_or_default();
        Self {
            auto: get("auto"),
            en: get("en"),
            dark: get("dark"),
            reduce: get("reduce"),
            profile: s["profile"].as_u64().unwrap_or_default().min(2) as usize,
        }
    }
    fn save(&self) {
        if let Some(p) = Self::path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _=std::fs::write(p,serde_json::json!({"auto":self.auto,"en":self.en,"dark":self.dark,"reduce":self.reduce,"profile":self.profile}).to_string());
        }
    }
}
#[derive(PartialEq, Copy, Clone)]
enum Status {
    Off,
    Checking,
    Connected,
    Failed,
}
struct App {
    #[cfg(windows)]
    tray: Option<tray_icon::TrayIcon>,
    window: Option<Arc<Window>>,
    gpu: Option<render::Renderer>,
    canvas: Option<ui::Canvas>,
    settings: Settings,
    panel: bool,
    hover: Action,
    status: Status,
    dirty: bool,
    hidden: bool,
    start: Instant,
    ms: Option<u64>,
    history: Vec<u64>,
    preview: bool,
    change: Instant,
    from: f32,
    stop: Arc<AtomicBool>,
    rx: Option<mpsc::Receiver<network::Event>>,
    last: u64,
}
impl App {
    fn seconds(&self) -> u64 {
        if self.status == Status::Connected {
            if self.preview {
                5048
            } else {
                self.start.elapsed().as_secs()
            }
        } else {
            0
        }
    }
    fn animation(&self) -> f32 {
        let t = self.change.elapsed().as_secs_f32();
        let target = match self.status {
            Status::Connected => 1.,
            Status::Checking if !self.settings.reduce => 0.52 + 0.32 * (t * 5.).sin(),
            Status::Checking => 0.55,
            _ => 0.,
        };
        if self.settings.reduce {
            target
        } else {
            self.from + (target - self.from) * ui::ease(t / 0.3)
        }
    }
    fn set(&mut self, next: Status) {
        self.from = self.animation();
        self.change = Instant::now();
        self.status = next;
        self.dirty = true;
    }
    fn disconnect(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.rx = None;
        self.ms = None;
        self.history.clear();
        self.set(Status::Off)
    }
    fn act(&mut self, action: Action, el: &ActiveEventLoop) {
        let win = self.window.clone().unwrap();
        match action {
            Action::Exit => {
                self.disconnect();
                el.exit()
            }
            Action::Min => {
                #[cfg(windows)]
                if self.tray.is_some() {
                    win.set_visible(false);
                    return;
                }
                win.set_minimized(true)
            }
            Action::Max => win.set_maximized(!win.is_maximized()),
            Action::Drag => {
                let _ = win.drag_window();
            }
            Action::Settings => self.panel = !self.panel,
            Action::Theme => self.settings.dark = !self.settings.dark,
            Action::Language => self.settings.en = !self.settings.en,
            Action::Motion => self.settings.reduce = !self.settings.reduce,
            Action::Auto => self.settings.auto = !self.settings.auto,
            Action::Profile => {
                self.disconnect();
                self.settings.profile = (self.settings.profile + 1) % 3
            }
            Action::Power if matches!(self.status, Status::Checking | Status::Connected) => {
                self.disconnect()
            }
            Action::Power if self.preview => self.set(Status::Connected),
            Action::Power => {
                self.set(Status::Checking);
                let (tx, rx) = mpsc::channel();
                self.rx = Some(rx);
                self.stop = Arc::new(AtomicBool::new(false));
                let stop = self.stop.clone();
                let profile = self.settings.profile;
                std::thread::spawn(move || network::run(profile, stop, tx));
            }
            Action::None => return,
        }
        if !self.preview
            && matches!(
                action,
                Action::Theme | Action::Motion | Action::Language | Action::Auto | Action::Profile
            )
        {
            self.settings.save()
        }
        self.dirty = true;
        win.request_redraw();
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let win = Arc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title("Veyra")
                    .with_decorations(false)
                    .with_inner_size(winit::dpi::LogicalSize::new(932, 614))
                    .with_min_inner_size(winit::dpi::LogicalSize::new(640, 422)),
            )
            .unwrap(),
        );
        self.gpu = Some(pollster::block_on(render::Renderer::new(win.clone())));
        self.canvas = Some(ui::Canvas::new());
        self.window = Some(win.clone());
        #[cfg(windows)]
        {
            let mut pixels = Vec::new();
            for y in 0..32i32 {
                for x in 0..32i32 {
                    let inner = (2 * x - 31).abs();
                    let alpha = if (4..29).contains(&y) && (22 - y..=34 - y).contains(&inner) {
                        255
                    } else {
                        0
                    };
                    pixels.extend([55, 85, 255, alpha]);
                }
            }
            if let Ok(icon) = tray_icon::Icon::from_rgba(pixels, 32, 32) {
                self.tray = tray_icon::TrayIconBuilder::new()
                    .with_tooltip("Veyra")
                    .with_icon(icon)
                    .build()
                    .ok();
                let weak = Arc::downgrade(&win);
                tray_icon::TrayIconEvent::set_event_handler(Some(move |event| {
                    if matches!(event, tray_icon::TrayIconEvent::Click { .. })
                        && let Some(w) = weak.upgrade()
                    {
                        w.set_visible(true);
                        w.set_minimized(false);
                        w.focus_window();
                        w.request_redraw()
                    }
                }));
            }
        }
        if self.settings.auto && !self.preview {
            self.act(Action::Power, el)
        }
        win.request_redraw()
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let win = self.window.clone().unwrap();
        let s = win.inner_size();
        match event {
            WindowEvent::CloseRequested => self.act(Action::Exit, el),
            WindowEvent::Resized(_) => win.request_redraw(),
            WindowEvent::Occluded(v) => {
                self.hidden = v;
                if !v {
                    win.request_redraw()
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = (s.width as f32 / 1432.).min(s.height as f32 / 944.);
                let hit = screen::hit(
                    (position.x as f32 - s.width as f32 / 2.) / scale + 716.,
                    (position.y as f32 - s.height as f32 / 2.) / scale + 472.,
                    self.panel,
                );
                if self.hover != hit {
                    self.hover = hit;
                    win.set_cursor(if matches!(hit, Action::None | Action::Drag) {
                        winit::window::CursorIcon::Default
                    } else {
                        winit::window::CursorIcon::Pointer
                    });
                    self.dirty = true;
                    win.request_redraw()
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.act(self.hover, el),
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                match event.logical_key {
                    Key::Named(NamedKey::Escape) if self.panel => self.act(Action::Settings, el),
                    Key::Named(NamedKey::Enter | NamedKey::Space) if !self.panel => {
                        self.act(Action::Power, el)
                    }
                    Key::Character(ref ch) if ch == "," => self.act(Action::Settings, el),
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested
                if !self.hidden
                    && win.is_visible() != Some(false)
                    && s.width > 0
                    && s.height > 0 =>
            {
                if self.dirty {
                    let mut c = self.canvas.take().unwrap();
                    screen::paint(&mut c, self);
                    self.gpu.as_ref().unwrap().upload(c.image.data());
                    self.canvas = Some(c);
                    self.dirty = false;
                }
                let anim = self.animation();
                self.gpu
                    .as_mut()
                    .unwrap()
                    .frame(s.width, s.height, anim, self.settings.dark);
                if !self.settings.reduce
                    && (self.status == Status::Checking || self.change.elapsed().as_millis() < 310)
                {
                    win.request_redraw()
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(value) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            match value {
                network::Event::Verified(ms) => {
                    if self.status != Status::Connected {
                        self.start = Instant::now();
                        self.set(Status::Connected)
                    }
                    self.ms = Some(ms);
                    self.history.push(ms);
                    if self.history.len() > 20 {
                        self.history.remove(0);
                    }
                    self.dirty = true
                }
                network::Event::Retry => {
                    self.ms = None;
                    self.set(Status::Checking)
                }
                network::Event::Failed => {
                    self.disconnect();
                    self.set(Status::Failed)
                }
            }
        }
        let secs = self.seconds();
        if secs != self.last {
            self.last = secs;
            self.dirty = true
        }
        if self.dirty
            && !self.hidden
            && self
                .window
                .as_ref()
                .is_some_and(|w| w.is_visible() != Some(false))
            && let Some(w) = &self.window
        {
            w.request_redraw()
        }
        el.set_control_flow(if self.rx.is_some() {
            ControlFlow::WaitUntil(
                Instant::now()
                    + Duration::from_millis(if self.status == Status::Checking {
                        100
                    } else {
                        500
                    }),
            )
        } else {
            ControlFlow::Wait
        })
    }
}
fn main() {
    let preview = std::env::args().any(|a| a == "--preview");
    let mut app = App {
        #[cfg(windows)]
        tray: None,
        window: None,
        gpu: None,
        canvas: None,
        settings: if preview {
            Settings {
                auto: true,
                ..Default::default()
            }
        } else {
            Settings::load()
        },
        panel: false,
        hover: Action::None,
        status: if preview {
            Status::Connected
        } else {
            Status::Off
        },
        dirty: true,
        hidden: false,
        start: Instant::now(),
        ms: preview.then_some(24),
        history: if preview {
            vec![24, 30, 18, 21, 48, 62, 40, 21, 30, 51, 56, 65, 85, 78, 59]
        } else {
            vec![]
        },
        preview,
        change: Instant::now(),
        from: 0.,
        stop: Arc::default(),
        rx: None,
        last: 0,
    };
    EventLoop::new().unwrap().run_app(&mut app).unwrap()
}
