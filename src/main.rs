use cat_smf_editor::host as ffi;
mod app;
mod cursor;
#[path = "../../cat-plugin-player/shared/first_instrument_install.rs"]
mod first_instrument_install;
mod frame_trace;
#[path = "../../cat-plugin-player/shared/main_reached.rs"]
mod main_reached;
mod play;
mod player;
mod store;
mod view;

fn main() -> eframe::Result<()> {
    let log = store::config::directory()
        .map(|directory| directory.join("startup.log"))
        .ok_or_else(|| "LOCALAPPDATA is unavailable".to_owned());
    main_reached::report(main_reached::since_process_creation_ms(), log);
    cat_smf_editor::startup_trace::init();
    frame_trace::init();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        store::error_log::write("panic", &info.to_string());
        previous(info);
    }));
    let result = run();
    if let Err(error) = &result {
        store::error_log::write("startup", &error.to_string());
    }
    result
}

fn run() -> eframe::Result<()> {
    let arguments = cat_smf_editor::i18n::arguments(
        std::env::args_os().skip(1),
        cat_smf_editor::i18n::os_language(),
    )
    .and_then(|(rest, language)| {
        cat_smf_editor::i18n::initialize(language)?;
        store::cli::parse(rest)
    });
    let (player, mid, render) = match arguments {
        Ok(store::cli::Arguments::Run { player, mid }) => (player, mid, None),
        Ok(store::cli::Arguments::Render(render)) => (None, None, Some(render)),
        Ok(store::cli::Arguments::Help) => {
            println!("{}", store::cli::USAGE);
            return Ok(());
        }
        Err(error) => {
            store::error_log::write("arguments", &error);
            eprintln!("{error}\n{}", store::cli::USAGE);
            std::process::exit(2);
        }
    };
    let cache = cat_smf_editor::storage_paths::cache_directory()
        .ok_or_else(|| eframe::Error::AppCreation("Cache directory unavailable".into()))?;
    {
        let _span = cat_smf_editor::startup_trace::span("surge_data_home");
        // SAFETY: no GUI, plugin library, or application worker has started yet.
        if let Err(error) = unsafe { cat_smf_editor::surge_data_home::before_threads(&cache) } {
            store::error_log::write("surge-data-home", &error);
        }
    }
    let _native_library = {
        let _span = cat_smf_editor::startup_trace::span("native_library");
        cat_smf_editor::native_library::load_at(&cache).map_err(eframe::Error::AppCreation)?
    };
    if let Some(render) = render {
        if let Err(error) = play::render_wav::run(render) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    view::drums::prepare_catalog_in_background();
    let mut app = app::App::bootstrap(player, mid);
    app.lifecycle.enable_native_cache_cleanup(cache);
    let _settings_span = cat_smf_editor::startup_trace::span("window_settings");
    let settings = crate::store::config::directory()
        .ok_or_else(|| "LOCALAPPDATA is unavailable".to_owned())
        .and_then(|directory| store::settings::Settings::open(&directory));
    let settings_error = settings.as_ref().err().cloned();
    let settings = settings.unwrap_or_default();
    drop(_settings_span);
    app.voicevox.port = settings.voicevox_port;
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut options = eframe::NativeOptions {
        viewport: settings.viewport(),
        ..Default::default()
    };
    #[cfg(windows)]
    view::alt_f4::hook(&mut options);
    eframe::run_native(
        "cat-smf-editor",
        options,
        Box::new(move |cc| {
            let app = app.attach(cc, settings_error);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
#[path = "../../cat-plugin-player/shared/egui_frame.rs"]
mod egui_frame;
#[cfg(test)]
mod test_support;
