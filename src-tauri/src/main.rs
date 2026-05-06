// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod models;
mod commands;

use log::info;
use std::sync::Mutex;
use std::path::PathBuf;
use tauri::Manager;

pub struct AppState {
    pub db: Mutex<database::Database>,
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    info!("项目管理客户端启动...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let app_data_dir: PathBuf = app.path().app_data_dir().expect("无法获取应用数据目录").into();
            let db_path = app_data_dir.join("pm-client.db");

            let db = database::Database::new(&db_path).expect("数据库初始化失败");
            info!("数据库连接成功");

            app.manage(AppState { db: Mutex::new(db) });
            info!("应用设置完成");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Project
            commands::get_all_projects,
            commands::get_project,
            commands::create_project,
            commands::update_project,
            commands::delete_project,
            // Member
            commands::get_all_members,
            commands::get_members_by_project,
            commands::get_member,
            commands::create_member,
            commands::update_member,
            commands::delete_member,
            // Task
            commands::get_all_tasks,
            commands::get_tasks_by_project,
            commands::get_task,
            commands::get_sub_tasks,
            commands::create_task,
            commands::update_task,
            commands::delete_task,
            commands::get_tasks_by_status,
            commands::move_task,
            commands::search_tasks,
            // Comment
            commands::get_comments_by_task,
            commands::create_comment,
            commands::delete_comment,
            // Sprint
            commands::get_all_sprints,
            commands::get_sprints_by_project,
            commands::get_sprint,
            commands::create_sprint,
            commands::update_sprint,
            commands::delete_sprint,
            commands::get_sprint_stats,
            // Export/Import
            commands::export_data,
            commands::import_data,
            commands::export_tasks_csv,
            commands::generate_weekly_report,
        ])
        .run(tauri::generate_context!())
        .expect("运行应用时发生错误");
}
