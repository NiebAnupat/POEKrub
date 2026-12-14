#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use poekrub_evaluation::{
    build_regex_preset, compute_pob_diff, decode_pob_code, evaluate_waystone, LedgerRepository,
    NetWorthSummary, PobItemDiff, RegexPreset, WaystoneReport,
};
use poekrub_log_watcher::{ClientLogEvent, ClientLogTailer};
use poekrub_matcher::MatcherIndex;
use poekrub_parser::{parse_clipboard_item, ParsedItem};
use poekrub_platform_capture::{CaptureRegion, IScreenCaptureProvider, PipeWirePortalCapture};
use poekrub_platform_clipboard::{auto_select_clipboard, IClipboardProvider};
use poekrub_platform_hotkeys::{
    default_bindings, GlobalShortcutsPortalProvider, HotkeyBinding, IHotkeyProvider,
};
use poekrub_platform_input::{auto_select_injector, IInputInjector};
use poekrub_platform_ocr::{
    extract_non_copyable_offers, parse_ocr_price_rows, IOcrProvider, OcrLine, OcrPreprocessConfig,
    OcrResult, TesseractOcrProvider,
};
use poekrub_platform_windowing::{GnomePointerOverlayPresenter, IOverlayPresenter, SecondMonitorPresenter};
use poekrub_pricing::{CurrencyRates, OcrPricedItem, PriceRepository, PriceResult, PricingEngine};
use poekrub_trade_client::OfficialTradeClient;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

struct AppState {
    pricing: PricingEngine<OfficialTradeClient>,
    ledger: LedgerRepository,
    injector: Box<dyn IInputInjector>,
    clipboard: Box<dyn IClipboardProvider>,
    hotkeys: Box<dyn IHotkeyProvider>,
    presenter: Box<dyn IOverlayPresenter>,
    capture: Box<dyn IScreenCaptureProvider>,
    ocr: Box<dyn IOcrProvider>,
    log_tailer: Mutex<Option<ClientLogTailer>>,
}

impl AppState {
    fn bootstrap(no_overlay_mode: bool) -> Self {
        let items_raw = include_str!("../../data/items.ndjson");
        let stats_raw = include_str!("../../data/stats.ndjson");
        let matcher = MatcherIndex::from_ndjson(items_raw, stats_raw)
            .expect("embedded NDJSON dictionaries must be valid");
        let price_repo = PriceRepository::open_in_memory().expect("sqlite price repo");
        let ledger = LedgerRepository::open_in_memory().expect("sqlite ledger");
        let pricing = PricingEngine::new(
            price_repo,
            matcher,
            OfficialTradeClient::default(),
            CurrencyRates::default(),
        );
        let _ = pricing.seed_default_snapshots("Standard");
        let _ = pricing.seed_default_snapshots("Dawn of the Hunt");

        let presenter: Box<dyn IOverlayPresenter> = if no_overlay_mode {
            Box::new(SecondMonitorPresenter::default())
        } else {
            Box::new(GnomePointerOverlayPresenter)
        };

        Self {
            pricing,
            ledger,
            injector: auto_select_injector(),
            clipboard: auto_select_clipboard(),
            hotkeys: Box::new(GlobalShortcutsPortalProvider),
            presenter,
            capture: Box::new(PipeWirePortalCapture),
            ocr: Box::new(TesseractOcrProvider),
            log_tailer: Mutex::new(None),
        }
    }
}

#[tauri::command]
async fn trigger_hover_price_check(
    state: State<'_, AppState>,
    league: String,
    roll_tolerance_pct: f64,
    advanced_tiers: bool,
) -> Result<PriceResult, String> {
    let pointer = state.presenter.query_pointer().await.ok();
    state
        .injector
        .send_copy_shortcut(advanced_tiers)
        .await
        .map_err(|e| e.to_string())?;
    tokio::time::sleep(std::time::Duration::from_millis(65)).await;

    let raw = state
        .clipboard
        .read_text()
        .await
        .map_err(|e| e.to_string())?;
    let parsed = parse_clipboard_item(&raw).map_err(|e| e.to_string())?;
    let result = state
        .pricing
        .price_item(&parsed, &league, roll_tolerance_pct)
        .await
        .map_err(|e| e.to_string())?;

    if let Some(coords) = pointer {
        let _ = state
            .presenter
            .position_overlay("POEKrub Overlay", coords)
            .await;
    }
    Ok(result)
}

#[tauri::command]
async fn price_check_raw(
    state: State<'_, AppState>,
    raw_text: String,
    league: String,
    roll_tolerance_pct: f64,
) -> Result<(ParsedItem, PriceResult), String> {
    let parsed = parse_clipboard_item(&raw_text).map_err(|e| e.to_string())?;
    let priced = state
        .pricing
        .price_item(&parsed, &league, roll_tolerance_pct)
        .await
        .map_err(|e| e.to_string())?;
    Ok((parsed, priced))
}

#[tauri::command]
fn analyze_waystone_raw(raw_text: String) -> Result<WaystoneReport, String> {
    let parsed = parse_clipboard_item(&raw_text).map_err(|e| e.to_string())?;
    Ok(evaluate_waystone(&parsed))
}

#[tauri::command]
fn create_regex_preset(
    id: String,
    label: String,
    category: String,
    include_terms: Vec<String>,
    exclude_terms: Vec<String>,
) -> RegexPreset {
    let inc: Vec<&str> = include_terms.iter().map(String::as_str).collect();
    let exc: Vec<&str> = exclude_terms.iter().map(String::as_str).collect();
    build_regex_preset(id, label, category, &inc, &exc)
}

#[tauri::command]
fn compute_pob_item_diff(pob_code: String, raw_item_text: String) -> Result<PobItemDiff, String> {
    let summary = decode_pob_code(&pob_code).map_err(|e| e.to_string())?;
    let parsed = parse_clipboard_item(&raw_item_text).map_err(|e| e.to_string())?;
    Ok(compute_pob_diff(&summary, &parsed))
}

#[tauri::command]
fn record_trade_entry(
    state: State<'_, AppState>,
    item_name: String,
    counterparty: String,
    direction: String,
    exalted_amount: f64,
    divine_amount: f64,
    chaos_amount: f64,
    session_hours: f64,
) -> Result<NetWorthSummary, String> {
    state
        .ledger
        .record_trade(
            &item_name,
            &counterparty,
            &direction,
            exalted_amount,
            divine_amount,
            chaos_amount,
        )
        .map_err(|e| e.to_string())?;
    state
        .ledger
        .summarize_session(session_hours)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn send_trade_macro(state: State<'_, AppState>, command: String) -> Result<(), String> {
    state
        .injector
        .send_chat_command(&command)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn inject_search_regex(state: State<'_, AppState>, pattern: String) -> Result<(), String> {
    state
        .injector
        .send_search_regex(&pattern)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn attach_client_log(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let tailer = ClientLogTailer::new(PathBuf::from(path), false).map_err(|e| e.to_string())?;
    let mut guard = state.log_tailer.lock().map_err(|e| e.to_string())?;
    *guard = Some(tailer);
    Ok(())
}

#[tauri::command]
fn poll_client_log(state: State<'_, AppState>) -> Result<Vec<ClientLogEvent>, String> {
    let mut guard = state.log_tailer.lock().map_err(|e| e.to_string())?;
    match guard.as_mut() {
        Some(tailer) => tailer.poll_events().map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    }
}

#[tauri::command]
async fn register_default_hotkeys(state: State<'_, AppState>) -> Result<Vec<HotkeyBinding>, String> {
    let bindings = default_bindings();
    state
        .hotkeys
        .register(&bindings)
        .await
        .map_err(|e| e.to_string())?;
    Ok(bindings)
}

#[tauri::command]
async fn refresh_price_snapshots(
    state: State<'_, AppState>,
    league: String,
) -> Result<usize, String> {
    state
        .pricing
        .sync_live_snapshots(&league)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn price_ocr_lines(
    state: State<'_, AppState>,
    lines: Vec<String>,
    league: String,
    high_value_threshold_ex: f64,
) -> Result<Vec<OcrPricedItem>, String> {
    let ocr = OcrResult {
        provider: "manual-or-sample".into(),
        lines: lines
            .into_iter()
            .map(|text| OcrLine {
                text,
                confidence: 1.0,
            })
            .collect(),
        raw_text: String::new(),
    };
    let rows = parse_ocr_price_rows(&ocr);
    let mut priced = Vec::with_capacity(rows.len());
    for row in rows {
        let item = state
            .pricing
            .price_ocr_row(
                &row.raw_text,
                &row.item_name,
                row.stack_count,
                row.gem_level,
                row.tribute_cost,
                &league,
                high_value_threshold_ex,
            )
            .map_err(|e| e.to_string())?;
        priced.push(item);
    }
    Ok(priced)
}

#[tauri::command]
async fn scan_live_ocr_prices(
    state: State<'_, AppState>,
    region: CaptureRegion,
    league: String,
    high_value_threshold_ex: f64,
) -> Result<Vec<OcrPricedItem>, String> {
    let frame = state
        .capture
        .capture_region(region)
        .await
        .map_err(|e| e.to_string())?;
    let ocr = state
        .ocr
        .recognize(&frame, &OcrPreprocessConfig::default())
        .await
        .map_err(|e| e.to_string())?;
    let rows = parse_ocr_price_rows(&ocr);
    let mut priced = Vec::with_capacity(rows.len());
    for row in rows {
        let item = state
            .pricing
            .price_ocr_row(
                &row.raw_text,
                &row.item_name,
                row.stack_count,
                row.gem_level,
                row.tribute_cost,
                &league,
                high_value_threshold_ex,
            )
            .map_err(|e| e.to_string())?;
        priced.push(item);
    }
    Ok(priced)
}

#[tauri::command]
fn set_overlay_hud_mode(
    window: tauri::WebviewWindow,
    enabled: bool,
    click_through: bool,
) -> Result<(), String> {
    window
        .set_always_on_top(true)
        .map_err(|e| e.to_string())?;
    window
        .set_fullscreen(enabled)
        .map_err(|e| e.to_string())?;
    window
        .set_ignore_cursor_events(enabled && click_through)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn scan_ocr_region(
    state: State<'_, AppState>,
    region: CaptureRegion,
) -> Result<Vec<(String, Option<u32>)>, String> {
    let frame = state
        .capture
        .capture_region(region)
        .await
        .map_err(|e| e.to_string())?;
    let ocr = state
        .ocr
        .recognize(&frame, &OcrPreprocessConfig::default())
        .await
        .map_err(|e| e.to_string())?;
    Ok(extract_non_copyable_offers(&ocr))
}

fn main() {
    let no_overlay = std::env::args().any(|a| a == "--no-overlay");
    let state = AppState::bootstrap(no_overlay);

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            trigger_hover_price_check,
            price_check_raw,
            analyze_waystone_raw,
            create_regex_preset,
            compute_pob_item_diff,
            record_trade_entry,
            send_trade_macro,
            inject_search_regex,
            attach_client_log,
            poll_client_log,
            register_default_hotkeys,
            refresh_price_snapshots,
            price_ocr_lines,
            scan_live_ocr_prices,
            set_overlay_hud_mode,
            scan_ocr_region,
        ])
        .run(tauri::generate_context!())
        .expect("error while running POEKrub Tauri application");
}
