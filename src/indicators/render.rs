use super::{Corner, Icon, Notice, ToastSettings, opacity};
use std::{
    mem::size_of,
    ptr::null_mut,
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::w,
};

// A top-down 32-bit bitmap shared with Windows. Layered windows expect
// premultiplied color, including at the soft edge of the glow.
struct Bitmap {
    handle: HBITMAP,
    data: *mut u32,
    w: i32,
    h: i32,
}

impl Bitmap {
    fn new(w: i32, h: i32) -> Option<Self> {
        if w <= 0 || h <= 0 {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut data = null_mut();
        let handle = unsafe {
            CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut data, null_mut(), 0)
        };
        if handle.is_null() {
            return None;
        }
        Some(Self {
            handle,
            data: data.cast(),
            w,
            h,
        })
    }

    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.data, (self.w * self.h) as usize) }
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.handle);
        }
    }
}

fn pixel(rgb: [u8; 3], alpha: u8) -> u32 {
    let [r, g, b] = rgb.map(|v| (v as u16 * alpha as u16 / 255) as u8);
    u32::from_be_bytes([alpha, r, g, b])
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
}

// Flatten the quadratic curves of the approved 40-unit pointer. Its hotspot
// is the tip (5,5), independent of the user's Windows cursor size.
fn arrow(size: i32) -> Vec<u32> {
    let mut points = vec![(5., 5.)];
    for (cx, cy, x, y, lx, ly) in [
        (6., 4., 8., 5., 34., 15.),
        (37., 16.5, 34., 18., 21., 21.),
        (20., 21.3, 19.7, 22.3, 16., 35.),
        (15., 38., 13.5, 35., 4.6, 8.),
        (4., 6., 5., 5., 5., 5.),
    ] {
        let (a, b) = *points.last().unwrap();
        for i in 1..=8 {
            let t = i as f32 / 8.;
            let s = 1. - t;
            points.push((
                a * s * s + 2. * cx * s * t + x * t * t,
                b * s * s + 2. * cy * s * t + y * t * t,
            ));
        }
        points.push((lx, ly));
    }
    let mut pixels = vec![];
    for row in 0..size {
        for col in 0..size {
            let mut sum = [0u32; 4];
            for i in 0..16 {
                let x = (col as f32 + ((i % 4) as f32 + 0.5) / 4.) * 40. / size as f32;
                let y = (row as f32 + ((i / 4) as f32 + 0.5) / 4.) * 40. / size as f32;
                let mut inside = false;
                let mut edge = false;
                for pair in points.windows(2) {
                    let [(a, b), (c, d)] = [pair[0], pair[1]];
                    let (u, v) = (c - a, d - b);
                    if (b > y) != (d > y) && x < a + (y - b) * u / v {
                        inside = !inside;
                    }
                    let t =
                        (((x - a) * u + (y - b) * v) / (u * u + v * v).max(0.0001)).clamp(0., 1.);
                    edge |= (x - a - t * u).powi(2) + (y - b - t * v).powi(2) < 0.85 * 0.85;
                }
                let color = if edge {
                    [11, 7, 17]
                } else if inside {
                    let t = ((y + x * 0.55) / 47.).clamp(0., 1.);
                    if t < 0.53 {
                        mix([250, 153, 255], [190, 98, 255], t / 0.53)
                    } else {
                        mix([190, 98, 255], [121, 66, 255], (t - 0.53) / 0.47)
                    }
                } else {
                    continue;
                };
                for j in 0..3 {
                    sum[j + 1] += color[j] as u32;
                }
                sum[0] += 255;
            }
            pixels.push(u32::from_be_bytes(sum.map(|v| (v / 16) as u8)));
        }
    }
    pixels
}

struct Arrow(HCURSOR);

impl Arrow {
    fn install() -> Option<Self> {
        unsafe {
            let size = GetSystemMetrics(SM_CXCURSOR).clamp(24, 128);
            let mut bitmap = Bitmap::new(size, size)?;
            bitmap.pixels().copy_from_slice(&arrow(size));
            let bits = vec![0u8; ((size + 15) / 16 * 2 * size) as usize];
            let mask = CreateBitmap(size, size, 1, 1, bits.as_ptr().cast());
            if mask.is_null() {
                return None;
            }
            let hotspot = (size as u32 + 4) / 8;
            let cursor = CreateIconIndirect(&ICONINFO {
                fIcon: 0,
                xHotspot: hotspot,
                yHotspot: hotspot,
                hbmMask: mask,
                hbmColor: bitmap.handle,
            });
            DeleteObject(mask);
            if cursor.is_null() {
                return None;
            }
            // SetSystemCursor consumes its handle. Keep a separate copy of the original.
            let backup = CopyImage(LoadCursorW(null_mut(), IDC_ARROW), IMAGE_CURSOR, 0, 0, 0);
            if backup.is_null() {
                DestroyCursor(cursor);
                return None;
            }
            if SetSystemCursor(cursor, OCR_NORMAL) == 0 {
                DestroyCursor(backup);
                return None;
            }
            Some(Self(backup))
        }
    }
}

impl Drop for Arrow {
    fn drop(&mut self) {
        unsafe {
            if SetSystemCursor(self.0, OCR_NORMAL) == 0 {
                SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0);
            }
        }
    }
}

struct Layer {
    hwnd: HWND,
    bitmap: Bitmap,
    dc: HDC,
    previous: HGDIOBJ,
}

impl Layer {
    fn new(width: i32, height: i32) -> Option<Self> {
        let bitmap = Bitmap::new(width, height)?;
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT,
                w!("STATIC"),
                null_mut(),
                WS_POPUP,
                0,
                0,
                width,
                height,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            );
            if hwnd.is_null() {
                return None;
            }
            // Never show a layer if Windows declined capture exclusion.
            let mut affinity = 0;
            if SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) == 0
                || GetWindowDisplayAffinity(hwnd, &mut affinity) == 0
                || affinity != WDA_EXCLUDEFROMCAPTURE
            {
                DestroyWindow(hwnd);
                return None;
            }
            let dc = CreateCompatibleDC(null_mut());
            let previous = SelectObject(dc, bitmap.handle);
            if previous.is_null() {
                DeleteDC(dc);
                DestroyWindow(hwnd);
                return None;
            }
            Some(Self {
                hwnd,
                bitmap,
                dc,
                previous,
            })
        }
    }

    fn show(&self, x: i32, y: i32, opacity: f32) {
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: (opacity.clamp(0., 1.) * 255.) as u8,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            if UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &POINT { x, y },
                &SIZE {
                    cx: self.bitmap.w,
                    cy: self.bitmap.h,
                },
                self.dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            ) != 0
            {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            SelectObject(self.dc, self.previous);
            DeleteDC(self.dc);
        }
    }
}

const MAX_TOASTS: usize = 4;

// Draw the icons in a 24-unit square, independent of the Windows icon font.
fn icon_pixel(icon: Icon, x: f32, y: f32) -> bool {
    let line = |x1: f32, y1: f32, x2: f32, y2: f32| {
        x >= x1 - 0.9 && x <= x2 + 0.9 && y >= y1 - 0.9 && y <= y2 + 0.9
    };
    let outline = |w: f32, h: f32, r: f32| {
        let dx = ((x - 12.).abs() - w + r).max(0.);
        let dy = ((y - 12.).abs() - h + r).max(0.);
        (dx.hypot(dy) - r).abs() < 1.
    };
    match icon {
        Icon::Mouse => {
            outline(7., 10., 7.)
                || line(6., 10., 18., 10.)
                || line(12., 3., 12., 10.)
                || (x < 12. && y < 10. && (x - 12.).hypot(y - 9.) < 6.5)
        }
        Icon::Typing => {
            line(3., 4., 14., 4.)
                || line(8.5, 4., 8.5, 20.)
                || line(5., 20., 12., 20.)
                || line(19., 3., 19., 21.)
                || line(17., 3., 21., 3.)
                || line(17., 21., 21., 21.)
        }
        Icon::Keyboard => {
            outline(10.5, 7., 3.)
                || line(8., 15.5, 16., 15.5)
                || ([5., 8.5, 12., 15.5, 19.].iter().any(|k| (x - k).abs() < 1.)
                    && ((y - 9.).abs() < 1. || (y - 12.).abs() < 1.))
        }
        Icon::Capture => outline(10., 8., 3.) || ((x - 12.).hypot(y - 12.) - 4.).abs() < 1.,
        Icon::Accessibility => {
            (x - 12.).hypot(y - 4.) < 2.4
                || line(3., 9., 21., 9.)
                || line(12., 9., 12., 14.)
                || ((14.0..=22.).contains(&y) && ((x - 12.).abs() - (y - 14.) * 0.55).abs() < 1.2)
        }
    }
}

fn toast(label: &str, icon: Icon, scale: f32) -> Option<Layer> {
    let w = ((label.chars().count() as i32 * 11 + 68).max(165) as f32 * scale) as i32;
    let h = (38. * scale) as i32;
    // Leave transparent space around the card for its shadow.
    let margin = (8. * scale) as i32;
    let mut layer = Layer::new(w + 2 * margin, h + 2 * margin)?;
    layer.bitmap.pixels().fill(0);
    // Render a white text mask, then composite it onto a rounded charcoal panel.
    unsafe {
        let font = CreateFontW(
            -(15. * scale) as i32,
            0,
            0,
            0,
            550,
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            w!("Segoe UI"),
        );
        let old = SelectObject(layer.dc, font);
        SetTextColor(layer.dc, 0xffffff);
        SetBkMode(layer.dc, TRANSPARENT as i32);
        let mut rect = RECT {
            left: margin + (46. * scale) as i32,
            top: margin,
            right: margin + w,
            bottom: margin + h,
        };
        let utf: Vec<_> = label.encode_utf16().collect();
        DrawTextW(
            layer.dc,
            utf.as_ptr(),
            utf.len() as i32,
            &mut rect,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        GdiFlush();
        SelectObject(layer.dc, old);
        DeleteObject(font);
    }
    let stride = layer.bitmap.w;
    for (i, p) in layer.bitmap.pixels().iter_mut().enumerate() {
        let x = (i as i32 % stride - margin) as f32;
        let y = (i as i32 / stride - margin) as f32;
        let r = 10. * scale;
        let distance = |y: f32| {
            (r - x.min(w as f32 - 1. - x))
                .max(0.)
                .hypot((r - y.min(h as f32 - 1. - y)).max(0.))
                - r
        };
        let edge = distance(y);
        let t = (*p & 255) as f32 / 255.;
        *p = if edge > 0. {
            let shadow = (1. - distance(y - 2. * scale) / (6. * scale)).clamp(0., 1.);
            pixel([0, 0, 0], (115. * shadow * shadow) as u8)
        } else if edge > -scale {
            pixel([78, 78, 84], 255)
        } else if x < 38. * scale && icon_pixel(icon, x / scale - 12., y / scale - 7.) {
            pixel([201, 91, 255], 255)
        } else {
            pixel(mix([54, 54, 61], [255, 255, 255], t), 255)
        };
    }
    Some(layer)
}

// Paint four narrow strips instead of processing a full 4K surface every tick.
// The gradient moves along a continuous perimeter, one lap every nine seconds.
fn color(t: f32) -> [u8; 3] {
    let palette = [
        [146, 79, 255],
        [252, 192, 255],
        [237, 109, 255],
        [130, 73, 255],
        [118, 67, 252],
        [220, 101, 246],
        [146, 79, 255],
    ];
    let f = t.rem_euclid(1.) * 6.;
    let i = (f as usize).min(5);
    mix(palette[i], palette[i + 1], f - i as f32)
}

struct Strip {
    layer: Layer,
    dx: i32,
    dy: i32,
    side: usize,
}

struct Display {
    left: i32,
    top: i32,
    w: i32,
    h: i32,
    scale: f32,
    strips: Vec<Strip>,
    toasts: Vec<(Instant, Layer)>,
    ring: Option<Layer>,
    clicked: Option<Instant>,
    event: Notice,
}

// Combine the monitor DPI and the user preference once for all activity layers.
// Keep the original toast_size settings key so existing preferences still load.
fn activity_scale(dpi: u32, settings: ToastSettings) -> f32 {
    (dpi as f32 / 96.).clamp(1., 3.) * settings.toast_size as f32 / 100.
}

fn toast_position(
    c: Corner,
    w: i32,
    h: i32,
    tw: i32,
    th: i32,
    scale: f32,
    index: usize,
) -> (i32, i32) {
    // The shadow adds another 10 pixels to the visible inset on each side.
    let pad = (32. * scale) as i32;
    let inset = pad + index as i32 * (th - (8. * scale) as i32);
    let x = if matches!(c, Corner::BottomLeft | Corner::TopLeft) {
        pad
    } else {
        w - tw - pad
    };
    let y = if matches!(c, Corner::TopLeft | Corner::TopRight) {
        inset
    } else {
        h - th - inset
    };
    (x, y)
}

fn draw_toasts(
    cards: &mut Vec<(Instant, Layer)>,
    settings: ToastSettings,
    bounds: (i32, i32, i32, i32),
    scale: f32,
    now: Instant,
) {
    let (left, top, w, h) = bounds;
    let seconds = settings.toast_ms as f32 / 1000.;
    cards.retain(|(start, _)| now.duration_since(*start).as_secs_f32() < seconds);
    // Anchor the whole column by its widest card so right-side icons also line up.
    let Some(column_width) = cards.iter().map(|(_, card)| card.bitmap.w).max() else {
        return;
    };
    for (index, (start, card)) in cards.iter().enumerate() {
        let age = now.duration_since(*start).as_secs_f32();
        let (x, y) = toast_position(
            settings.toast_corner,
            w,
            h,
            column_width,
            card.bitmap.h,
            scale,
            index,
        );
        card.show(left + x, top + y, ((seconds - age) * 5.).min(1.));
    }
}

// Use the foreground display without starting the server, altering the cursor or sending input.
pub fn preview(settings: ToastSettings, burst: bool) -> Option<()> {
    let bounds = crate::gui::indicator_bounds(None)?;
    let mut dpi = 96;
    let mut y = 96;
    unsafe {
        let monitor = MonitorFromPoint(
            POINT {
                x: bounds.0,
                y: bounds.1,
            },
            MONITOR_DEFAULTTONULL,
        );
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut y);
    }
    let scale = activity_scale(dpi, settings);
    let samples = [
        ("Left click", Icon::Mouse),
        ("Ctrl + L", Icon::Keyboard),
        ("Typing…", Icon::Typing),
        ("Enter", Icon::Keyboard),
    ];
    let mut cards = Vec::new();
    let start = Instant::now();
    let mut next = 0;
    let count = if burst { 4 } else { 1 };
    while next < count || !cards.is_empty() {
        if next < count && start.elapsed().as_millis() >= 230 * next as u128 {
            let (label, icon) = samples[next];
            let card = toast(label, icon, scale)?;
            cards.insert(0, (Instant::now(), card));
            next += 1;
        }
        draw_toasts(&mut cards, settings, bounds, scale, Instant::now());
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(32));
    }
    Some(())
}

// Distances from the monitor edge before Windows display scaling.
const BORDER_WIDTH: f32 = 3.;
const GLOW_DEPTH: f32 = 24.;
const RIPPLE_DIAMETER: f32 = 70.;

impl Display {
    fn new(event: Notice, previous: Option<Self>) -> Option<Self> {
        let (left, top, w, h) = crate::gui::indicator_bounds(event.monitor)?;
        let mut dpi = 96;
        let mut y = 96;
        unsafe {
            let monitor = MonitorFromPoint(POINT { x: left, y: top }, MONITOR_DEFAULTTONULL);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut y);
        }
        let scale = activity_scale(dpi, event.settings);
        let band = (GLOW_DEPTH * scale).ceil() as i32;
        let mut strips = vec![];
        for (side, (dx, dy, width, height)) in [
            (0, 0, w, band),
            (w - band, band, band, h - 2 * band),
            (0, h - band, w, band),
            (0, band, band, h - 2 * band),
        ]
        .into_iter()
        .enumerate()
        {
            strips.push(Strip {
                layer: Layer::new(width, height)?,
                dx,
                dy,
                side,
            });
        }
        // Carry recent cards forward only on the same display and corner.
        let mut toasts = previous
            .filter(|d| {
                (d.left, d.top, d.w, d.h, d.scale, d.event.settings)
                    == (left, top, w, h, scale, event.settings)
            })
            .map(|d| d.toasts)
            .unwrap_or_default();
        if let Some(card) = toast(&event.label, event.icon, scale) {
            toasts.insert(0, (Instant::now(), card));
            toasts.truncate(MAX_TOASTS);
        }
        let diameter = (RIPPLE_DIAMETER * scale) as i32;
        let ring = event
            .point
            .filter(|&(x, y)| x >= 0 && y >= 0 && x < w && y < h)
            .and_then(|_| Layer::new(diameter, diameter));
        Some(Self {
            left,
            top,
            w,
            h,
            scale,
            strips,
            toasts,
            ring,
            clicked: None,
            event,
        })
    }

    fn draw(&mut self, now: Instant, phase: f32, alpha: f32) {
        let (w, h) = (self.w, self.h);
        let perimeter = (2 * (w + h)) as f32;
        for s in &mut self.strips {
            let (width, height) = (s.layer.bitmap.w, s.layer.bitmap.h);
            let horizontal = s.side % 2 == 0;
            let (length, depth) = if horizontal {
                (width, height)
            } else {
                (height, width)
            };
            let pixels = s.layer.bitmap.pixels();
            for along in 0..length {
                let offset = match s.side {
                    0 => along,
                    1 => w + s.dy + along,
                    2 => w + h + w - 1 - along,
                    _ => 2 * w + h + h - 1 - s.dy - along,
                };
                let rgb = color(offset as f32 / perimeter - phase);
                for across in 0..depth {
                    let (x, y) = if horizontal {
                        (along, across)
                    } else {
                        (across, along)
                    };
                    let px = x + s.dx;
                    let py = y + s.dy;
                    let ax = px.min(w - 1 - px) as f32 / self.scale;
                    let ay = py.min(h - 1 - py) as f32 / self.scale;
                    let distance = if ax < 10. && ay < 10. {
                        10. - (10. - ax).hypot(10. - ay)
                    } else {
                        ax.min(ay)
                    };
                    let intensity = if distance < 0. {
                        0.
                    } else if distance < BORDER_WIDTH {
                        246.
                    } else {
                        68. * ((GLOW_DEPTH - distance) / (GLOW_DEPTH - BORDER_WIDTH))
                            .max(0.)
                            .powi(2)
                    };
                    pixels[(y * width + x) as usize] = pixel(rgb, intensity as u8);
                }
            }
            s.layer.show(self.left + s.dx, self.top + s.dy, alpha);
        }
        draw_toasts(
            &mut self.toasts,
            self.event.settings,
            (self.left, self.top, w, h),
            self.scale,
            now,
        );
        // Rejected clicks must not look as though the mouse actually moved.
        let Some(clicked) = self.clicked else { return };
        let age = now.saturating_duration_since(clicked).as_secs_f32();
        if age >= 0.62 {
            self.ring = None;
        }
        if let (Some(r), Some((x, y))) = (&mut self.ring, self.event.point) {
            let n = r.bitmap.w;
            let progress = age / 0.62;
            let radius = (4. + 26. * (1. - (1. - progress).powi(2))) * self.scale;
            for (i, p) in r.bitmap.pixels().iter_mut().enumerate() {
                let dx = i as i32 % n - n / 2;
                let dy = i as i32 / n - n / 2;
                let inside = (0..w).contains(&(x + dx)) && (0..h).contains(&(y + dy));
                let d = ((dx as f32).hypot(dy as f32) - radius).abs() / self.scale;
                *p = if !inside {
                    0
                } else if d < 1.2 {
                    pixel([242, 211, 255], 255)
                } else {
                    pixel([172, 72, 255], (160. * (1. - d / 5.).max(0.)) as u8)
                };
            }
            r.show(self.left + x - n / 2, self.top + y - n / 2, 1. - progress);
        }
    }
}

pub(super) fn run(rx: Receiver<String>) {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    // Only one renderer may replace the desktop arrow at a time.
    let lock = unsafe {
        windows_sys::Win32::System::Threading::CreateMutexW(
            null_mut(),
            0,
            w!("Local\\WindowsSkydiveArrow"),
        )
    };
    if lock.is_null() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }
    let arrow = Arrow::install();
    let epoch = Instant::now();
    let mut display: Option<Display> = None;
    let mut ended = None;
    loop {
        let delay = if display.is_some() {
            Duration::from_millis(42)
        } else {
            Duration::from_secs(3600)
        };
        match rx.recv_timeout(delay) {
            Ok(s) if s == "end" || s == "clicked" => {
                ended = Some(Instant::now());
                if s == "clicked"
                    && let Some(d) = display.as_mut()
                {
                    d.clicked = ended;
                }
            }
            Ok(s) => {
                if let Ok(event) = serde_json::from_str(&s) {
                    display = Display::new(event, display.take());
                    ended = None;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let now = Instant::now();
        let alpha = opacity(ended, now);
        if alpha <= 0. {
            display = None;
        }
        if let Some(d) = display.as_mut() {
            d.draw(now, now.duration_since(epoch).as_secs_f32() / 9., alpha);
        }
    }
    drop(display);
    drop(arrow);
    unsafe {
        CloseHandle(lock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verify DPI and activity size multiply once, even at the largest setting.
    #[test]
    fn activity_scale_combines_dpi_and_preference() {
        let mut settings = ToastSettings::default();
        assert_eq!(activity_scale(96, settings), 1.25);
        settings.toast_size = 100;
        assert_eq!(activity_scale(144, settings), 1.5);
        settings.toast_size = 200;
        let scale = activity_scale(144, settings);
        assert_eq!(GLOW_DEPTH * scale, 72.);
        assert_eq!(RIPPLE_DIAMETER * scale, 210.);
    }

    #[test]
    // Older cards grow inward, keeping the most recent one nearest the corner.
    fn toast_stack_direction_and_spacing() {
        let position = |corner, index| toast_position(corner, 1920, 1080, 175, 67, 1., index);
        assert_eq!(position(Corner::default(), 0), (32, 981));
        assert_eq!(position(Corner::BottomLeft, 1), (32, 922));
        assert_eq!(position(Corner::TopRight, 0), (1713, 32));
        assert_eq!(position(Corner::TopRight, 1), (1713, 91));
        assert_eq!(position(Corner::BottomRight, 3), (1713, 804));
        assert_eq!(
            toast_position(Corner::TopLeft, 3840, 2160, 350, 134, 2., 1),
            (64, 182)
        );
    }

    #[test]
    fn arrow_transparency_and_gradient_wrap() {
        let a = arrow(40);
        assert_eq!(a[0], 0);
        assert_ne!(a[5 * 40 + 5], 0);
        assert_eq!(a[39 * 40 + 39], 0);
        assert_eq!(color(0.), color(1.));
    }
}
