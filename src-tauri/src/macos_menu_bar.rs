//! macOS menu bar tray + borderless mini-player webview.

use tauri::{
    image::Image,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, PhysicalPosition, Rect, TitleBarStyle, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};

const MINI_LABEL: &str = "mini";

/// Menu bar tray asset: black-on-transparent PNG (template) derived from Moodist taskbar artwork.
const TRAY_ICON_PNG: &[u8] = include_bytes!("../icons/tray.png");

fn mini_webview_url(app: &tauri::AppHandle) -> WebviewUrl {
    // `dev_url` stays set in tauri.conf.json even for release; only use it in dev builds.
    if tauri::is_dev() {
        if let Some(dev_url) = app.config().build.dev_url.clone() {
            let mut u = dev_url;
            u.set_path("/menu-bar");
            u.set_query(None);
            u.set_fragment(None);
            return WebviewUrl::External(u);
        }
    }
    WebviewUrl::App("menu-bar/index.html".into())
}

fn monitor_scale(app: &tauri::AppHandle) -> f64 {
    app.primary_monitor()
        .ok()
        .flatten()
        .map(|m| m.scale_factor())
        .unwrap_or(2.0)
}

fn clamp_popover_position(
    app: &tauri::AppHandle,
    desired_x: i32,
    desired_y: i32,
    width: i32,
    height: i32,
) -> PhysicalPosition<i32> {
    let Some(monitor) = app
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| {
            app.monitor_from_point(desired_x as f64, desired_y as f64)
                .ok()
                .flatten()
        })
    else {
        return PhysicalPosition {
            x: desired_x,
            y: desired_y,
        };
    };

    let pos = monitor.position();
    let size = monitor.size();
    let margin = 8i32;
    let mon_w = size.width as i32;
    let mon_h = size.height as i32;

    let mut x = desired_x;
    let mut y = desired_y;

    let max_x = pos.x + mon_w - width - margin;
    let min_x = pos.x + margin;
    if x < min_x {
        x = min_x;
    }
    if x > max_x {
        x = max_x;
    }

    let max_y = pos.y + mon_h - height - margin;
    if y > max_y {
        y = max_y;
    }
    if y < pos.y + margin {
        y = pos.y + margin;
    }

    PhysicalPosition { x, y }
}

fn position_from_tray_rect(
    app: &tauri::AppHandle,
    rect: &Rect,
    width: i32,
    height: i32,
) -> PhysicalPosition<i32> {
    let scale = monitor_scale(app);
    let pos = rect.position.to_physical::<i32>(scale);
    let sz = rect.size.to_physical::<u32>(scale);
    let tray_w = sz.width as f64;
    let tray_x = pos.x;
    let tray_y = pos.y;
    let tray_h = sz.height as i32;

    let desired_x = (tray_x as f64 + tray_w * 0.5 - width as f64 * 0.5).round() as i32;
    let desired_y = tray_y + tray_h + 2;
    clamp_popover_position(app, desired_x, desired_y, width, height)
}

fn position_top_right_fallback(app: &tauri::AppHandle, width: i32, height: i32) -> PhysicalPosition<i32> {
    let Some(monitor) = app.primary_monitor().ok().flatten() else {
        return PhysicalPosition { x: 40, y: 40 };
    };
    let pos = monitor.position();
    let size = monitor.size();
    let mon_w = size.width as i32;
    let margin = 12;
    let desired_x = pos.x + mon_w - width - margin;
    let desired_y = pos.y + margin + 22;
    clamp_popover_position(app, desired_x, desired_y, width, height)
}

fn ensure_mini_window(app: &tauri::AppHandle, anchor: Option<&Rect>) -> tauri::Result<tauri::WebviewWindow> {
    const W: f64 = 300.0;
    const H: f64 = 132.0;
    const W_I: i32 = W as i32;
    const H_I: i32 = H as i32;

    if let Some(w) = app.get_webview_window(MINI_LABEL) {
        let position = if let Some(rect) = anchor {
            position_from_tray_rect(app, rect, W_I, H_I)
        } else {
            position_top_right_fallback(app, W_I, H_I)
        };
        let _ = w.set_position(tauri::Position::Physical(position));
        return Ok(w);
    }

    let url = mini_webview_url(app);
    let mut builder = WebviewWindowBuilder::new(app, MINI_LABEL, url)
        .title("Moodist")
        .inner_size(W, H)
        .min_inner_size(W, H)
        .max_inner_size(W, H)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .shadow(true);

    builder = builder.title_bar_style(TitleBarStyle::Transparent);

    let mini = builder.build()?;

    let position = if let Some(rect) = anchor {
        position_from_tray_rect(app, rect, W_I, H_I)
    } else {
        position_top_right_fallback(app, W_I, H_I)
    };
    let _ = mini.set_position(tauri::Position::Physical(position));

    let mini_for_blur = mini.clone();
    mini.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            let _ = mini_for_blur.hide();
        }
    });

    Ok(mini)
}

fn toggle_mini_popover(app: &tauri::AppHandle, tray_rect: Option<Rect>) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window(MINI_LABEL) {
        if w.is_visible().unwrap_or(false) {
            w.hide()?;
            return Ok(());
        }
        let position = if let Some(ref rect) = tray_rect {
            position_from_tray_rect(app, rect, 300, 132)
        } else {
            position_top_right_fallback(app, 300, 132)
        };
        let _ = w.set_position(tauri::Position::Physical(position));
        w.show()?;
        w.set_focus()?;
        let _ = app.emit_to(MINI_LABEL, "mini-player:focused", ());
        let _ = app.emit_to("main", "mini-player:request-sync", ());
        return Ok(());
    }

    let mini = ensure_mini_window(app, tray_rect.as_ref())?;
    mini.show()?;
    mini.set_focus()?;
    let _ = app.emit_to(MINI_LABEL, "mini-player:focused", ());
    let _ = app.emit_to("main", "mini-player:request-sync", ());
    Ok(())
}

pub fn setup_menu_bar(app: &tauri::AppHandle) -> tauri::Result<()> {
    let icon = Image::from_bytes(TRAY_ICON_PNG)?;

    let app_handle = app.clone();
    TrayIconBuilder::with_id("moodist-menu")
        .tooltip("Moodist")
        .icon(icon)
        .icon_as_template(true)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(move |_tray, event| {
            if let TrayIconEvent::Click {
                button,
                button_state,
                rect,
                ..
            } = event
            {
                if button == MouseButton::Left && button_state == MouseButtonState::Up {
                    let _ = toggle_mini_popover(&app_handle, Some(rect));
                }
            }
        })
        .build(app)?;

    Ok(())
}
