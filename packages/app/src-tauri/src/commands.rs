//! 集中管理所有 Tauri 命令注册
//!
//! 这个模块将所有分散在各个模块中的 Tauri 命令汇总到一个地方，
//! 使 `lib.rs` 更加简洁，同时方便统一管理和查找命令。

use crate::{
    app_config, command_manager, data_manager, extension, file_command_manager, file_search,
    plugin, plugin_api, shortcut_manager, sync, system_commands, toast_overlay, tray_manager,
    unified_launch_manager, usage_tracker, window_manager,
};

/// 生成包含所有 Tauri 命令的 invoke handler
pub fn get_invoke_handler(
) -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        // Basic
        greet,
        // Unified launch manager
        unified_launch_manager::get_all_launchable_items,
        // Window manager
        window_manager::acquire_window_close_lock,
        window_manager::release_window_close_lock,
        window_manager::close_main_window,
        window_manager::show_main_window_cmd,
        window_manager::resize_main_window,
        toast_overlay::show_toast_overlay,
        // Tray manager
        tray_manager::set_tray_visibility,
        tray_manager::is_tray_visible,
        // Shortcut manager
        shortcut_manager::commands::get_shortcuts,
        shortcut_manager::commands::add_shortcut,
        shortcut_manager::commands::remove_shortcut,
        shortcut_manager::commands::set_toggle_shortcut,
        shortcut_manager::commands::get_toggle_shortcut,
        shortcut_manager::commands::set_detach_window_shortcut,
        shortcut_manager::commands::get_detach_window_shortcut,
        shortcut_manager::commands::set_shortcut_recording,
        // File command manager
        file_command_manager::get_file_commands,
        file_command_manager::add_file_commands,
        file_command_manager::remove_file_command,
        // File search
        file_search::get_file_search_status,
        file_search::search_files,
        file_search::open_file_search_result,
        file_search::read_file_text_preview,
        file_search::install_file_search_everything,
        // System commands
        system_commands::execute_command,
        system_commands::get_basic_commands,
        system_commands::open_app_data_dir,
        system_commands::force_focus,
        // Plugin loader
        plugin::loader::load_plugins,
        plugin::loader::get_loaded_plugins,
        plugin::loader::refresh_plugins,
        // Plugin window
        plugin::window::open_plugin_in_window,
        plugin::window::plugin_close_window,
        plugin::window::plugin_minimize_window,
        plugin::window::plugin_maximize_window,
        plugin::window::plugin_unmaximize_window,
        plugin::window::plugin_unminimize_window,
        plugin::window::plugin_is_maximized,
        plugin::window::plugin_show_window,
        plugin::window::plugin_set_focus,
        plugin::window::plugin_open_devtools,
        plugin::window::return_to_inline_from_window,
        plugin::window::plugin_toggle_window_pin,
        plugin::window::plugin_restart_window,
        // Plugin Inline
        plugin::inline::show_inline_plugin,
        plugin::inline::update_inline_plugin_bounds,
        plugin::inline::hide_inline_plugin,
        plugin::inline::close_inline_plugin,
        plugin::inline::reload_inline_plugin,
        plugin::inline::post_inline_plugin_message,
        plugin::inline::open_inline_plugin_devtools,
        plugin::inline::restart_inline_plugin,
        plugin::inline::focus_inline_plugin,
        // Plugin executor
        plugin::executor::execute_plugin_entry,
        // Plugin settings
        plugin::settings::toggle_plugin,
        plugin::settings::toggle_plugin_auto_detach,
        plugin::settings::toggle_plugin_terminate_on_bg,
        plugin::settings::toggle_plugin_run_at_startup,
        plugin::settings::register_plugin_settings_schema,
        plugin::settings::get_plugin_settings,
        plugin::settings::save_plugin_settings,
        plugin::settings::get_plugin_with_schema,
        plugin::settings::get_plugin_detail,
        plugin::settings::get_plugin_server_port,
        // Plugin installer
        plugin::installer::import_plugin,
        plugin::installer::uninstall_plugin,
        plugin::installer::download_and_install_plugin,
        // Plugin API: notification
        plugin_api::notification::show_notification,
        plugin_api::notification::is_permission_granted,
        plugin_api::notification::request_permission,
        // Plugin API: command
        plugin_api::command::execute_plugin_command,
        plugin_api::command::plugin_command_result,
        // Plugin API: request
        plugin_api::request::plugin_request,
        // Plugin API: storage
        plugin_api::storage::plugin_storage_set,
        plugin_api::storage::plugin_storage_get,
        plugin_api::storage::plugin_storage_remove,
        plugin_api::storage::plugin_storage_clear,
        plugin_api::storage::plugin_storage_keys,
        plugin_api::storage::plugin_storage_set_items,
        plugin_api::storage::plugin_storage_get_items,
        plugin_api::storage::plugin_storage_get_all,
        plugin_api::storage::plugin_storage_set_all,
        // Plugin API: filesystem
        plugin_api::fs::plugin_fs_read_file,
        plugin_api::fs::plugin_fs_write_file,
        plugin_api::fs::plugin_fs_exists,
        plugin_api::fs::plugin_fs_create_dir,
        plugin_api::fs::plugin_fs_list_dir,
        plugin_api::fs::plugin_fs_delete_file,
        plugin_api::fs::plugin_fs_delete_dir,
        plugin_api::fs::plugin_fs_get_file_info,
        plugin_api::fs::plugin_fs_copy_file,
        plugin_api::fs::plugin_fs_move_file,
        // Plugin API: dialog
        plugin_api::dialog::plugin_dialog_message,
        plugin_api::dialog::plugin_dialog_confirm,
        plugin_api::dialog::plugin_dialog_open,
        plugin_api::dialog::plugin_dialog_save,
        // Plugin API: toast
        plugin_api::toast::plugin_toast,
        // Plugin API: ocr
        plugin_api::ocr::plugin_ocr_recognize,
        // Plugin API: clipboard
        plugin_api::clipboard::commands::plugin_clipboard_read_text,
        plugin_api::clipboard::commands::plugin_clipboard_write_text,
        plugin_api::clipboard::commands::plugin_clipboard_read_image,
        plugin_api::clipboard::commands::plugin_clipboard_write_image,
        plugin_api::clipboard::commands::plugin_clipboard_clear,
        plugin_api::clipboard::commands::plugin_clipboard_get_metadata,
        plugin_api::clipboard::commands::get_clipboard_content,
        // Plugin API: scheduler
        plugin_api::scheduler::schedule_task,
        plugin_api::scheduler::schedule_once,
        plugin_api::scheduler::cancel_task,
        plugin_api::scheduler::list_tasks,
        // Command manager
        command_manager::commands::get_commands,
        command_manager::commands::update_command,
        command_manager::commands::refresh_commands,
        command_manager::commands::get_plugin_commands_list,
        command_manager::commands::get_plugin_id_mapping,
        // Dynamic commands
        command_manager::dynamic_commands::register_dynamic_command,
        command_manager::dynamic_commands::remove_dynamic_command,
        // App config
        app_config::get_app_config,
        app_config::update_app_config,
        // Data manager
        data_manager::get_app_data_dir_path,
        data_manager::list_app_data_files,
        data_manager::read_app_data_file_content,
        // WebDAV Sync
        sync::test_webdav_connection,
        sync::check_cloud_backup,
        sync::trigger_webdav_sync,
        // Usage tracker
        usage_tracker::record_command_usage,
        usage_tracker::get_usage_stats,
        usage_tracker::clear_usage_stats,
        // Extension API
        extension::api::get_extension_preview,
        extension::api::execute_extension,
        extension::api::get_extensions,
        extension::api::toggle_extension,
        extension::api::get_emoji_data,
        extension::api::get_bookmarks_data,
        extension::api::get_color_conversion,
        extension::api::start_color_picker,
        extension::api::get_color_picker_capture,
        extension::api::get_color_picker_image,
        extension::api::focus_color_picker_overlay,
        extension::api::finish_color_picker,
        crate::extensions::screenshot::start_screenshot_selection,
        crate::extensions::screenshot::get_screenshot_overlay_info,
        crate::extensions::screenshot::copy_screenshot_region,
        crate::extensions::screenshot::save_screenshot_region,
        crate::extensions::screenshot::finish_screenshot_selection,
        // Keyboard simulation
        system_commands::simulate_paste,
        // Translator Extension
        crate::extensions::translator::commands::open_translator_window,
        crate::extensions::translator::commands::close_translator_window,
        crate::extensions::translator::commands::get_translator_engine,
        // Clipboard Extension
        crate::extensions::clipboard::commands::get_clipboard_history,
        crate::extensions::clipboard::commands::set_clipboard_item,
        crate::extensions::clipboard::commands::paste_clipboard_item,
        crate::extensions::clipboard::commands::toggle_clipboard_favorite,
        // AI Manager
        crate::ai_manager::commands::get_ai_config,
        crate::ai_manager::commands::update_ai_config,
        crate::ai_manager::commands::plugin_ai_ask,
        crate::ai_manager::commands::plugin_ai_stream,
        crate::ai_manager::commands::abort_ai_stream,
        crate::ai_manager::commands::validate_ai_provider,
        crate::ai_manager::commands::list_ai_models,
        crate::ai_manager::commands::get_ai_capabilities,
        crate::ai_manager::commands::get_ai_sessions_index,
        crate::ai_manager::commands::get_ai_session,
        crate::ai_manager::commands::save_ai_session,
        crate::ai_manager::commands::delete_ai_session,
        crate::ai_manager::commands::clear_all_ai_sessions,
        crate::ai_manager::commands::fetch_ai_models_direct,
        crate::ai_manager::commands::get_providers_registry,
        crate::ai_manager::commands::sync_providers_registry,
        open_file_or_folder_dialog,
        // Screen Recorder commands
        extension::api::show_screen_recorder_bar,
        extension::api::show_screen_recorder_area,
        crate::extensions::screen_recorder::commands::start_screen_record,
        crate::extensions::screen_recorder::commands::stop_screen_record,
        crate::extensions::screen_recorder::commands::pause_screen_record,
        crate::extensions::screen_recorder::commands::resume_screen_record,
        crate::extensions::screen_recorder::commands::get_screen_record_state,
        crate::extensions::screen_recorder::commands::get_recorded_videos,
        crate::extensions::screen_recorder::commands::open_video_file,
        crate::extensions::screen_recorder::commands::delete_video_file,
        crate::extensions::screen_recorder::commands::show_recorder_bar_window,
        crate::extensions::screen_recorder::commands::get_available_monitors,
        crate::extensions::screen_recorder::commands::save_recorder_config,
        crate::extensions::screen_recorder::commands::get_recorder_config,
        crate::extensions::screen_recorder::commands::get_available_windows,
    ]
}

/// 简单的问候命令，用于测试
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// 打开一个可以同时选择文件和文件夹的对话框
///
/// 在 macOS 上使用原生 NSOpenPanel，支持同时选择文件和文件夹
/// 在其他平台上使用 Tauri 的对话框插件（仅支持文件选择）
#[tauri::command]
pub fn open_file_or_folder_dialog() -> Vec<String> {
    #[cfg(target_os = "macos")]
    {
        crate::macos_dialog::open_file_and_folder_dialog()
    }

    #[cfg(not(target_os = "macos"))]
    {
        // 在非 macOS 平台上，返回空列表，让前端使用 Tauri 的对话框
        // 或者可以在这里实现 Windows 的对话框逻辑
        Vec::new()
    }
}
