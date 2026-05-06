use crate::models::*;
use crate::AppState;
use tauri::State;
use log::info;

// ==================== Project commands ====================

#[tauri::command]
pub fn get_all_projects(state: State<AppState>) -> Result<Vec<Project>, String> {
    info!("获取所有项目");
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_projects().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_project(id: String, state: State<AppState>) -> Result<Option<Project>, String> {
    info!("获取项目: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_project(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_project(req: CreateProjectRequest, state: State<AppState>) -> Result<Project, String> {
    info!("创建项目: {}", req.name);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_project(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_project(req: UpdateProjectRequest, state: State<AppState>) -> Result<Project, String> {
    info!("更新项目: {}", req.id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_project(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_project(id: String, state: State<AppState>) -> Result<(), String> {
    info!("删除项目: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_project(&id).map_err(|e| e.to_string())
}

// ==================== Member commands ====================

#[tauri::command]
pub fn get_all_members(state: State<AppState>) -> Result<Vec<Member>, String> {
    info!("获取所有成员");
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_members().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_members_by_project(project_id: String, state: State<AppState>) -> Result<Vec<Member>, String> {
    info!("按项目获取成员: {}", project_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_members_by_project(&project_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_member(id: String, state: State<AppState>) -> Result<Option<Member>, String> {
    info!("获取成员: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_member(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_member(req: CreateMemberRequest, state: State<AppState>) -> Result<Member, String> {
    info!("创建成员: {}", req.name);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_member(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_member(req: UpdateMemberRequest, state: State<AppState>) -> Result<Member, String> {
    info!("更新成员: {}", req.id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_member(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_member(id: String, state: State<AppState>) -> Result<(), String> {
    info!("删除成员: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_member(&id).map_err(|e| e.to_string())
}

// ==================== Task commands ====================

#[tauri::command]
pub fn get_all_tasks(state: State<AppState>) -> Result<Vec<Task>, String> {
    info!("获取所有任务");
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_tasks().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_tasks_by_project(project_id: String, state: State<AppState>) -> Result<Vec<Task>, String> {
    info!("按项目获取任务: {}", project_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_tasks_by_project(&project_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_task(id: String, state: State<AppState>) -> Result<Option<Task>, String> {
    info!("获取任务: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_task(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_sub_tasks(parent_id: String, state: State<AppState>) -> Result<Vec<Task>, String> {
    info!("获取子任务: {}", parent_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_sub_tasks(&parent_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_task(req: CreateTaskRequest, state: State<AppState>) -> Result<Task, String> {
    info!("创建任务: {}", req.title);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_task(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task(req: UpdateTaskRequest, state: State<AppState>) -> Result<Task, String> {
    info!("更新任务: {}", req.id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_task(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_task(id: String, state: State<AppState>) -> Result<(), String> {
    info!("删除任务: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_task(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_tasks_by_status(project_id: String, status: String, state: State<AppState>) -> Result<Vec<Task>, String> {
    info!("按状态获取任务: {} - {}", project_id, status);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_tasks_by_status(&project_id, &status).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn move_task(req: MoveTaskRequest, state: State<AppState>) -> Result<Task, String> {
    info!("移动任务: {} -> {:?}", req.task_id, req.new_status);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.move_task(&req.task_id, &req.new_status).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_tasks(req: SearchTasksRequest, state: State<AppState>) -> Result<Vec<Task>, String> {
    info!("搜索任务: project={}", req.project_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.search_tasks(&req).map_err(|e| e.to_string())
}

// ==================== Comment commands ====================

#[tauri::command]
pub fn get_comments_by_task(task_id: String, state: State<AppState>) -> Result<Vec<Comment>, String> {
    info!("获取任务评论: {}", task_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_comments_by_task(&task_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_comment(req: CreateCommentRequest, state: State<AppState>) -> Result<Comment, String> {
    info!("创建评论: task={}", req.task_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_comment(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_comment(id: String, state: State<AppState>) -> Result<(), String> {
    info!("删除评论: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_comment(&id).map_err(|e| e.to_string())
}

// ==================== Sprint commands ====================

#[tauri::command]
pub fn get_all_sprints(state: State<AppState>) -> Result<Vec<Sprint>, String> {
    info!("获取所有Sprint");
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_sprints().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_sprints_by_project(project_id: String, state: State<AppState>) -> Result<Vec<Sprint>, String> {
    info!("按项目获取Sprint: {}", project_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_sprints_by_project(&project_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_sprint(id: String, state: State<AppState>) -> Result<Option<Sprint>, String> {
    info!("获取Sprint: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_sprint(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_sprint(req: CreateSprintRequest, state: State<AppState>) -> Result<Sprint, String> {
    info!("创建Sprint: {}", req.name);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_sprint(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_sprint(req: UpdateSprintRequest, state: State<AppState>) -> Result<Sprint, String> {
    info!("更新Sprint: {}", req.id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_sprint(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_sprint(id: String, state: State<AppState>) -> Result<(), String> {
    info!("删除Sprint: {}", id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_sprint(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_sprint_stats(sprint_id: String, state: State<AppState>) -> Result<SprintStats, String> {
    info!("获取Sprint统计: {}", sprint_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_sprint_stats(&sprint_id).map_err(|e| e.to_string())
}

// ==================== Export/Import commands ====================

#[tauri::command]
pub fn export_data(state: State<AppState>) -> Result<String, String> {
    info!("导出数据");
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let data = db.export_data().map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_data(json_data: String, state: State<AppState>) -> Result<(), String> {
    info!("导入数据");
    let data: ExportData = serde_json::from_str(&json_data).map_err(|e| e.to_string())?;
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.import_data(&data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_tasks_csv(project_id: String, state: State<AppState>) -> Result<String, String> {
    info!("导出CSV: project={}", project_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.export_tasks_csv(&project_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn generate_weekly_report(project_id: String, assignee_id: Option<String>, state: State<AppState>) -> Result<String, String> {
    info!("生成周报: project={}", project_id);
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.generate_weekly_report(&project_id, assignee_id.as_deref()).map_err(|e| e.to_string())
}
