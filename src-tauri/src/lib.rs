//! The start of the app, and the list of commands the interface can call.
//! How everything fits together is in `docs/architecture.md`.

// A long test is a list of examples.
#![cfg_attr(test, allow(clippy::too_many_lines))]

// What the whole app shares
#[macro_use]
mod macros;
pub mod autostart;
pub mod backup;
pub mod browser;
mod carried;
pub mod crash;
mod days;
pub mod db;
pub mod error;
pub mod extensions;
mod family;
mod keychain;
pub mod maptiles;
pub mod messages;
pub mod opening;
pub mod power;
pub mod preferences;
pub mod progress;
mod running;
pub mod state;
#[cfg(desktop)]
mod status;
pub mod trash;
pub mod update;
pub mod window;

// Wikipedia, Wikidata and other services
pub mod accounts;
pub mod archive;
pub mod cite;
pub mod grants;
pub mod history;
pub mod iabot;
pub mod images;
pub mod links;
pub mod linkstart;
pub mod oauth;
pub mod pageaction;
pub mod quarry;
pub mod release;
pub mod wditem;
pub mod wdlang;
pub mod wdtime;
pub mod wdwrite;
pub mod wiki;
pub mod wikidata;

// AI
pub mod ai;
pub mod aitools;
pub mod assistant;
pub mod chat;
pub mod claude_code;
pub mod claude_limit;
pub mod codex;
pub mod conversations;
pub mod copied;
pub mod copilot;
pub mod followai;
pub mod ollama;
mod openai;
pub mod openrouter;
pub mod quarryai;
pub mod risk;
pub mod rulewrite;

// Tasks: their rules, lists and results
pub mod awb;
pub mod bz2;
pub mod customs;
pub mod dump;
pub mod dumpsearch;
pub mod habits;
pub mod inline;
pub mod listtools;
pub mod pagesets;
pub mod problemlist;
pub mod program;
pub mod rules;
pub mod sources;
pub mod table;
pub mod templatehelp;
pub mod templatepage;
pub mod templates;
pub mod tidy;
pub mod typoscan;
pub mod visual;
pub mod websearch;
pub mod wikidate;
pub mod wording;
pub mod workbench;

// The other screens
pub mod abroad;
pub mod article;
pub mod assessment;
pub mod check;
pub mod checklist;
pub mod claimcheck;
pub mod claims;
pub mod classes;
pub mod disambig;
pub mod five;
pub mod fiveai;
pub mod follow;
pub mod help;
pub mod ideas;
pub mod reminder;
pub mod sentences;
pub mod talk;
pub mod talktext;
pub mod talkyears;
pub mod translate;
pub mod vandal;
pub mod vandalfilter;
pub mod vandaluser;
pub mod versions;
pub mod wikify;

// Text: looking through it, comparing and checking
pub mod merge;
pub mod proposal;
#[cfg(test)]
mod robust;
pub mod scan;
pub mod signals;
pub mod source;

use state::AppState;
use std::sync::Mutex;
use tauri::Manager;

/// What nearly every function returns: a value, or a message for the user in English. The interface translates it.
type Res<T> = Result<T, error::Error>;

/// The window of the app, and with more of them the one you used last. Not with `get_webview_window`: that finds nothing while a website is in a tab.
#[cfg(desktop)]
fn main_window(app: &tauri::AppHandle) -> Option<tauri::Window> {
    window::labels().iter().find_map(|l| app.get_window(l))
}
#[cfg(mobile)]
fn main_window(app: &tauri::AppHandle) -> Option<tauri::WebviewWindow> {
    window::labels()
        .iter()
        .find_map(|l| app.get_webview_window(l))
}

/// Starts the app: opens the database, and says which functions the interface may call.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(clippy::too_many_lines)] // mostly the list of commands
pub fn run() {
    let context = tauri::generate_context!();
    #[cfg(desktop)]
    if opening::handed_over(&context.config().identifier) {
        return;
    }
    #[cfg(desktop)]
    if let Some(folder) = opening::data_folder(&context.config().identifier) {
        crash::folder(&folder);
    }
    crash::watch();
    let builder = tauri::Builder::default().manage(opening::Asked::default());
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_notification::init());
    builder
        // Without its script for links: that also runs in the frames of extensions, where it takes a click and then fails.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        // A window of the app only ever shows the app itself; a website opens in the browser. IABot and Quarry have a window of their own.
        .plugin(
            tauri::plugin::Builder::<_, ()>::new("stay")
                .on_navigation(|w, u| !window::is_app(w.label()) || browser::stays(u))
                .build(),
        )
        // The documents of extensions for pages. Not on the main thread: the database can be busy.
        .register_asynchronous_uri_scheme_protocol(
            extensions::web::SCHEME,
            |context, request, answer| {
                let app = context.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    answer.respond(extensions::web::serve(&app, &request));
                });
            },
        )
        .on_window_event(window::happened)
        .setup(|app| {
            window::first(app.handle())?;
            let map = match std::env::var_os("WIKIMANITAS_DATA") {
                Some(p) => p.into(),
                None => app.path().app_data_dir()?,
            };
            std::fs::create_dir_all(&map)?;
            crash::folder(&map);
            // Drafts and settings are for this user only.
            #[cfg(unix)]
            let _ =
                std::fs::set_permissions(&map, std::os::unix::fs::PermissionsExt::from_mode(0o700));
            let workdir = map.join("claude-workdir");
            std::fs::create_dir_all(&workdir)?;
            #[cfg(target_os = "android")]
            keyring_core::set_default_store(android_native_keyring_store::Store::new()?);
            let (db, place) = backup::open(&map);
            app.manage(place);
            accounts::take_over(&db);
            let _ = habits::load(&db);
            let _ = wording::load(&db);
            app.manage(AppState {
                db: Mutex::new(db),
                busy: false.into(),
                working: 0.into(),
                stop: false.into(),
                paused: false.into(),
                saving: Default::default(),
                workdir,
                session: Default::default(),
                login: Default::default(),
                last: Default::default(),
                stopswitch: Default::default(),
                iabot: Default::default(),
                iabot_to: Default::default(),
                quarry: Default::default(),
            });
            app.manage(update::Updates::default());
            update::started(app.handle());
            // The keychain can be slow, so the window does not wait for it.
            std::thread::spawn(preferences::forget_archive_keys);
            power::watch(app.handle().clone());
            backup::watch(app.handle().clone());
            #[cfg(desktop)]
            workbench::schedule::watch(app.handle().clone());
            #[cfg(desktop)]
            opening::started(app.handle(), &map);
            #[cfg(desktop)]
            status::watch(app.handle().clone(), &map);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // What the whole app shares
            autostart::autostart,
            autostart::autostart_set,
            backup::backup_choose,
            backup::backup_restore,
            backup::backup_save,
            backup::backups,
            backup::trouble,
            browser::open_address,
            browser::open_source,
            browser::open_web,
            browser::open_wiki,
            crash::crash_forget,
            crash::crash_last,
            extensions::extension_check,
            extensions::extension_choose,
            extensions::extension_install,
            extensions::extension_on,
            extensions::extension_places,
            extensions::extension_remove,
            extensions::extension_run,
            extensions::capture::extension_capture,
            extensions::catalog::extension_catalog,
            extensions::catalog::extension_download,
            extensions::catalog::extension_updates,
            extensions::sites::extension_cookie_set,
            extensions::sites::extension_cookies,
            extensions::sites::extension_site,
            extensions::sites::extension_site_close,
            extensions::web::extension_fetch,
            extensions::web::extension_store,
            extensions::web::extension_stored,
            extensions::wikiscripts::wikiscripts,
            extensions::wikiscripts::wikiscripts_choose,
            extensions::wikiscripts::wikiscripts_update,
            extensions::extensions,
            messages::message,
            messages::message_read,
            opening::pages_asked,
            power::computer_off,
            power::startup,
            preferences::save_settings,
            preferences::secret_set,
            preferences::secret_status,
            preferences::settings,
            preferences::favourites,
            preferences::favourites_save,
            preferences::sentence_choice,
            preferences::sentence_choice_save,
            preferences::uilanguage,
            preferences::wiki_add,
            state::stop,
            state::pause,
            progress::notify,
            state::stopswitch,
            state::stopswitch_reset,
            update::app_version,
            update::news,
            update::news_seen,
            update::update_check,
            update::update_install,
            window::tabs,
            window::window_busy,
            window::window_close,
            window::window_work,
            window::tabs_save,
            window::window_find,
            window::window_keys,
            window::window_open,
            // Wikipedia, Wikidata and other services
            accounts::account_browser,
            accounts::account_check,
            accounts::account_login,
            accounts::account_oauth,
            accounts::account_oauth_stop,
            accounts::account_remove,
            accounts::account_use,
            accounts::accounts,
            grants::account_missing,
            grants::grant_names,
            cite::cite,
            cite::cite_known,
            cite::cite_merge,
            cite::outside_links,
            cite::outside_notes,
            history::page_history,
            history::revision_text,
            iabot::iabot_check,
            #[cfg(desktop)]
            iabot::iabot_close,
            #[cfg(desktop)]
            iabot::iabot_do,
            iabot::iabot_open,
            #[cfg(desktop)]
            iabot::iabot_show,
            images::images_find,
            pageaction::page_action,
            talk::talk_draft,
            talk::talk_load,
            talk::talk_look,
            talk::talk_place,
            talk::talk_seen,
            talkyears::talk_archive,
            talkyears::talk_years,
            table::table_load,
            table::table_look,
            quarry::quarry_look,
            quarry::quarry_run,
            quarry::quarry_sql,
            quarryai::quarry_write,
            wditem::wd_claim,
            wditem::wd_claim_remove,
            wditem::wd_link,
            wditem::wd_names,
            wditem::wd_whole,
            maptiles::map_place,
            maptiles::map_tile,
            wdtime::wd_time,
            wdwrite::wd_add,
            wdwrite::wd_candidates,
            wdwrite::wd_compare,
            wdwrite::wd_new,
            wdwrite::wd_property,
            wdwrite::wd_revert,
            wdwrite::wd_set,
            wikidata::wd_ai,
            wikidata::wd_check,
            wikidata::wd_find,
            wikidata::wd_item,
            wikidata::wd_labels,
            // AI
            assistant::claude_status,
            claude_limit::claude_limits,
            assistant::codex_status,
            assistant::copilot_status,
            assistant::ollama_status,
            openrouter::openrouter_check,
            openrouter::openrouter_connect,
            chat::chat_ask,
            chat::chat_stop,
            chat::talk_post,
            conversations::chat_delete,
            conversations::chat_load,
            conversations::chat_restore,
            conversations::chat_save,
            conversations::chats,
            reminder::reminder_done,
            reminder::reminder_save,
            reminder::reminders,
            trash::trash,
            trash::trash_delete,
            trash::trash_empty,
            trash::trash_restore,
            risk::rule_risk,
            rulewrite::rule_write,
            // Tasks: their rules, lists and results
            dumpsearch::choose_dump,
            dumpsearch::dump_search,
            linkstart::link_starts,
            listtools::list_choose,
            listtools::list_last,
            listtools::list_purge,
            listtools::list_targets,
            templatehelp::template_build,
            templatehelp::template_find,
            templatehelp::template_info,
            templatehelp::template_spot,
            templatehelp::title_find,
            templatepage::template_code,
            templatepage::template_describe,
            templatepage::template_example,
            templatepage::template_fill,
            templatepage::template_uses,
            websearch::websearch_open,
            websearch::websearch_take,
            workbench::address::address_task,
            workbench::approve::page_approve,
            workbench::compute::example,
            workbench::compute::page_text,
            workbench::compute::rule_check,
            workbench::compute::rule_examples,
            workbench::compute::trial,
            workbench::export::exportfile,
            workbench::figures::figures,
            workbench::figures::figures_look,
            workbench::figures::figures_fetch,
            workbench::groups::group_approve,
            workbench::groups::group_pages,
            workbench::groups::group_put_back,
            workbench::groups::group_reject,
            workbench::groups::groups,
            workbench::groups::page_causes,
            workbench::list::list_build,
            workbench::list::list_combine,
            workbench::list::list_filter,
            workbench::list::list_first,
            workbench::list::list_paste,
            workbench::list::list_reverse,
            workbench::list::list_sort,
            workbench::list::list_split,
            workbench::list::list_suggest,
            workbench::list::list_talk,
            workbench::list::pages_again,
            workbench::log::log,
            workbench::log::log_export,
            workbench::log::published_last,
            workbench::page::link_settle,
            workbench::page::open_page,
            workbench::page::page,
            workbench::page::page_draft,
            workbench::page::page_link_settle,
            workbench::page::page_notes,
            workbench::page::page_rules,
            workbench::page::page_status,
            workbench::page::pages,
            workbench::problems::problemlist_finish,
            workbench::problems::problemlist_load,
            workbench::queue::autosave,
            workbench::queue::preparing,
            workbench::removed::list_remove,
            workbench::removed::list_removed,
            workbench::removed::list_restore,
            workbench::revert::log_undone,
            workbench::revert::page_revert,
            workbench::revert::task_revert,
            workbench::sample::task_checks,
            workbench::sample::trial_close,
            workbench::sample::trial_start,
            workbench::undone::undone_seen,
            workbench::rulesets::ruleset,
            workbench::rulesets::ruleset_delete,
            workbench::rulesets::ruleset_export,
            workbench::rulesets::ruleset_import,
            workbench::rulesets::ruleset_rename,
            workbench::rulesets::ruleset_save,
            workbench::rulesets::rulesets,
            workbench::schedule::schedule_account,
            workbench::schedule::schedule_now,
            workbench::schedule::schedule_on,
            workbench::schedule::schedule_pages,
            workbench::schedule::schedule_remove,
            workbench::schedule::schedule_running,
            workbench::schedule::schedule_save,
            workbench::schedule::schedules,
            workbench::single::single_help,
            workbench::single::single_open,
            workbench::single::page_move,
            workbench::single::single_follow,
            workbench::storage::storage,
            workbench::storage::storage_cleanup,
            workbench::storage::summaries,
            workbench::tasks::fixes,
            workbench::tasks::importfile,
            workbench::tasks::overview,
            workbench::tasks::task_delete,
            workbench::tasks::task_insight,
            workbench::tasks::task_list,
            workbench::tasks::task_new,
            workbench::tasks::task_save,
            workbench::tasks::tasks,
            workbench::typos::typo_info,
            workbench::typos::typo_load,
            // The other screens
            release::versions_released,
            versions::versions_add,
            versions::versions_daily,
            versions::versions_saved,
            versions::versions_item,
            versions::versions_list,
            five::five_done,
            fiveai::five_ai,
            five::five_fate,
            five::five_find,
            five::five_keep,
            five::five_kept,
            help::help_ask,
            abroad::abroad_compare,
            abroad::abroad_facts,
            abroad::abroad_languages,
            article::article,
            article::article_chat,
            article::article_check,
            article::article_category,
            article::article_delete,
            article::article_example,
            article::article_footnote,
            article::article_new,
            article::article_outline,
            article::article_proposal,
            article::article_publish,
            article::article_move,
            article::article_save,
            article::article_source,
            article::article_source_delete,
            article::article_source_set,
            article::article_translation,
            article::articles,
            assessment::assess,
            assessment::assess_ai,
            assessment::assess_source,
            assessment::points_solved,
            wikify::wikify_points,
            wikify::wikify_months,
            tidy::reference_list_for,
            claimcheck::claim_all,
            claimcheck::claim_at,
            claimcheck::claim_check,
            claimcheck::claim_count,
            claimcheck::claim_source,
            claimcheck::claims_judged,
            check::check_text,
            check::check_titles,
            ideas::idea_places,
            ideas::ideas_abroad,
            ideas::ideas_linked,
            ideas::ideas_page,
            sentences::approve,
            sentences::counts,
            sentences::find,
            sentences::list,
            sentences::make_proposals,
            sentences::open_link,
            sentences::reject_sentence,
            sentences::requeue,
            sentences::sentence_draft,
            sentences::sentence_revert,
            sentences::sentences_insight,
            sentences::usage,
            sentences::verify,
            habits::habits,
            wording::wording,
            wording::wording_ask,
            wording::wording_save,
            browser::report_problem,
            translate::importing::translate_import_ask,
            translate::importing::translate_import_check,
            translate::translate_ai,
            translate::translate_check,
            translate::translate_delete,
            translate::translate_categories,
            translate::translate_example,
            translate::translate_new,
            translate::translate_publish,
            translate::translate_save,
            translate::translate_title,
            translate::translation,
            translate::translations,
            follow::follow_news,
            follow::notices_list,
            follow::notices_read,
            follow::patrol,
            follow::watch_changes,
            follow::watch_diff,
            follow::watch_everywhere,
            follow::watch_remove,
            follow::watch_seen,
            follow::watch_state,
            follow::watch_titles,
            followai::watch_sort,
            followai::watch_tick,
            vandal::page_preview,
            vandal::thanked,
            vandal::vandal_ai,
            vandal::vandal_contributions,
            vandal::vandal_fetch,
            vandal::vandal_message,
            vandal::vandal_newer,
            vandal::vandal_preview,
            vandal::vandal_revert,
            vandal::vandal_seen,
            vandal::vandal_summary,
            vandal::vandal_thank,
            vandal::vandal_undo,
            vandal::vandal_user,
            vandal::vandal_view,
            vandalfilter::vandal_tags,
            vandaluser::vandal_by,
            vandaluser::vandal_past,
            visual::visual_edit,
            visual::visual_merge,
            visual::visual_show,
        ])
        .build(context)
        .expect("WikiManitas could not start")
        .run(|_app, _event| {
            #[cfg(desktop)]
            if let tauri::RunEvent::Exit = _event {
                status::end();
                update::install::at_exit(_app);
            }
            // macOS gives an address to the app that is open, and not as an argument.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = _event {
                opening::ask(_app, urls.iter().map(|u| u.to_string()).collect());
            }
        });
}
