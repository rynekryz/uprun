#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod sys;

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, AppContext, Bounds, Context, FocusHandle, FontFeatures,
    FontWeight, Hsla, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels, Point,
    QuitMode, Render, Styled, TaskExt, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowControlArea, WindowKind, WindowOptions, div, point, px, size,
};
use gpui_material::foundation::color;
use gpui_material::theme::{
    Appearance, Argb, ColorRole, ColorScheme, CornerShape, DynamicVariant, Elevation, FontFamilies,
    MaterialShape, MaterialTheme, MotionScheme, SpecVersion, TypeRole, Typography,
};
use gpui_material::{
    Icon, IconButton, IconName, LinearProgress, MaterialRoot, MaterialShapeView, ProgressShape,
    ProgressStroke, Surface, SurfaceBorder, Text, current_material_theme, set_material_theme,
};

use sys::{BatteryInfo, BatteryState, SystemSampler, SystemUsage};

const CARD_WIDTH: f32 = 344.0;
const CARD_BATTERY_HEIGHT: f32 = 480.0;
const CARD_PLAIN_HEIGHT: f32 = 340.0;
const SHADOW_MARGIN: f32 = 16.0;
const SCREEN_MARGIN: f32 = 20.0;
const OPEN_RISE: f32 = 72.0;
const ROLL_DURATION_MS: u64 = 320;
const BASELINE_LIFT: f32 = 3.0;
#[cfg(windows)]
const OPEN_DURATION_MS: u64 = 460;

const ICON_BATTERY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" height="24" viewBox="0 0 24 24" width="24"><path d="M15.67 4H14V2h-4v2H8.33C7.6 4 7 4.6 7 5.33v15.33C7 21.4 7.6 22 8.33 22h7.33c.74 0 1.34-.6 1.34-1.33V5.33C17 4.6 16.4 4 15.67 4z"/></svg>"#;
const ICON_CHARGING: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" height="24" viewBox="0 0 24 24" width="24"><path d="M15.67 4H14V2h-4v2H8.33C7.6 4 7 4.6 7 5.33v15.33C7 21.4 7.6 22 8.33 22h7.33c.74 0 1.34-.6 1.34-1.33V5.33C17 4.6 16.4 4 15.67 4zM11 20v-5.5H9L13 7v5.5h2L11 20z"/></svg>"#;

struct Preset {
    key: &'static str,
    name: &'static str,
    seed: u32,
    mono: bool,
}

const PRESETS: [Preset; 9] = [
    Preset { key: "default", name: "The Void", seed: 0x585C60, mono: true },
    Preset { key: "strawberry", name: "Strawberry Cupcake", seed: 0xF0B6C1, mono: false },
    Preset { key: "tomato", name: "Tomato Jelly", seed: 0xDC463C, mono: false },
    Preset { key: "honey", name: "Honey Amber", seed: 0xF0B43C, mono: false },
    Preset { key: "mint", name: "Mint Breeze", seed: 0xAAE6D2, mono: false },
    Preset { key: "android", name: "Android Green", seed: 0x5B7A4A, mono: false },
    Preset { key: "blueberry", name: "Blueberry Muffin", seed: 0x6478C8, mono: false },
    Preset { key: "amethyst", name: "Amethyst Shard", seed: 0x9B6EC8, mono: false },
    Preset { key: "coco", name: "Coco Cream", seed: 0xD2B48C, mono: false },
];

#[derive(Clone, Copy)]
struct Swatch {
    primary: gpui::Hsla,
    on_primary: gpui::Hsla,
}

fn seed(preset: &Preset) -> Argb {
    Argb::from_u32(0xFF00_0000 | preset.seed)
}

fn variant(preset: &Preset) -> DynamicVariant {
    if preset.mono {
        DynamicVariant::Monochrome
    } else {
        DynamicVariant::Expressive
    }
}

fn spec(preset: &Preset) -> SpecVersion {
    if preset.mono {
        SpecVersion::Spec2021
    } else {
        SpecVersion::Spec2025
    }
}

fn theme_for(index: usize, appearance: Appearance) -> MaterialTheme {
    let preset = &PRESETS[index];
    let mut typography = Typography::default();
    let families = FontFamilies::new("Google Sans Flex", ["Segoe UI", "Roboto", "Arial"]);
    typography.brand = families.clone();
    typography.plain = families;
    MaterialTheme::from_seed_with(
        seed(preset),
        appearance,
        0.0,
        variant(preset),
        spec(preset),
    )
    .typography(typography)
    .motion(MotionScheme::Expressive)
}

fn swatch_for(index: usize, appearance: Appearance) -> Swatch {
    let preset = &PRESETS[index];
    let scheme = ColorScheme::from_seed_with(
        seed(preset),
        appearance,
        0.0,
        variant(preset),
        spec(preset),
    );
    Swatch {
        primary: color(scheme.color(ColorRole::Primary)),
        on_primary: color(scheme.color(ColorRole::OnPrimary)),
    }
}

fn config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("UpRun").join("theme"))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn load_config() -> (usize, Appearance) {
    let Some(path) = config_path() else {
        return (0, Appearance::Light);
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return (0, Appearance::Light);
    };
    let mut lines = text.lines();
    let key = lines.next().unwrap_or("").trim();
    let preset = PRESETS.iter().position(|preset| preset.key == key).unwrap_or(0);
    let appearance = if lines.next().is_some_and(|line| line.trim() == "dark") {
        Appearance::Dark
    } else {
        Appearance::Light
    };
    (preset, appearance)
}

fn save_config(index: usize, appearance: Appearance) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mode = if appearance == Appearance::Dark { "dark" } else { "light" };
    let _ = std::fs::write(path, format!("{}\n{mode}", PRESETS[index].key));
}

fn format_short(duration: Duration) -> String {
    let total = duration.as_secs();
    let days = total / 86_400;
    let hours = (total % 86_400) / 3_600;
    let minutes = (total % 3_600) / 60;
    let seconds = total % 60;
    if days > 0 {
        format!("{days}d {hours:02}h")
    } else if hours > 0 {
        format!("{hours}h {minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m")
    } else {
        format!("{seconds}s")
    }
}

fn uptime_targets(duration: Duration) -> [String; 4] {
    let total = duration.as_secs();
    [
        (total / 86_400).to_string(),
        ((total % 86_400) / 3_600).to_string(),
        ((total % 3_600) / 60).to_string(),
        format!("{:02}", total % 60),
    ]
}

#[derive(Clone, Copy)]
struct DigitSlot {
    value: char,
    previous: Option<char>,
    animation_id: u64,
}

struct UptimeDigits {
    segments: [Vec<DigitSlot>; 4],
    next_id: u64,
}

impl UptimeDigits {
    fn new(duration: Duration) -> Self {
        let targets = uptime_targets(duration);
        let segment = |target: &str| {
            target
                .chars()
                .rev()
                .map(|value| DigitSlot {
                    value,
                    previous: None,
                    animation_id: 0,
                })
                .collect()
        };
        Self {
            segments: [
                segment(&targets[0]),
                segment(&targets[1]),
                segment(&targets[2]),
                segment(&targets[3]),
            ],
            next_id: 1,
        }
    }

    fn update(&mut self, duration: Duration) {
        let targets = uptime_targets(duration);
        for (segment, target) in self.segments.iter_mut().zip(targets.iter()) {
            let digits: Vec<char> = target.chars().rev().collect();
            if segment.len() > digits.len() {
                segment.truncate(digits.len());
            }
            for (index, digit) in digits.into_iter().enumerate() {
                if index < segment.len() {
                    let slot = &mut segment[index];
                    if slot.value != digit {
                        slot.previous = Some(slot.value);
                        slot.value = digit;
                        slot.animation_id = self.next_id;
                        self.next_id = self.next_id.wrapping_add(1);
                    }
                } else {
                    segment.push(DigitSlot {
                        value: digit,
                        previous: None,
                        animation_id: self.next_id,
                    });
                    self.next_id = self.next_id.wrapping_add(1);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct DigitVisual {
    width: Pixels,
    height: Pixels,
    size: Pixels,
    weight: FontWeight,
    color: Hsla,
}

fn digit_layer(digit: char, offset: Pixels, visual: DigitVisual) -> gpui::Div {
    div()
        .absolute()
        .top(offset)
        .left_0()
        .w_full()
        .h(visual.height)
        .flex()
        .items_center()
        .justify_center()
        .font_family("Google Sans Flex")
        .text_size(visual.size)
        .line_height(visual.height)
        .font_weight(visual.weight)
        .font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
        .text_color(visual.color)
        .child(digit.to_string())
}

fn render_digit(slot: DigitSlot, visual: DigitVisual) -> AnyElement {
    let cell = div()
        .relative()
        .flex_none()
        .overflow_hidden()
        .w(visual.width)
        .h(visual.height);
    if slot.animation_id == 0 {
        return cell.child(digit_layer(slot.value, px(0.), visual)).into_any_element();
    }
    let animation = Animation::new(Duration::from_millis(ROLL_DURATION_MS))
        .with_easing(|progress| 1.0 - (1.0 - progress).powi(3));
    cell.with_animation(
        ("uprun-digit", slot.animation_id),
        animation,
        move |cell, progress| {
            let mut cell = cell;
            if let Some(previous) = slot.previous {
                let offset = -progress * visual.height.as_f32();
                cell = cell.child(digit_layer(previous, px(offset), visual));
            }
            let offset = (1.0 - progress) * visual.height.as_f32();
            cell.child(digit_layer(slot.value, px(offset), visual))
        },
    )
    .into_any_element()
}

fn render_segment(
    slots: &[DigitSlot],
    visual: DigitVisual,
    unit: &'static str,
    color: ColorRole,
) -> gpui::Div {
    div()
        .flex()
        .items_end()
        .gap(px(2.))
        .children(slots.iter().rev().map(|slot| render_digit(*slot, visual)))
        .child(
            div().mb(px(BASELINE_LIFT)).child(
                Text::new(unit)
                    .role(TypeRole::TitleMedium)
                    .emphasized(true)
                    .color(color),
            ),
        )
}

fn percent_text(value: Option<u8>) -> String {
    value
        .map(|value| format!("{value}%"))
        .unwrap_or_else(|| "--".to_string())
}

fn usage_metric(id: &'static str, label: &'static str, value: Option<u8>) -> gpui::Div {
    let level = f32::from(value.unwrap_or(0)) / 100.0;
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    Text::new(label)
                        .role(TypeRole::LabelMedium)
                        .color(ColorRole::OnSurfaceVariant),
                )
                .child(
                    Text::new(percent_text(value))
                        .role(TypeRole::TitleMedium)
                        .emphasized(true)
                        .color(ColorRole::Primary),
                ),
        )
        .child(
            LinearProgress::new(id, label)
                .shape(ProgressShape::Straight)
                .value(level)
                .active_stroke(ProgressStroke {
                    width: Some(px(5.)),
                    ..Default::default()
                })
                .track_stroke(ProgressStroke {
                    width: Some(px(5.)),
                    ..Default::default()
                })
                .stop_size(px(0.)),
        )
}

fn battery_title(state: BatteryState) -> &'static str {
    match state {
        BatteryState::Charging => "Charging",
        BatteryState::Discharging => "On battery",
        BatteryState::PluggedIn => "Plugged in",
        BatteryState::Full => "Fully charged",
        BatteryState::Unknown => "Battery",
    }
}

struct UpRunApp {
    focus_handle: FocusHandle,
    preset: usize,
    appearance: Appearance,
    swatches: Vec<Swatch>,
    digits: UptimeDigits,
    battery: Option<BatteryInfo>,
    usage: SystemUsage,
    sampler: SystemSampler,
    charging_since: Option<Instant>,
    ticks: u32,
}

impl UpRunApp {
    fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        preset: usize,
        appearance: Appearance,
        battery: Option<BatteryInfo>,
        target_origin: Option<Point<Pixels>>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        #[cfg(windows)]
        {
            fix_window_frame(window);
            if let Some(target) = target_origin {
                slide_window_in(window, target, cx);
            }
        }
        #[cfg(not(windows))]
        let _ = target_origin;
        let mut sampler = SystemSampler::new();
        let usage = sampler.sample();
        let charging_since = battery
            .filter(|b| b.state == BatteryState::Charging)
            .map(|_| Instant::now());
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(1))
                    .await;
                let Ok(()) = this.update(cx, |app, cx| {
                    app.digits.update(sys::uptime());
                    app.usage = app.sampler.sample();
                    app.ticks = app.ticks.wrapping_add(1);
                    if app.ticks % 3 == 0 {
                        app.refresh_battery();
                    }
                    cx.notify();
                }) else {
                    break;
                };
            }
        })
        .detach();
        Self {
            focus_handle,
            preset,
            appearance,
            swatches: (0..PRESETS.len())
                .map(|index| swatch_for(index, appearance))
                .collect(),
            digits: UptimeDigits::new(sys::uptime()),
            battery,
            usage,
            sampler,
            charging_since,
            ticks: 0,
        }
    }

    fn refresh_battery(&mut self) {
        let battery = sys::battery();
        let charging = battery.is_some_and(|b| b.state == BatteryState::Charging);
        if charging {
            self.charging_since.get_or_insert_with(Instant::now);
        } else {
            self.charging_since = None;
        }
        self.battery = battery;
    }

    fn select_preset(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.preset == index {
            self.appearance = match self.appearance {
                Appearance::Light => Appearance::Dark,
                Appearance::Dark => Appearance::Light,
            };
            self.swatches = (0..PRESETS.len())
                .map(|preset| swatch_for(preset, self.appearance))
                .collect();
        } else {
            self.preset = index;
        }
        save_config(self.preset, self.appearance);
        set_material_theme(theme_for(self.preset, self.appearance), cx);
        cx.notify();
    }

    fn render_usage(&self) -> Surface {
        Surface::new(ColorRole::SurfaceContainerHigh)
            .shape(CornerShape::uniform(24.))
            .w_full()
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                Text::new("SYSTEM")
                    .role(TypeRole::LabelMedium)
                    .color(ColorRole::OnSurfaceVariant),
            )
            .child(
                div()
                    .flex()
                    .gap(px(16.))
                    .child(usage_metric(
                        "cpu-usage",
                        "CPU",
                        self.usage.cpu_percent,
                    ))
                    .child(usage_metric(
                        "memory-usage",
                        "RAM",
                        self.usage.memory_percent,
                    )),
            )
    }

    fn render_battery(&self, battery: BatteryInfo) -> Surface {
        let charging = battery.state == BatteryState::Charging;
        let percent = battery.percent;
        let percent_text = percent
            .map(|value| format!("{value}%"))
            .unwrap_or_else(|| "--".to_string());
        let health_text = battery
            .health
            .map(|value| format!("Health {value}%"))
            .unwrap_or_else(|| "Health --".to_string());
        let percent_color = if charging {
            ColorRole::Primary
        } else {
            ColorRole::OnSurface
        };

        let elapsed = self
            .charging_since
            .map(|start| start.elapsed())
            .unwrap_or_default();
        let (left, right) = match battery.state {
            BatteryState::Charging => (
                format!("Charging for {}", format_short(elapsed)),
                battery
                    .time_to_full
                    .map(|time| format!("Full in {}", format_short(time)))
                    .unwrap_or_else(|| "Estimating...".to_string()),
            ),
            BatteryState::Discharging => (
                "Remaining".to_string(),
                battery
                    .remaining
                    .map(format_short)
                    .unwrap_or_else(|| "Estimating...".to_string()),
            ),
            BatteryState::PluggedIn => ("Plugged in".to_string(), "Not charging".to_string()),
            BatteryState::Full => ("All topped up".to_string(), "100%".to_string()),
            BatteryState::Unknown => ("Battery".to_string(), String::new()),
        };

        let level = f32::from(percent.unwrap_or(0)) / 100.0;
        let icon = if charging { ICON_CHARGING } else { ICON_BATTERY };

        Surface::new(ColorRole::SurfaceContainerHigh)
            .shape(CornerShape::uniform(24.))
            .w_full()
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        MaterialShapeView::animated("battery-badge", MaterialShape::Cookie4Sided)
                            .size(px(48.))
                            .container_role(ColorRole::PrimaryContainer)
                            .content_role(ColorRole::OnPrimaryContainer)
                            .breathing(
                                if charging { 0.05 } else { 0.0 },
                                Duration::from_millis(1800),
                            )
                            .child(
                                Icon::svg_data(icon)
                                    .size(px(24.))
                                    .inherit_color(),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        Text::new(battery_title(battery.state))
                                            .role(TypeRole::TitleMedium)
                                            .emphasized(true)
                                            .color(ColorRole::OnSurface),
                                    )
                                    .child(
                                        Text::new(percent_text)
                                            .role(TypeRole::TitleLarge)
                                            .emphasized(true)
                                            .color(percent_color),
                                    ),
                            )
                            .child(
                                Text::new(health_text)
                                    .role(TypeRole::LabelMedium)
                                    .color(ColorRole::OnSurfaceVariant),
                            ),
                    ),
            )
            .child(
                LinearProgress::new("battery-level", "Battery level")
                    .shape(if charging {
                        ProgressShape::Wavy
                    } else {
                        ProgressShape::Straight
                    })
                    .value(level)
                    .active_stroke(ProgressStroke {
                        width: Some(px(6.)),
                        ..Default::default()
                    })
                    .track_stroke(ProgressStroke {
                        width: Some(px(6.)),
                        ..Default::default()
                    })
                    .gap(px(4.))
                    .wavelength(px(36.))
                    .stop_size(px(0.)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        Text::new(left)
                            .role(TypeRole::LabelMedium)
                            .color(ColorRole::OnSurfaceVariant),
                    )
                    .child(
                        Text::new(right)
                            .role(TypeRole::LabelLarge)
                            .emphasized(true)
                            .color(ColorRole::OnSurface),
                    ),
            )
    }
}

impl Render for UpRunApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let primary = color(theme.colors.color(ColorRole::Primary));
        let outline = color(theme.colors.color(ColorRole::OutlineVariant)).opacity(0.5);
        let entity = cx.entity().downgrade();

        let header = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .id("uprun-drag")
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .window_control_area(WindowControlArea::Drag)
                    .child(
                        MaterialShapeView::new(MaterialShape::Sunny)
                            .size(px(44.))
                            .container_role(ColorRole::PrimaryContainer)
                            .content_role(ColorRole::OnPrimaryContainer)
                            .child(
                                Icon::svg_data(ICON_CHARGING)
                                    .size(px(24.))
                                    .inherit_color(),
                            ),
                    )
                    .child(
                        Text::new("UpRun")
                            .role(TypeRole::TitleLarge)
                            .emphasized(true)
                            .color(ColorRole::OnSurface),
                    ),
            )
            .child(
                div()
                    .id("uprun-drag-space")
                    .flex_1()
                    .h(px(44.))
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                IconButton::standard(
                    "close",
                    "Close UpRun",
                    Icon::new(IconName::Close).size(px(20.)),
                )
                .on_activate(|window, _cx| window.remove_window()),
            );

        let big_visual = DigitVisual {
            width: px(24.),
            height: px(44.),
            size: px(36.),
            weight: FontWeight::MEDIUM,
            color: on_surface,
        };
        let small_visual = DigitVisual {
            width: px(11.),
            height: px(24.),
            size: px(16.),
            weight: FontWeight::BOLD,
            color: primary,
        };
        let seconds_segment = div()
            .flex()
            .items_end()
            .gap(px(2.))
            .mb(px(BASELINE_LIFT))
            .children(
                self.digits.segments[3]
                    .iter()
                    .rev()
                    .map(|slot| render_digit(*slot, small_visual)),
            )
            .child(
                Text::new("s")
                    .role(TypeRole::TitleMedium)
                    .emphasized(true)
                    .color(ColorRole::Primary),
            );
        let uptime_row = div()
            .flex()
            .items_end()
            .gap(px(6.))
            .child(render_segment(
                &self.digits.segments[0],
                big_visual,
                "d",
                ColorRole::OnSurfaceVariant,
            ))
            .child(render_segment(
                &self.digits.segments[1],
                big_visual,
                "h",
                ColorRole::OnSurfaceVariant,
            ))
            .child(render_segment(
                &self.digits.segments[2],
                big_visual,
                "m",
                ColorRole::OnSurfaceVariant,
            ))
            .child(seconds_segment);
        let uptime_block = div()
            .id("uprun-uptime")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(2.))
            .window_control_area(WindowControlArea::Drag)
            .child(
                Text::new("UPTIME")
                    .role(TypeRole::LabelMedium)
                    .color(ColorRole::OnSurfaceVariant),
            )
            .child(uptime_row);

        let palette_header = div()
            .id("uprun-palette-drag")
            .flex()
            .items_center()
            .justify_between()
            .window_control_area(WindowControlArea::Drag)
            .child(
                Text::new("PALETTE")
                    .role(TypeRole::LabelMedium)
                    .color(ColorRole::OnSurfaceVariant),
            )
            .child(
                Text::new(PRESETS[self.preset].name)
                    .role(TypeRole::LabelMedium)
                    .color(ColorRole::OnSurfaceVariant),
            );
        let palette_swatches = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .children(PRESETS.iter().enumerate().map(|(index, preset)| {
                let selected = index == self.preset;
                let swatch = self.swatches[index];
                let entity = entity.clone();
                let mut button = Surface::clickable(
                    preset.key,
                    preset.name,
                    ColorRole::Primary,
                )
                .shape(CornerShape::Full)
                .container_color(swatch.primary)
                .content_color(swatch.on_primary)
                .size(px(28.))
                .flex()
                .items_center()
                .justify_center()
                .on_activate(move |_window, cx| {
                    let _ = entity.update(cx, |app, cx| app.select_preset(index, cx));
                });
                if selected {
                    button = button.border(SurfaceBorder {
                        width: px(2.),
                        color: on_surface,
                    });
                    button = button.child(
                        Icon::new(IconName::Check)
                            .size(px(16.))
                            .color_override(swatch.on_primary),
                    );
                }
                button
            }));
        let palette = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(palette_header)
            .child(palette_swatches);

        let card = Surface::new(ColorRole::SurfaceContainer)
            .shape(CornerShape::uniform(32.))
            .shadow_elevation(Elevation::Level3)
            .border(SurfaceBorder {
                width: px(1.),
                color: outline,
            })
            .w_full()
            .h_full()
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(header)
            .child(uptime_block)
            .children(self.battery.map(|battery| {
                div()
                    .id("uprun-battery-drag")
                    .w_full()
                    .window_control_area(WindowControlArea::Drag)
                    .child(self.render_battery(battery))
            }))
            .child(
                div()
                    .id("uprun-system-drag")
                    .w_full()
                    .window_control_area(WindowControlArea::Drag)
                    .child(self.render_usage()),
            )
            .child(palette);

        div()
            .id("uprun-root")
            .track_focus(&self.focus_handle)
            .key_context("UpRun")
            .on_key_down(cx.listener(|_this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    window.remove_window();
                }
            }))
            .size_full()
            .p(px(SHADOW_MARGIN))
            .flex()
            .items_center()
            .justify_center()
            .child(card)
    }
}

#[cfg(windows)]
fn window_hwnd(window: &Window) -> Option<windows_sys::Win32::Foundation::HWND> {
    use raw_window_handle::RawWindowHandle;
    let handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return None;
    };
    Some(handle.hwnd.get() as windows_sys::Win32::Foundation::HWND)
}

#[cfg(windows)]
fn fix_window_frame(window: &Window) {
    use windows_sys::Win32::Graphics::Dwm::{
        DWMNCRP_DISABLED, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_NCRENDERING_POLICY,
        DwmSetWindowAttribute,
    };
    use windows_sys::Win32::System::SystemInformation::{GetVersionExW, OSVERSIONINFOW};
    let Some(hwnd) = window_hwnd(window) else {
        return;
    };
    let color = DWMWA_COLOR_NONE;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            (&raw const color).cast(),
            std::mem::size_of_val(&color) as u32,
        );
    }
    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    let build = if unsafe { GetVersionExW(&mut version) } != 0 {
        version.dwBuildNumber
    } else {
        0
    };
    if build < 22000 {
        let policy = DWMNCRP_DISABLED;
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_NCRENDERING_POLICY as u32,
                (&raw const policy).cast(),
                std::mem::size_of_val(&policy) as u32,
            );
        }
    }
}

#[cfg(windows)]
fn slide_window_in(window: &Window, target_origin: Point<Pixels>, cx: &mut Context<UpRunApp>) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
    };
    let Some(hwnd) = window_hwnd(window) else {
        return;
    };
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return;
    }
    let start_origin = window.bounds().origin;
    let scale = window.scale_factor();
    let target_x = rect.left
        + ((target_origin.x - start_origin.x).as_f32() * scale).round() as i32;
    let target_y = rect.top
        + ((target_origin.y - start_origin.y).as_f32() * scale).round() as i32;
    let start_x = rect.left;
    let start_y = rect.top;
    if target_x == start_x && target_y == start_y {
        return;
    }
    let hwnd = hwnd as isize;
    cx.spawn(async move |_this, cx| {
        let started = Instant::now();
        loop {
            let progress =
                (started.elapsed().as_secs_f32() * 1000.0 / OPEN_DURATION_MS as f32).min(1.0);
            let eased = 1.0 - (1.0 - progress).powi(5);
            let x = start_x + ((target_x - start_x) as f32 * eased).round() as i32;
            let y = start_y + ((target_y - start_y) as f32 * eased).round() as i32;
            unsafe {
                SetWindowPos(
                    hwnd as windows_sys::Win32::Foundation::HWND,
                    std::ptr::null_mut(),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                );
            }
            if progress >= 1.0 {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
        }
    })
    .detach();
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            let _ = cx.text_system().add_fonts(vec![Cow::Borrowed(
                include_bytes!("../assets/GoogleSansFlex.ttf").as_slice(),
            )]);

            let (preset, appearance) = load_config();
            gpui_material::init(theme_for(preset, appearance), cx);

            let initial_battery = sys::battery();
            let card_height = if initial_battery.is_some() {
                CARD_BATTERY_HEIGHT
            } else {
                CARD_PLAIN_HEIGHT
            };
            let outer = size(
                px(CARD_WIDTH + SHADOW_MARGIN * 2.0),
                px(card_height + SHADOW_MARGIN * 2.0),
            );
            let open_rise = if cfg!(windows) && !cx.reduce_motion() {
                OPEN_RISE
            } else {
                0.0
            };
            let (window_bounds, target_origin) = match cx.primary_display() {
                Some(display) => {
                    let visible = display.visible_bounds();
                    let target = point(
                        visible.origin.x + visible.size.width - outer.width - px(SCREEN_MARGIN),
                        visible.origin.y + visible.size.height - outer.height - px(SCREEN_MARGIN),
                    );
                    let start = point(target.x, target.y + px(open_rise));
                    (
                        WindowBounds::Windowed(Bounds {
                            origin: start,
                            size: outer,
                        }),
                        Some(target),
                    )
                }
                None => (WindowBounds::centered(None, outer, cx), None),
            };

            let options = WindowOptions {
                window_bounds: Some(window_bounds),
                titlebar: Some(TitlebarOptions {
                    title: Some("UpRun".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                focus: true,
                is_resizable: false,
                is_minimizable: false,
                is_movable: true,
                kind: WindowKind::PopUp,
                window_background: WindowBackgroundAppearance::Transparent,
                app_id: Some("uprun".to_string()),
                ..Default::default()
            };

            MaterialRoot::open_window(options, cx, move |window, cx| {
                cx.new(|cx| {
                    UpRunApp::new(
                        window,
                        cx,
                        preset,
                        appearance,
                        initial_battery,
                        target_origin,
                    )
                })
            })
            .detach_and_log_err(cx);
        });
}
