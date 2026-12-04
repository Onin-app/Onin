use crate::extensions::clipboard::storage;
use crate::extensions::clipboard::types::ClipboardItem;
use base64::{engine::general_purpose, Engine as _};
use clipboard_rs::{
    common::RustImage, Clipboard, ClipboardContext, ClipboardHandler, ClipboardWatcher,
    ClipboardWatcherContext,
};
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

const MAX_HISTORY_SIZE: usize = 50;

#[derive(Clone)]
pub struct ClipboardHistory {
    items: Arc<Mutex<VecDeque<ClipboardItem>>>,
    skip_next: Arc<Mutex<bool>>,
}

impl ClipboardHistory {
    pub fn new(app: &AppHandle) -> Self {
        let items = storage::load_history(app);
        Self {
            items: Arc::new(Mutex::new(items)),
            skip_next: Arc::new(Mutex::new(false)),
        }
    }

    pub fn push(&self, app: &AppHandle, item: ClipboardItem) {
        let mut items = self.items.lock().unwrap();

        if let Some(front) = items.front() {
            if front.item_type == item.item_type && front.text == item.text {
                if front.item_type == "Image" {
                    // 去重
                } else {
                    return;
                }
            }
        }

        items.push_front(item);
        // 仅统计未收藏的记录数量，确保已收藏的记录不会被新历史挤掉
        let non_fav_count = items.iter().filter(|i| !i.is_favorite).count();
        if non_fav_count > MAX_HISTORY_SIZE {
            if let Some(pos) = items.iter().rposition(|i| !i.is_favorite) {
                items.remove(pos);
            }
        }

        // Persist change
        storage::save_history(app, &items);
    }

    pub fn toggle_favorite(&self, app: &AppHandle, item_id: &str) -> Option<bool> {
        let mut items = self.items.lock().unwrap();
        if let Some(item) = items.iter_mut().find(|i| i.id == item_id) {
            item.is_favorite = !item.is_favorite;
            let new_state = item.is_favorite;
            storage::save_history(app, &items);
            return Some(new_state);
        }
        None
    }

    pub fn get_all(&self) -> Vec<ClipboardItem> {
        let items = self.items.lock().unwrap();
        items.iter().cloned().collect()
    }

    pub fn get(&self, id: &str) -> Option<ClipboardItem> {
        let items = self.items.lock().unwrap();
        items.iter().find(|item| item.id == id).cloned()
    }

    /// 将指定的项目移到最前面(如果存在)
    pub fn move_to_front(&self, app: &AppHandle, item_id: &str) -> bool {
        let mut items = self.items.lock().unwrap();

        // 查找项目的索引
        if let Some(index) = items.iter().position(|item| item.id == item_id) {
            // 移除该项目
            if let Some(item) = items.remove(index) {
                // 将其添加到最前面
                items.push_front(item);
                // 持久化
                storage::save_history(app, &items);
                return true;
            }
        }
        false
    }

    /// 设置跳过下一次剪贴板监听
    pub fn set_skip_next(&self) {
        let mut skip = self.skip_next.lock().unwrap();
        *skip = true;
    }

    /// 检查并重置跳过标志
    pub fn should_skip(&self) -> bool {
        let mut skip = self.skip_next.lock().unwrap();
        let should_skip = *skip;
        if should_skip {
            *skip = false;
        }
        should_skip
    }
}

pub struct ClipboardMonitor {
    ctx: ClipboardContext,
    app_handle: AppHandle,
    last_content_hash: String,
    history: ClipboardHistory,
}

impl ClipboardMonitor {
    pub fn new(app: AppHandle, history: ClipboardHistory) -> Result<Self, String> {
        let ctx = ClipboardContext::new().map_err(|e| e.to_string())?;
        Ok(Self {
            ctx,
            app_handle: app,
            last_content_hash: String::new(),
            history,
        })
    }

    fn process_image(&mut self, current_hash: &mut String, new_item: &mut Option<ClipboardItem>) {
        if let Ok(img) = self.ctx.get_image() {
            // 创建临时文件路径
            let mut temp_path = env::temp_dir();
            temp_path.push(format!("clipboard_temp_{}.png", uuid::Uuid::new_v4()));
            let temp_path_str = temp_path.to_string_lossy().to_string();

            match img.save_to_path(&temp_path_str) {
                Ok(_) => {
                    if let Ok(bytes) = fs::read(&temp_path) {
                        let base64_img = general_purpose::STANDARD.encode(&bytes);
                        let thumbnail = format!("data:image/png;base64,{}", base64_img);
                        let bytes_hash = format!("IMG:{}", thumbnail);

                        if !self.last_content_hash.starts_with("IMG:")
                            || bytes_hash != self.last_content_hash
                        {
                            *current_hash = bytes_hash.clone();
                            *new_item = Some(ClipboardItem {
                                id: uuid::Uuid::new_v4().to_string(),
                                text: "Image copied".to_string(),
                                timestamp: now_ts(),
                                item_type: "Image".to_string(),
                                thumbnail: Some(thumbnail.clone()),
                                image_path: None,
                                is_favorite: false,
                            });

                            // 预热剪贴板内容缓存，以便快捷键呼出时直接命中缓存（0ms延迟）
                            if let Some(ts) =
                                crate::plugin_api::clipboard::get_clipboard_timestamp()
                            {
                                crate::plugin_api::clipboard::set_cached_clipboard_content(
                                    ts,
                                    crate::plugin_api::clipboard::ClipboardContent {
                                        text: None,
                                        files: None,
                                        image: Some(thumbnail),
                                        timestamp: Some(ts),
                                    },
                                );
                            }
                        } else {
                            *current_hash = self.last_content_hash.clone();
                        }
                    }
                    // 清理
                    let _ = fs::remove_file(temp_path);
                }
                Err(e) => {
                    eprintln!("Failed to save clipboard image to temp file: {}", e);
                }
            }
        }
    }
}

impl ClipboardHandler for ClipboardMonitor {
    fn on_clipboard_change(&mut self) {
        // 更新全局剪贴板时间戳
        crate::plugin_api::clipboard::update_clipboard_timestamp();

        // 检查是否应该跳过这次监听
        if self.history.should_skip() {
            return;
        }

        let mut new_item: Option<ClipboardItem> = None;
        let mut current_hash = String::new();

        // 1. 检查文件
        let mut files_found = false;
        if let Ok(files) = self.ctx.get_files() {
            if !files.is_empty() {
                files_found = true;
                let file_list = files.join("\n");
                current_hash = format!("FILE:{}", file_list);
                if current_hash != self.last_content_hash {
                    new_item = Some(ClipboardItem {
                        id: uuid::Uuid::new_v4().to_string(),
                        text: file_list,
                        timestamp: now_ts(),
                        item_type: "File".to_string(),
                        thumbnail: None,
                        image_path: None,
                        is_favorite: false,
                    });

                    // 预热剪贴板文件缓存
                    if let Some(ts) = crate::plugin_api::clipboard::get_clipboard_timestamp() {
                        let clipboard_files = files
                            .iter()
                            .map(|f| {
                                let p = std::path::Path::new(f);
                                crate::plugin_api::clipboard::ClipboardFile {
                                    path: f.clone(),
                                    name: p
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or("Unknown")
                                        .to_string(),
                                    is_directory: p.is_dir(),
                                }
                            })
                            .collect();

                        crate::plugin_api::clipboard::set_cached_clipboard_content(
                            ts,
                            crate::plugin_api::clipboard::ClipboardContent {
                                text: None,
                                files: Some(clipboard_files),
                                image: None,
                                timestamp: Some(ts),
                            },
                        );
                    }
                }
            }
        }

        // 2. 检查图片（仅当没有文件时）
        if !files_found {
            // 检查是否有图片
            // 我们使用辅助函数保持代码整洁，因为逻辑比较复杂
            self.process_image(&mut current_hash, &mut new_item);
        }

        // 3. 回退到文本（如果没有检测到新的图片或文件，
        // 或者根本没有发现任何图片/文件内容）
        // 注意：之前的逻辑是：如果检测到文件，则使用文件。否则 get_image。
        // 如果 get_image 失败，检查文本。
        // 这里我们要按顺序检查。

        if new_item.is_none() && current_hash.is_empty() {
            if let Ok(text) = self.ctx.get_text() {
                if !text.is_empty() {
                    current_hash = format!("TEXT:{}", text);
                    if current_hash != self.last_content_hash {
                        new_item = Some(ClipboardItem {
                            id: uuid::Uuid::new_v4().to_string(),
                            text: text.clone(),
                            timestamp: now_ts(),
                            item_type: "Text".to_string(),
                            thumbnail: None,
                            image_path: None,
                            is_favorite: false,
                        });

                        // 预热剪贴板文本缓存
                        if let Some(ts) = crate::plugin_api::clipboard::get_clipboard_timestamp() {
                            crate::plugin_api::clipboard::set_cached_clipboard_content(
                                ts,
                                crate::plugin_api::clipboard::ClipboardContent {
                                    text: Some(text),
                                    files: None,
                                    image: None,
                                    timestamp: Some(ts),
                                },
                            );
                        }
                    }
                }
            }
        }

        if !current_hash.is_empty() {
            if let Some(item) = new_item {
                self.last_content_hash = current_hash;
                self.history.push(&self.app_handle, item);
                let _ = self.app_handle.emit("clipboard-update", ());
            } else if current_hash != self.last_content_hash {
                self.last_content_hash = current_hash;
            }
        }
    }
}

pub fn init(app: &AppHandle) {
    let history = ClipboardHistory::new(app);
    app.manage(history.clone());

    let app_for_thread = app.clone();
    let history_for_thread = history.clone();

    std::thread::spawn(
        move || match ClipboardMonitor::new(app_for_thread, history_for_thread) {
            Ok(monitor) => match ClipboardWatcherContext::new() {
                Ok(mut watcher) => {
                    let _shutdown = watcher.add_handler(monitor).get_shutdown_channel();
                    watcher.start_watch();
                }
                Err(e) => {
                    eprintln!(
                        "[Clipboard Extension] Failed to initialize clipboard watcher: {}",
                        e
                    );
                }
            },
            Err(e) => {
                eprintln!("[Clipboard Extension] Failed to initialize clipboard monitor (no display?): {}", e);
            }
        },
    );
}

fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
